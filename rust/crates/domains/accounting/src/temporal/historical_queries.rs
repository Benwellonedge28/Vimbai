//! Historical queries: the edition as known at an exact cut, with any restated reading returned separately.

pub struct Answer<'a> {
    pub as_known: Option<&'a str>,
    pub restated: Option<&'a str>,
}

pub fn answer<'a>(editions: &[(&'a str, &str, bool)], cut: &str) -> Answer<'a> {
    let as_known = editions
        .iter()
        .filter(|(_, known, restatement)| *known <= cut && !restatement)
        .map(|(id, _, _)| *id)
        .next_back();
    let restated = editions
        .iter()
        .filter(|(_, _, restatement)| *restatement)
        .map(|(id, _, _)| *id)
        .next_back();
    Answer { as_known, restated }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_restatement_is_returned_beside_the_original() {
        let editions = [
            ("feb-v1", "2027-02-28", false),
            ("feb-restated", "2027-03-05", true),
        ];
        let answer = answer(&editions, "2027-03-01");
        assert_eq!(
            (answer.as_known, answer.restated),
            (Some("feb-v1"), Some("feb-restated"))
        );
    }
}
