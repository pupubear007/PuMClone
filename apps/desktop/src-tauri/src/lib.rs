use std::sync::Mutex;

use pum_bio::{
    common_enzymes, find_all_sites, find_enzyme, find_orfs_with_topology, orfs_to_features,
    simulate_digest, DigestFragment, RestrictionEnzyme, RestrictionSite,
};
use pum_core::{
    Alphabet, AppState, Feature, HistoryEvent, Project, SavedProject, SequenceDocument, Topology,
    normalize_sequence, reverse_complement,
};
use pum_io::{parse_fasta, parse_genbank, write_fasta, write_genbank};
use serde::{Deserialize, Serialize};
use tauri::State;

struct AppHandle {
    state: Mutex<AppState>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ImportResult {
    sequences: Vec<SequenceDocument>,
    format: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct DigestResult {
    enzyme: String,
    fragments: Vec<DigestFragment>,
    sites: Vec<RestrictionSite>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SequenceStats {
    length: usize,
    gc_content: f64,
    feature_count: usize,
}

fn with_state<F, T>(state: &State<'_, AppHandle>, f: F) -> Result<T, String>
where
    F: FnOnce(&mut AppState) -> Result<T, String>,
{
    let mut app = state.state.lock().map_err(|e| e.to_string())?;
    f(&mut app)
}

fn require_dna(seq: &SequenceDocument) -> Result<(), String> {
    if seq.alphabet != Alphabet::Dna {
        return Err("This operation requires a DNA sequence".into());
    }
    Ok(())
}

#[tauri::command]
fn get_project(state: State<'_, AppHandle>) -> Result<Project, String> {
    let app = state.state.lock().map_err(|e| e.to_string())?;
    Ok(app.project.clone())
}

#[tauri::command]
fn get_sequence(state: State<'_, AppHandle>, id: String) -> Result<SequenceDocument, String> {
    let app = state.state.lock().map_err(|e| e.to_string())?;
    app.project
        .get_sequence(&id)
        .cloned()
        .ok_or_else(|| format!("Sequence {id} not found"))
}

#[tauri::command]
fn get_sequence_stats(state: State<'_, AppHandle>, id: String) -> Result<SequenceStats, String> {
    let app = state.state.lock().map_err(|e| e.to_string())?;
    let seq = app
        .project
        .get_sequence(&id)
        .ok_or_else(|| format!("Sequence {id} not found"))?;
    Ok(SequenceStats {
        length: seq.length(),
        gc_content: seq.gc_content(),
        feature_count: seq.features.len(),
    })
}

#[tauri::command]
fn save_project(state: State<'_, AppHandle>) -> Result<String, String> {
    let app = state.state.lock().map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&app.to_saved()).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_project(state: State<'_, AppHandle>, content: String) -> Result<Project, String> {
    with_state(&state, |app| {
        let saved: SavedProject =
            serde_json::from_str(&content).map_err(|e| format!("Invalid project file: {e}"))?;
        app.load_saved(saved);
        Ok(app.project.clone())
    })
}

#[tauri::command]
fn import_text(content: String, format: String) -> Result<ImportResult, String> {
    match format.as_str() {
        "genbank" => {
            let doc = parse_genbank(&content).map_err(|e| e.to_string())?;
            Ok(ImportResult {
                sequences: vec![doc],
                format: "genbank".into(),
            })
        }
        "fasta" => {
            let docs = parse_fasta(&content).map_err(|e| e.to_string())?;
            Ok(ImportResult {
                sequences: docs,
                format: "fasta".into(),
            })
        }
        _ => Err(format!("Unsupported format: {format}")),
    }
}

#[tauri::command]
fn add_sequences(
    state: State<'_, AppHandle>,
    sequences: Vec<SequenceDocument>,
) -> Result<Project, String> {
    with_state(&state, |app| {
        let count = sequences.len();
        app.record_change(
            "import",
            format!("Imported {count} sequence(s)"),
            sequences
                .first()
                .map(|s| s.id.clone())
                .unwrap_or_default(),
            serde_json::json!({ "count": count }),
        );
        for seq in sequences {
            app.project.add_sequence(seq);
        }
        Ok(app.project.clone())
    })
}

#[tauri::command]
fn remove_sequence(state: State<'_, AppHandle>, id: String) -> Result<Project, String> {
    with_state(&state, |app| {
        let name = app
            .project
            .get_sequence(&id)
            .map(|s| s.name.clone())
            .ok_or_else(|| format!("Sequence {id} not found"))?;
        app.record_change(
            "remove_sequence",
            format!("Removed {name}"),
            id.clone(),
            serde_json::json!({}),
        );
        app.project.remove_sequence(&id);
        Ok(app.project.clone())
    })
}

#[tauri::command]
fn update_sequence(
    state: State<'_, AppHandle>,
    document: SequenceDocument,
) -> Result<SequenceDocument, String> {
    with_state(&state, |app| {
        if app.project.get_sequence(&document.id).is_none() {
            return Err("Sequence not found".into());
        }
        let id = document.id.clone();
        let name = document.name.clone();
        app.record_change(
            "update_sequence",
            format!("Updated {name}"),
            id,
            serde_json::json!({}),
        );
        let seq = app
            .project
            .get_sequence_mut(&document.id)
            .expect("sequence exists");
        *seq = document;
        seq.touch();
        Ok(seq.clone())
    })
}

#[tauri::command]
fn add_feature(
    state: State<'_, AppHandle>,
    sequence_id: String,
    feature: Feature,
) -> Result<SequenceDocument, String> {
    with_state(&state, |app| {
        if app.project.get_sequence(&sequence_id).is_none() {
            return Err("Sequence not found".into());
        }
        app.record_change(
            "add_feature",
            format!("Added feature {}", feature.label),
            sequence_id.clone(),
            serde_json::json!({ "label": feature.label }),
        );
        let seq = app
            .project
            .get_sequence_mut(&sequence_id)
            .expect("sequence exists");
        seq.features.push(feature);
        seq.touch();
        Ok(seq.clone())
    })
}

#[tauri::command]
fn update_feature(
    state: State<'_, AppHandle>,
    sequence_id: String,
    feature: Feature,
) -> Result<SequenceDocument, String> {
    with_state(&state, |app| {
        let exists = app
            .project
            .get_sequence(&sequence_id)
            .map(|s| s.features.iter().any(|f| f.id == feature.id))
            .unwrap_or(false);
        if !exists {
            return Err("Sequence or feature not found".into());
        }
        app.record_change(
            "update_feature",
            format!("Updated feature {}", feature.label),
            sequence_id.clone(),
            serde_json::json!({ "label": feature.label }),
        );
        let seq = app
            .project
            .get_sequence_mut(&sequence_id)
            .expect("sequence exists");
        if let Some(existing) = seq.features.iter_mut().find(|f| f.id == feature.id) {
            *existing = feature;
        }
        seq.touch();
        Ok(seq.clone())
    })
}

#[tauri::command]
fn delete_feature(
    state: State<'_, AppHandle>,
    sequence_id: String,
    feature_id: String,
) -> Result<SequenceDocument, String> {
    with_state(&state, |app| {
        if app.project.get_sequence(&sequence_id).is_none() {
            return Err("Sequence not found".into());
        }
        app.record_change(
            "delete_feature",
            "Deleted feature",
            sequence_id.clone(),
            serde_json::json!({ "feature_id": feature_id }),
        );
        let seq = app
            .project
            .get_sequence_mut(&sequence_id)
            .expect("sequence exists");
        seq.features.retain(|f| f.id != feature_id);
        seq.touch();
        Ok(seq.clone())
    })
}

#[tauri::command]
fn set_topology(
    state: State<'_, AppHandle>,
    sequence_id: String,
    topology: Topology,
) -> Result<SequenceDocument, String> {
    with_state(&state, |app| {
        if app.project.get_sequence(&sequence_id).is_none() {
            return Err("Sequence not found".into());
        }
        let label = if topology == Topology::Circular {
            "circular"
        } else {
            "linear"
        };
        app.record_change(
            "set_topology",
            format!("Set topology to {label}"),
            sequence_id.clone(),
            serde_json::json!({ "topology": label }),
        );
        let seq = app
            .project
            .get_sequence_mut(&sequence_id)
            .expect("sequence exists");
        seq.topology = topology;
        seq.touch();
        Ok(seq.clone())
    })
}

#[tauri::command]
fn reverse_complement_sequence(
    state: State<'_, AppHandle>,
    sequence_id: String,
) -> Result<SequenceDocument, String> {
    with_state(&state, |app| {
        let dna = app
            .project
            .get_sequence(&sequence_id)
            .ok_or("Sequence not found")?;
        require_dna(dna)?;
        app.record_change(
            "reverse_complement",
            "Reverse complemented sequence",
            sequence_id.clone(),
            serde_json::json!({}),
        );
        let seq = app
            .project
            .get_sequence_mut(&sequence_id)
            .expect("sequence exists");
        seq.sequence = reverse_complement(&seq.sequence);
        for feature in &mut seq.features {
            let len = seq.sequence.len();
            let old_start = feature.start;
            let old_end = feature.end;
            feature.start = len.saturating_sub(old_end);
            feature.end = len.saturating_sub(old_start);
            feature.strand = match feature.strand {
                pum_core::Strand::Forward => pum_core::Strand::Reverse,
                pum_core::Strand::Reverse => pum_core::Strand::Forward,
            };
        }
        seq.touch();
        Ok(seq.clone())
    })
}

#[tauri::command]
fn export_sequence(document: SequenceDocument, format: String) -> Result<String, String> {
    match format.as_str() {
        "genbank" => Ok(write_genbank(&document)),
        "fasta" => Ok(write_fasta(&document)),
        _ => Err(format!("Unsupported export format: {format}")),
    }
}

#[tauri::command]
fn list_enzymes() -> Vec<RestrictionEnzyme> {
    common_enzymes()
}

#[tauri::command]
fn find_restriction_sites(
    sequence: String,
    enzyme_names: Vec<String>,
    circular: bool,
) -> Vec<RestrictionSite> {
    let enzymes: Vec<RestrictionEnzyme> = enzyme_names
        .iter()
        .filter_map(|n| find_enzyme(n))
        .collect();
    find_all_sites(&sequence, &enzymes, circular)
}

#[tauri::command]
fn simulate_restriction_digest(
    sequence: String,
    enzyme_name: String,
    topology: Topology,
    alphabet: Alphabet,
) -> Result<DigestResult, String> {
    if alphabet != Alphabet::Dna {
        return Err("Restriction digest requires a DNA sequence".into());
    }
    let enzyme = find_enzyme(&enzyme_name).ok_or_else(|| format!("Unknown enzyme: {enzyme_name}"))?;
    let circular = topology == Topology::Circular;
    let sites = pum_bio::find_sites(&sequence, &enzyme, circular);
    let fragments = simulate_digest(&sequence, &enzyme, topology);
    Ok(DigestResult {
        enzyme: enzyme_name,
        fragments,
        sites,
    })
}

#[tauri::command]
fn detect_orfs(
    state: State<'_, AppHandle>,
    sequence_id: String,
    min_length: usize,
    add_as_features: bool,
) -> Result<SequenceDocument, String> {
    with_state(&state, |app| {
        let dna = app
            .project
            .get_sequence(&sequence_id)
            .ok_or("Sequence not found")?;
        require_dna(dna)?;
        app.record_change(
            "detect_orfs",
            "Detected open reading frames",
            sequence_id.clone(),
            serde_json::json!({ "min_length": min_length }),
        );
        let seq = app
            .project
            .get_sequence_mut(&sequence_id)
            .expect("sequence exists");
        let orfs = find_orfs_with_topology(&seq.sequence, min_length, seq.topology);
        if add_as_features {
            seq.features.extend(orfs_to_features(&orfs));
            seq.touch();
        }
        Ok(seq.clone())
    })
}

#[tauri::command]
fn get_history(state: State<'_, AppHandle>) -> Result<Vec<HistoryEvent>, String> {
    let app = state.state.lock().map_err(|e| e.to_string())?;
    Ok(app.history.events().to_vec())
}

#[tauri::command]
fn undo(state: State<'_, AppHandle>) -> Result<Project, String> {
    with_state(&state, |app| {
        if app.undo() {
            Ok(app.project.clone())
        } else {
            Err("Nothing to undo".into())
        }
    })
}

#[tauri::command]
fn redo(state: State<'_, AppHandle>) -> Result<Project, String> {
    with_state(&state, |app| {
        if app.redo() {
            Ok(app.project.clone())
        } else {
            Err("Nothing to redo".into())
        }
    })
}

#[tauri::command]
fn can_undo(state: State<'_, AppHandle>) -> Result<bool, String> {
    let app = state.state.lock().map_err(|e| e.to_string())?;
    Ok(app.can_undo())
}

#[tauri::command]
fn can_redo(state: State<'_, AppHandle>) -> Result<bool, String> {
    let app = state.state.lock().map_err(|e| e.to_string())?;
    Ok(app.can_redo())
}

#[tauri::command]
fn load_sample_puc19() -> Result<SequenceDocument, String> {
    parse_genbank(include_str!("../../../../examples/pUC19.gb"))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn insert_sequence(
    state: State<'_, AppHandle>,
    sequence_id: String,
    position: usize,
    insert: String,
) -> Result<SequenceDocument, String> {
    with_state(&state, |app| {
        if app.project.get_sequence(&sequence_id).is_none() {
            return Err("Sequence not found".into());
        }
        app.record_change(
            "insert_sequence",
            format!("Inserted {} bp", insert.len()),
            sequence_id.clone(),
            serde_json::json!({ "position": position }),
        );
        let seq = app
            .project
            .get_sequence_mut(&sequence_id)
            .expect("sequence exists");
        let insert = normalize_sequence(&insert);
        let pos = position.min(seq.sequence.len());
        seq.sequence.insert_str(pos, &insert);
        for feature in &mut seq.features {
            if feature.start >= pos {
                feature.start += insert.len();
            }
            if feature.end >= pos {
                feature.end += insert.len();
            }
        }
        seq.touch();
        Ok(seq.clone())
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut app_state = AppState::new();
    app_state.save_snapshot();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(AppHandle {
            state: Mutex::new(app_state),
        })
        .invoke_handler(tauri::generate_handler![
            get_project,
            get_sequence,
            get_sequence_stats,
            save_project,
            open_project,
            import_text,
            add_sequences,
            remove_sequence,
            update_sequence,
            add_feature,
            update_feature,
            delete_feature,
            set_topology,
            reverse_complement_sequence,
            export_sequence,
            list_enzymes,
            find_restriction_sites,
            simulate_restriction_digest,
            detect_orfs,
            get_history,
            undo,
            redo,
            can_undo,
            can_redo,
            load_sample_puc19,
            insert_sequence,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}