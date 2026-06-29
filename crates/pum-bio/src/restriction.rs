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
        .map(|s| enzyme.top_strand_cut(s.position, s.strand, seq_len))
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

    for (i, frag) in fragments.iter_mut().enumerate() {
        let cut_pos = if i + 1 < cuts.len() {
            cuts[i + 1]
        } else if circular && !cuts.is_empty() {
            cuts[0]
        } else {
            frag.end.min(sequence.len())
        };
        annotate_overhang(sequence, frag, enzyme, cuts.get(i).copied().unwrap_or(0), cut_pos);
    }
    fragments
}

fn annotate_overhang(
    sequence: &str,
    frag: &mut DigestFragment,
    enzyme: &RestrictionEnzyme,
    cut_start: usize,
    cut_end: usize,
) {
    frag.overhang_length = enzyme.overhang;
    if enzyme.overhang == 0 {
        frag.overhang_5.clear();
        return;
    }
    let oh = enzyme.overhang.unsigned_abs() as usize;
    if enzyme.overhang > 0 {
        // 5′ overhang: bases on top strand immediately 3′ of the cut
        if cut_end + oh <= sequence.len() {
            frag.overhang_5 = sequence[cut_end..cut_end + oh].to_string();
        }
    } else {
        // 3′ overhang: bases on top strand immediately 5′ of the cut
        if cut_start >= oh {
            frag.overhang_5 = sequence[cut_start - oh..cut_start].to_string();
        }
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
    fn ecori_forward_and_reverse_cuts_symmetric() {
        let enzyme = find_enzyme("EcoRI").unwrap();
        assert_eq!(enzyme.top_strand_cut(0, 1, 10), 1);
        assert_eq!(enzyme.top_strand_cut(4, -1, 10), 9);
    }

    #[test]
    fn bsai_reverse_cut_is_upstream() {
        let enzyme = find_enzyme("BsaI").unwrap();
        // GAGACC (RC of GGTCTC) at position 20 → cut 5 bp upstream at 15
        assert_eq!(enzyme.top_strand_cut(20, -1, 100), 15);
        assert_eq!(enzyme.top_strand_cut(20, 1, 100), 26);
    }

    #[test]
    fn bsai_golden_gate_overhang_on_forward_cut() {
        // Construct: ...GGTCTCa + 4bp overhang GCTT at pos 0
        let seq = "GGTCTCGCTTAAAA";
        let enzyme = find_enzyme("BsaI").unwrap();
        let frags = simulate_digest(seq, &enzyme, Topology::Linear);
        assert_eq!(frags.len(), 2);
        assert_eq!(frags[0].overhang_length, 4);
        assert_eq!(frags[0].overhang_5, "GCTT");
    }

    #[test]
    fn pst_i_has_three_prime_overhang() {
        let enzyme = find_enzyme("PstI").unwrap();
        assert!(enzyme.overhang < 0);
    }

    #[test]
    fn smai_is_blunt() {
        let enzyme = find_enzyme("SmaI").unwrap();
        let seq = "CCCGGGATGC";
        let frags = simulate_digest(seq, &enzyme, Topology::Linear);
        assert_eq!(frags.len(), 2);
        assert_eq!(frags[0].overhang_length, 0);
        assert!(frags[0].overhang_5.is_empty());
    }

    #[test]
    fn iupac_site_matches_degenerate_sequence() {
        let enzyme = RestrictionEnzyme {
            name: "Test".into(),
            site: "GANTC".into(),
            cut_index_forward: 1,
            cut_index_reverse: 4,
            reverse_cut_mode: crate::enzymes::ReverseCutMode::Downstream,
            overhang: 4,
        };
        let sites = find_sites("GGATTCAAAA", &enzyme, false);
        assert_eq!(sites.len(), 1);
    }
}