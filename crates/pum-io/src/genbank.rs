use pum_core::{Feature, FeatureSegment, SequenceDocument, Strand, Topology};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GenBankError {
    #[error("missing LOCUS line")]
    MissingLocus,
    #[error("missing ORIGIN section")]
    MissingOrigin,
    #[error("parse error: {0}")]
    ParseError(String),
}

pub fn parse_genbank(content: &str) -> Result<SequenceDocument, GenBankError> {
    let lines: Vec<&str> = content.lines().collect();
    let mut name = "Untitled".to_string();
    let mut topology = Topology::Linear;
    let mut sequence = String::new();
    let mut features: Vec<Feature> = Vec::new();
    let mut in_origin = false;
    let mut in_features = false;
    let mut current_feature: Option<FeatureBuilder> = None;
    let mut metadata = std::collections::HashMap::new();

    for line in &lines {
        if line.starts_with("LOCUS") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                name = parts[1].to_string();
            }
            if line.contains("circular") {
                topology = Topology::Circular;
            }
        } else if line.starts_with("DEFINITION") {
            metadata.insert(
                "definition".into(),
                line.replace("DEFINITION", "").trim().to_string(),
            );
        } else if line.starts_with("ACCESSION") {
            metadata.insert(
                "accession".into(),
                line.replace("ACCESSION", "").trim().to_string(),
            );
        } else if line.starts_with("FEATURES") {
            in_features = true;
            in_origin = false;
        } else if line.starts_with("ORIGIN") {
            in_origin = true;
            in_features = false;
            if let Some(fb) = current_feature.take() {
                features.push(fb.build());
            }
        } else if line.starts_with("//") {
            break;
        } else if in_features {
            if is_feature_header_line(line) {
                if let Some(fb) = current_feature.take() {
                    features.push(fb.build());
                }
                if let Some(fb) = parse_feature_header(line) {
                    current_feature = Some(fb);
                }
            } else if let Some(ref mut fb) = current_feature {
                parse_feature_qualifier(line, fb);
            }
        } else if in_origin {
            let seq_part: String = line
                .chars()
                .filter(|c| c.is_ascii_digit() || c.is_ascii_alphabetic())
                .filter(|c| c.is_ascii_alphabetic())
                .collect();
            sequence.push_str(&seq_part);
        }
    }

    if let Some(fb) = current_feature.take() {
        features.push(fb.build());
    }

    if sequence.is_empty() {
        return Err(GenBankError::MissingOrigin);
    }

    let mut doc = SequenceDocument::new(name, sequence, topology);
    doc.features = features
        .into_iter()
        .filter(|f| f.feature_type != "source")
        .collect();
    doc.metadata = metadata;
    Ok(doc)
}

fn is_feature_header_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('/') {
        return false;
    }
    let head = trimmed.split_whitespace().next().unwrap_or("");
    if !head.chars().all(|c| c.is_ascii_alphabetic() || c == '_') {
        return false;
    }
    // Accept ranges (1..100), single points (5), joins, complements
    trimmed.contains("..")
        || trimmed.contains("join")
        || trimmed.contains("complement")
        || trimmed
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.chars().all(|c| c.is_ascii_digit() || c == '<' || c == '>').then_some(()))
            .is_some()
}

struct FeatureBuilder {
    feature_type: String,
    start: usize,
    end: usize,
    strand: Strand,
    label: String,
    qualifiers: std::collections::HashMap<String, String>,
    open_qualifier_key: Option<String>,
    location_raw: Option<String>,
    segments: Vec<FeatureSegment>,
}

impl FeatureBuilder {
    fn build(self) -> Feature {
        let mut f = Feature::new(
            self.feature_type,
            self.start,
            self.end,
            self.strand,
            if self.label.is_empty() {
                "feature"
            } else {
                &self.label
            },
        );
        f.qualifiers = self.qualifiers;
        f.segments = self.segments;
        if let Some(raw) = self.location_raw {
            f.qualifiers.insert("_location_raw".into(), raw);
        }
        f
    }
}

struct ParsedLocation {
    start: usize,
    end: usize,
    strand: Strand,
    segments: Vec<FeatureSegment>,
    location_raw: Option<String>,
}

fn parse_feature_header(line: &str) -> Option<FeatureBuilder> {
    let trimmed = line.trim();
    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let feature_type = parts.next()?.to_string();
    let location = parts.next()?.trim().replace(' ', "");
    let parsed = parse_location(&location)?;
    Some(FeatureBuilder {
        feature_type,
        start: parsed.start,
        end: parsed.end,
        strand: parsed.strand,
        label: String::new(),
        qualifiers: std::collections::HashMap::new(),
        open_qualifier_key: None,
        location_raw: parsed.location_raw,
        segments: parsed.segments,
    })
}

fn parse_location(loc: &str) -> Option<ParsedLocation> {
    let strand = if loc.contains("complement") {
        Strand::Reverse
    } else {
        Strand::Forward
    };
    let cleaned = loc
        .replace("complement(", "")
        .replace(')', "")
        .replace("<", "")
        .replace(">", "")
        .replace("join", "")
        .replace("order", "");

    let nums: Vec<usize> = cleaned
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect();

    if nums.is_empty() {
        return None;
    }

    let is_compound = loc.contains("join") || loc.contains("order");
    let mut segments = Vec::new();
    if is_compound && nums.len() >= 2 {
        let pairs: Vec<_> = nums.chunks(2).filter(|c| c.len() == 2).collect();
        for pair in pairs {
            let s = pair[0].saturating_sub(1);
            let e = pair[1];
            segments.push(FeatureSegment { start: s, end: e });
        }
    }

    let start = segments
        .first()
        .map(|s| s.start)
        .unwrap_or_else(|| nums.iter().min().copied().unwrap_or(nums[0]).saturating_sub(1));
    let end = segments
        .last()
        .map(|s| s.end)
        .unwrap_or(*nums.iter().max().unwrap_or(&nums[0]));

    if nums.len() == 1 && !loc.contains("..") {
        return Some(ParsedLocation {
            start,
            end: start + 1,
            strand,
            segments: vec![FeatureSegment {
                start,
                end: start + 1,
            }],
            location_raw: None,
        });
    }

    if segments.is_empty() {
        let s = nums.iter().min().copied().unwrap_or(nums[0]).saturating_sub(1);
        let e = *nums.iter().max().unwrap_or(&nums[0]);
        segments.push(FeatureSegment { start: s, end: e });
    }

    Some(ParsedLocation {
        start,
        end,
        strand,
        segments,
        location_raw: is_compound.then(|| loc.to_string()),
    })
}

fn parse_feature_qualifier(line: &str, fb: &mut FeatureBuilder) {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix('/') {
        if let Some((key, value)) = rest.split_once('=') {
            let val = value.trim_matches('"').to_string();
            apply_qualifier(fb, key, val);
        } else {
            fb.qualifiers.insert(rest.to_string(), "true".into());
            fb.open_qualifier_key = Some(rest.to_string());
        }
    } else if !trimmed.is_empty() {
        if let Some(ref key) = fb.open_qualifier_key.clone() {
            let cont = trimmed.trim_matches('"');
            if let Some(existing) = fb.qualifiers.get_mut(key) {
                existing.push(' ');
                existing.push_str(cont);
            }
        }
    }
}

fn apply_qualifier(fb: &mut FeatureBuilder, key: &str, val: String) {
    if matches!(key, "label" | "gene" | "product" | "note") && fb.label.is_empty() {
        fb.label = truncate_label(&val);
    }
    fb.qualifiers.insert(key.to_string(), val);
    fb.open_qualifier_key = Some(key.to_string());
}

fn truncate_label(s: &str) -> String {
    let one_line = s.replace(['\n', ';'], " ");
    if one_line.len() > 48 {
        format!("{}…", &one_line[..45])
    } else {
        one_line
    }
}

pub fn write_genbank(doc: &SequenceDocument) -> String {
    let topo = match doc.topology {
        Topology::Circular => "circular",
        Topology::Linear => "linear",
    };
    let mut out = format!(
        "LOCUS       {:<16} {:>11} bp ds-DNA     {} UNK 01-JAN-2026\n",
        truncate(&doc.name, 16),
        doc.length(),
        topo
    );
    out.push_str("DEFINITION  .\n");
    out.push_str("ACCESSION   .\n");
    out.push_str("VERSION     .\n");
    out.push_str("KEYWORDS    .\n");
    out.push_str("SOURCE      .\n");
    out.push_str("  ORGANISM  .\n");
    out.push_str("FEATURES             Location/Qualifiers\n");

    for feature in &doc.features {
        let segs = feature.display_segments(doc.length());
        let range = if segs.len() > 1 {
            let parts: Vec<String> = segs
                .iter()
                .map(|s| format!("{}..{}", s.start + 1, s.end))
                .collect();
            format!("join({})", parts.join(","))
        } else {
            format!("{}..{}", segs[0].start + 1, segs[0].end)
        };
        let location = match feature.strand {
            Strand::Forward => range,
            Strand::Reverse => format!("complement({range})"),
        };
        out.push_str(&format!("     {} {}\n", pad_type(&feature.feature_type), location));
        out.push_str(&format!("                     /label=\"{}\"\n", feature.label));
        for (k, v) in &feature.qualifiers {
            if k != "label" && !k.starts_with('_') {
                out.push_str(&format!("                     /{}=\"{}\"\n", k, v));
            }
        }
    }

    out.push_str("ORIGIN\n");
    for (i, chunk) in doc.sequence.as_bytes().chunks(60).enumerate() {
        let pos = i * 60 + 1;
        out.push_str(&format!("{:>9} ", pos));
        for (j, base) in chunk.iter().enumerate() {
            if j > 0 && j % 10 == 0 {
                out.push(' ');
            }
            out.push(*base as char);
        }
        out.push('\n');
    }
    out.push_str("//\n");
    out
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        s[..max].to_string()
    }
}

fn pad_type(t: &str) -> String {
    format!("{:width$}", t, width = 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_puc19_sample() {
        let content = include_str!("../../../examples/pUC19.gb");
        let doc = parse_genbank(content).expect("pUC19 should parse");
        assert_eq!(doc.length(), 2686);
        assert_eq!(doc.topology, Topology::Circular);
        assert!(!doc.features.is_empty());
    }

    #[test]
    fn parses_minimal_genbank() {
        let gb = r#"LOCUS       Test                10 bp ds-DNA     circular UNK
FEATURES             Location/Qualifiers
     promoter        1..5
                     /label="P1"
ORIGIN
        1 atgcatgcat
//
"#;
        let doc = parse_genbank(gb).unwrap();
        assert_eq!(doc.length(), 10);
        assert_eq!(doc.topology, Topology::Circular);
        assert_eq!(doc.features.len(), 1);
    }

    #[test]
    fn genbank_round_trip_preserves_features() {
        let gb = r#"LOCUS       RTTest              100 bp ds-DNA     circular UNK
FEATURES             Location/Qualifiers
     CDS             join(80..100,1..20)
                     /label="wrap CDS"
     promoter        5
                     /label="P5"
ORIGIN
        1 aaaaaaaaaa aaaaaaaaaa aaaaaaaaaa aaaaaaaaaa aaaaaaaaaa aaaaaaaaaa
       61 aaaaaaaaaa aaaaaaaaaa aaaaaaaaaa aaaaaaaaaa
//
"#;
        let doc = parse_genbank(gb).unwrap();
        assert_eq!(doc.features.len(), 2);
        let wrap = doc.features.iter().find(|f| f.label == "wrap CDS").unwrap();
        assert_eq!(wrap.segments.len(), 2);
        assert_eq!(wrap.segments[0].start, 79);
        assert_eq!(wrap.segments[1].end, 20);

        let written = write_genbank(&doc);
        let round = parse_genbank(&written).unwrap();
        let wrap2 = round.features.iter().find(|f| f.label == "wrap CDS").unwrap();
        assert_eq!(wrap2.segments.len(), 2);
        assert_eq!(wrap2.segments[0].start, wrap.segments[0].start);
        assert_eq!(wrap2.segments[1].end, wrap.segments[1].end);
    }

    #[test]
    fn puc19_feature_labels_and_coords() {
        let content = include_str!("../../../examples/pUC19.gb");
        let doc = parse_genbank(content).expect("pUC19 should parse");
        assert!(!doc.features.iter().any(|f| f.feature_type == "source"));
        let poly = doc
            .features
            .iter()
            .find(|f| f.label.contains("polylinker"))
            .expect("polylinker feature");
        assert_eq!(poly.start, 232);
        assert_eq!(poly.end, 289);
        assert_eq!(poly.end - poly.start, 57);
    }
}
