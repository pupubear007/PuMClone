use pum_core::{reverse_complement, Topology};
use serde::{Deserialize, Serialize};

use crate::enzymes::RestrictionEnzyme;
use crate::iupac::pattern_matches_sequence;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestrictionSite {
    pub enzyme: String,
    pub position: usize,
    pub strand: i8,
    pub site: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DigestFragment {
    pub start: usize,
    pub end: usize,
    pub length: usize,
    pub sequence: String,
    pub overhang_5: String,
    pub overhang_length: i8,
}

pub fn find_sites(sequence: &str, enzyme: &RestrictionEnzyme, circular: bool) -> Vec<RestrictionSite> {
    let seq = sequence.to_ascii_uppercase();
    let site = enzyme.site.to_ascii_uppercase();
    let site_len = site.len();
    let mut sites = Vec::new();

    if seq.len() < site_len {
        return sites;
    }

    let search_len = if circular {
        seq.len()
    } else {
        seq.len().saturating_sub(site_len) + 1
    };

    let rc_site = reverse_complement(&site);

    for i in 0..search_len {
        let chunk: String = (0..site_len)
            .map(|j| {
                let idx = if circular { (i + j) % seq.len() } else { i + j };
                seq.as_bytes()[idx] as char
            })
            .collect();

        if pattern_matches_sequence(&site, &chunk) {
            sites.push(RestrictionSite {
                enzyme: enzyme.name.clone(),
                position: i,
                strand: 1,
                site: chunk,
            });
        } else if pattern_matches_sequence(&rc_site, &chunk) {
            sites.push(RestrictionSite {
                enzyme: enzyme.name.clone(),
                position: i,
                strand: -1,
                site: chunk,
            });
        }
    }

    sites.sort_by_key(|s| (s.position, s.strand));
    sites.dedup_by(|a, b| a.position == b.position && a.strand == b.strand);
    sites
}

pub fn find_all_sites(
    sequence: &str,
    enzymes: &[RestrictionEnzyme],
    circular: bool,
) -> Vec<RestrictionSite> {
    let mut all = Vec::new();
    for enzyme in enzymes {
        all.extend(find_sites(sequence, enzyme, circular));
    }
    all.sort_by(|a, b| a.position.cmp(&b.position).then(a.enzyme.cmp(&b.enzyme)));
    all
}

pub fn cut_positions_for_digest(
    sites: &[RestrictionSite],
    enzyme: &RestrictionEnzyme,
    seq_len: usize,
) -> Vec<usize> {
    let mut cuts: Vec<usize> = sites
        .iter()
        .map(|s| enzyme.top_strand_cut(s.position, s.strand) % seq_len.max(1))
        .collect();
    cuts.sort();
    cuts.dedup();
    cuts
}

pub fn simulate_digest(
    sequence: &str,
    enzyme: &RestrictionEnzyme,
    topology: Topology,
) -> Vec<DigestFragment> {
    let circular = topology == Topology::Circular;
    let sites = find_sites(sequence, enzyme, circular);

    if sites.is_empty() {
        return vec![DigestFragment {
            start: 0,
            end: sequence.len(),
            length: sequence.len(),
            sequence: sequence.to_string(),
            overhang_5: String::new(),
            overhang_length: 0,
        }];
    }

    let cuts = cut_positions_for_digest(&sites, enzyme, sequence.len());

    let mut fragments = if circular {
        digest_circular(sequence, &cuts)
    } else {
        digest_linear(sequence, &cuts)
    };

    for frag in &mut fragments {
        annotate_overhang(sequence, frag, enzyme);
    }
    fragments
}

fn annotate_overhang(sequence: &str, frag: &mut DigestFragment, enzyme: &RestrictionEnzyme) {
    frag.overhang_length = enzyme.overhang;
    if enzyme.overhang == 0 || frag.end > sequence.len() {
        return;
    }
    let oh = enzyme.overhang.unsigned_abs() as usize;
    if frag.end + oh <= sequence.len() {
        frag.overhang_5 = sequence[frag.end..frag.end + oh].to_string();
    }
}

fn digest_linear(sequence: &str, cuts: &[usize]) -> Vec<DigestFragment> {
    let mut boundaries = vec![0];
    boundaries.extend(cuts.iter().copied().filter(|&c| c > 0 && c < sequence.len()));
    boundaries.push(sequence.len());
    boundaries.sort();
    boundaries.dedup();

    let mut fragments = Vec::new();
    for window in boundaries.windows(2) {
        let start = window[0];
        let end = window[1];
        if end > start {
            fragments.push(DigestFragment {
                start,
                end,
                length: end - start,
                sequence: sequence[start..end].to_string(),
                overhang_5: String::new(),
                overhang_length: 0,
            });
        }
    }
    fragments
}

fn digest_circular(sequence: &str, cuts: &[usize]) -> Vec<DigestFragment> {
    if cuts.is_empty() {
        return vec![DigestFragment {
            start: 0,
            end: sequence.len(),
            length: sequence.len(),
            sequence: sequence.to_string(),
            overhang_5: String::new(),
            overhang_length: 0,
        }];
    }

    let mut fragments = Vec::new();
    for i in 0..cuts.len() {
        let start = cuts[i];
        let end = cuts[(i + 1) % cuts.len()];
        let (frag_start, frag_end, frag_seq) = if end > start {
            (start, end, sequence[start..end].to_string())
        } else {
            (
                start,
                end + sequence.len(),
                format!("{}{}", &sequence[start..], &sequence[..end]),
            )
        };
        fragments.push(DigestFragment {
            start: frag_start,
            end: frag_end % sequence.len().max(1),
            length: frag_seq.len(),
            sequence: frag_seq,
            overhang_5: String::new(),
            overhang_length: 0,
        });
    }
    fragments
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enzymes::find_enzyme;

    #[test]
    fn finds_ecori_at_position_zero() {
        let seq = "GAATTCATGC";
        let enzyme = find_enzyme("EcoRI").unwrap();
        let sites = find_sites(seq, &enzyme, false);
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].position, 0);
        assert_eq!(sites[0].strand, 1);
    }

    #[test]
    fn ecori_cut_is_strand_aware() {
        let enzyme = find_enzyme("EcoRI").unwrap();
        let site = RestrictionSite {
            enzyme: "EcoRI".into(),
            position: 0,
            strand: 1,
            site: "GAATTC".into(),
        };
        assert_eq!(enzyme.top_strand_cut(site.position, site.strand), 1);
    }

    #[test]
    fn bsai_forward_and_reverse_cuts_differ() {
        let enzyme = find_enzyme("BsaI").unwrap();
        let fwd = enzyme.top_strand_cut(10, 1);
        let rev = enzyme.top_strand_cut(20, -1);
        assert_eq!(fwd, 17);
        assert_eq!(rev, 21);
        assert_ne!(fwd, rev);
    }

    #[test]
    fn digest_includes_overhang_metadata() {
        let seq = "A".repeat(20) + "GAATTC" + &"T".repeat(20);
        let enzyme = find_enzyme("EcoRI").unwrap();
        let frags = simulate_digest(&seq, &enzyme, Topology::Linear);
        assert_eq!(frags.len(), 2);
        assert_eq!(frags[0].overhang_length, 4);
    }

    #[test]
    fn iupac_site_matches_degenerate_sequence() {
        let enzyme = RestrictionEnzyme {
            name: "Test".into(),
            site: "GANTC".into(),
            cut_index_forward: 1,
            cut_index_reverse: 4,
            overhang: 4,
        };
        let sites = find_sites("GGATTCAAAA", &enzyme, false);
        assert_eq!(sites.len(), 1);
    }
}