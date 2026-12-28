//! Text for comparing, and text for bytes.

/// Text as a person would compare it when looking for a double: lower case, no spaces at the ends and single ones in between.
///
/// For searching only. An identifier, a password or anything that is stored or hashed stays as it was typed.
pub fn comparison_text(text: &str) -> String {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    words.join(" ")
}

/// Add bytes to `out` with their length in front, as `5:hello`. Without it "ab" then "c" could not be told from "a" then "bc".
pub fn frame(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(bytes.len().to_string().as_bytes());
    out.push(b':');
    out.extend_from_slice(bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_differ_only_in_case_and_spaces_compare_equal() {
        assert_eq!(comparison_text("  Café  du\tMonde "), "café du monde");
        assert_ne!(comparison_text("Cafe"), comparison_text("Café"));
    }

    #[test]
    fn where_one_piece_ends_and_the_next_begins_is_never_unclear() {
        let framed = |pieces: &[&str]| {
            let mut out = Vec::new();
            pieces
                .iter()
                .for_each(|piece| frame(&mut out, piece.as_bytes()));
            out
        };
        assert_eq!(framed(&["ab", "c"]), b"2:ab1:c");
        let all = [
            &["ab", "c"][..],
            &["a", "bc"],
            &["abc"],
            &["abc", ""],
            &["2:ab1:c"],
        ];
        for a in 0..all.len() {
            for b in 0..a {
                assert_ne!(framed(all[a]), framed(all[b]));
            }
        }
    }
}
