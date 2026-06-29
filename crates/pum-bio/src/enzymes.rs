use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReverseCutMode {
    /// Palindromic: cut downstream at `position + cut_index_reverse`.
    Downstream,
    /// Type IIS antisense: cut upstream at `position - cut_index_reverse` (wraps on circular).
    Upstream,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestrictionEnzyme {
    pub name: String,
    pub site: String,
    /// Top-strand cut offset downstream from motif start (forward recognition on top strand).
    pub cut_index_forward: usize,
    /// Offset used for reverse-strand recognition (interpretation depends on `reverse_cut_mode`).
    pub cut_index_reverse: usize,
    pub reverse_cut_mode: ReverseCutMode,
    /// Signed overhang: positive = 5′, negative = 3′, zero = blunt.
    pub overhang: i8,
}

impl RestrictionEnzyme {
    pub fn recognition_length(&self) -> usize {
        self.site.len()
    }

    pub fn top_strand_cut(&self, position: usize, strand: i8, seq_len: usize) -> usize {
        let len = seq_len.max(1);
        if strand >= 0 {
            (position + self.cut_index_forward) % len
        } else {
            match self.reverse_cut_mode {
                ReverseCutMode::Downstream => (position + self.cut_index_reverse) % len,
                ReverseCutMode::Upstream => {
                    (position + len - (self.cut_index_reverse % len)) % len
                }
            }
        }
    }
}

pub fn common_enzymes() -> Vec<RestrictionEnzyme> {
    vec![
        palindromic("EcoRI", "GAATTC", 1, 4),
        palindromic("BamHI", "GGATCC", 1, 4),
        palindromic("HindIII", "AAGCTT", 1, 4),
        palindromic("XhoI", "CTCGAG", 1, 4),
        palindromic("NotI", "GCGGCCGC", 2, 4),
        three_prime("PstI", "CTGCAG", 5, -4),
        palindromic("SalI", "GTCGAC", 1, 4),
        three_prime("KpnI", "GGTACC", 5, -4),
        three_prime("SacI", "GAGCTC", 5, -4),
        palindromic("SpeI", "ACTAGT", 1, 4),
        palindromic("NdeI", "CATATG", 2, 4),
        palindromic("XbaI", "TCTAGA", 1, 4),
        three_prime("ApaI", "GGGCCC", 5, -4),
        blunt("SmaI", "CCCGGG", 3),
        blunt("EcoRV", "GATATC", 3),
        blunt("ScaI", "AGTACT", 3),
        blunt("PvuII", "CAGCTG", 3),
        blunt("DraI", "TTTAAA", 3),
        palindromic("BglII", "AGATCT", 1, 4),
        palindromic("NcoI", "CCATGG", 1, 4),
        palindromic("AgeI", "ACCGGT", 1, 4),
        palindromic("MfeI", "CAATTG", 1, 4),
        type_iis("BsaI", "GGTCTC", 6, 5, 4),
        type_iis("BbsI", "GAAGAC", 6, 5, 4),
        type_iis("BsmBI", "CGTCTC", 6, 5, 4),
    ]
}

fn palindromic(name: &str, site: &str, cut: usize, overhang: i8) -> RestrictionEnzyme {
    RestrictionEnzyme {
        name: name.into(),
        site: site.into(),
        cut_index_forward: cut,
        cut_index_reverse: site.len() - cut,
        reverse_cut_mode: ReverseCutMode::Downstream,
        overhang,
    }
}

fn three_prime(name: &str, site: &str, cut: usize, overhang: i8) -> RestrictionEnzyme {
    RestrictionEnzyme {
        name: name.into(),
        site: site.into(),
        cut_index_forward: cut,
        cut_index_reverse: site.len() - cut,
        reverse_cut_mode: ReverseCutMode::Downstream,
        overhang,
    }
}

fn blunt(name: &str, site: &str, cut: usize) -> RestrictionEnzyme {
    RestrictionEnzyme {
        name: name.into(),
        site: site.into(),
        cut_index_forward: cut,
        cut_index_reverse: site.len() - cut,
        reverse_cut_mode: ReverseCutMode::Downstream,
        overhang: 0,
    }
}

fn type_iis(name: &str, site: &str, cut_fwd: usize, cut_rev_upstream: usize, overhang: i8) -> RestrictionEnzyme {
    RestrictionEnzyme {
        name: name.into(),
        site: site.into(),
        cut_index_forward: cut_fwd,
        cut_index_reverse: cut_rev_upstream,
        reverse_cut_mode: ReverseCutMode::Upstream,
        overhang,
    }
}

pub fn find_enzyme(name: &str) -> Option<RestrictionEnzyme> {
    common_enzymes().into_iter().find(|e| e.name == name)
}