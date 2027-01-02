//! An entry's corrections: the original kept, each reversal and replacement named beside it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Corrected {
    pub original: String,
    pub reversed_by: Option<String>,
    pub replaced_by: Option<String>,
}

pub fn of(
    original: &str,
    reversals: &[(String, String)],
    replacements: &[(String, String)],
) -> Corrected {
    let find = |pairs: &[(String, String)]| {
        pairs
            .iter()
            .find(|(_, of)| of == original)
            .map(|(by, _)| by.clone())
    };
    Corrected {
        original: original.to_owned(),
        reversed_by: find(reversals),
        replaced_by: find(replacements),
    }
}
