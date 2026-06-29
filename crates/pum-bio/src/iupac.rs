/// IUPAC degenerate base matching (sequence base vs pattern base).
pub fn iupac_matches(seq_base: char, pattern_base: char) -> bool {
    let s = seq_base.to_ascii_uppercase();
    let p = pattern_base.to_ascii_uppercase();
    if s == p {
        return true;
    }
    let set = |c: char| -> u8 {
        match c {
            'A' => 0b0001,
            'C' => 0b0010,
            'G' => 0b0100,
            'T' | 'U' => 0b1000,
            'R' => 0b0101,
            'Y' => 0b1010,
            'S' => 0b0110,
            'W' => 0b1001,
            'K' => 0b1100,
            'M' => 0b0011,
            'B' => 0b1110,
            'D' => 0b1101,
            'H' => 0b1011,
            'V' => 0b0111,
            'N' => 0b1111,
            _ => 0,
        }
    };
    let sb = set(s);
    let pb = set(p);
    sb != 0 && pb != 0 && (sb & pb) != 0
}

pub fn pattern_matches_sequence(pattern: &str, sequence: &str) -> bool {
    if pattern.len() != sequence.len() {
        return false;
    }
    pattern
        .chars()
        .zip(sequence.chars())
        .all(|(p, s)| iupac_matches(s, p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn n_matches_any() {
        assert!(iupac_matches('A', 'N'));
        assert!(iupac_matches('G', 'n'));
    }

    #[test]
    fn degenerate_site() {
        assert!(pattern_matches_sequence("GAATTC", "GAATTC"));
        assert!(pattern_matches_sequence("GANTC", "GATTC"));
        assert!(pattern_matches_sequence("GANTC", "GACTC")); // N matches C
        assert!(pattern_matches_sequence("GARTC", "GAGTC")); // R matches G
        assert!(!pattern_matches_sequence("GARTC", "GACTC")); // R does not match C
    }
}