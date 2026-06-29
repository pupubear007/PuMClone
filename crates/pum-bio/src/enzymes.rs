use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestrictionEnzyme {
    pub name: String,
    pub site: String,
    /// Top-strand cut offset from 5' start of recognition when motif is on the top strand.
    pub cut_index_forward: usize,
    /// Top-strand cut offset from 5' start of the RC motif when recognition is on bottom strand.
    pub cut_index_reverse: usize,
    /// 5' overhang length in bp (0 = blunt, 4 = typical sticky end).
    pub overhang: i8,
}

impl RestrictionEnzyme {
    pub fn recognition_length(&self) -> usize {
        self.site.len()
    }

    pub fn top_strand_cut(&self, position: usize, strand: i8) -> usize {
        if strand >= 0 {
            position + self.cut_index_forward
        } else {
            position + self.cut_index_reverse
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
        palindromic("PstI", "CTGCAG", 5, 4),
        palindromic("SalI", "GTCGAC", 1, 4),
        palindromic("KpnI", "GGTACC", 5, 4),
        palindromic("SacI", "GAGCTC", 5, 4),
        palindromic("SpeI", "ACTAGT", 1, 4),
        palindromic("NdeI", "CATATG", 2, 4),
        palindromic("XbaI", "TCTAGA", 1, 4),
        palindromic("ApaI", "GGGCCC", 5, 4),
        palindromic("SmaI", "CCCGGG", 3, 0),
        palindromic("EcoRV", "GATATC", 3, 0),
        palindromic("ScaI", "AGTACT", 3, 0),
        palindromic("PvuII", "CAGCTG", 3, 0),
        palindromic("DraI", "TTTAAA", 3, 0),
        palindromic("BglII", "AGATCT", 1, 4),
        palindromic("NcoI", "CCATGG", 1, 4),
        palindromic("AgeI", "ACCGGT", 1, 4),
        palindromic("MfeI", "CAATTG", 1, 4),
        // Type IIS — asymmetric cut positions
        enzyme("BsaI", "GGTCTC", 7, 1, 4),
        enzyme("BbsI", "GAAGAC", 7, 1, 4),
        enzyme("BsmBI", "CGTCTC", 7, 1, 4),
    ]
}

fn palindromic(name: &str, site: &str, cut: usize, overhang: i8) -> RestrictionEnzyme {
    let rev = site.len() - cut;
    enzyme(name, site, cut, rev, overhang)
}

fn enzyme(
    name: &str,
    site: &str,
    cut_forward: usize,
    cut_reverse: usize,
    overhang: i8,
) -> RestrictionEnzyme {
    RestrictionEnzyme {
        name: name.into(),
        site: site.into(),
        cut_index_forward: cut_forward,
        cut_index_reverse: cut_reverse,
        overhang,
    }
}

pub fn find_enzyme(name: &str) -> Option<RestrictionEnzyme> {
    common_enzymes().into_iter().find(|e| e.name == name)
}