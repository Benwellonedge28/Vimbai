//! Intangible assets: amortisation starts when an eligible asset with a finite life is available for use. An asset with
//! an indefinite life gets no default life.

#[derive(Debug, PartialEq, Eq)]
pub enum Start {
    From(String),
    NotYet,
    Indefinite,
}

pub fn start(finite_life: Option<u32>, available_on: Option<&str>) -> Start {
    match (finite_life, available_on) {
        (None, _) => Start::Indefinite,
        (Some(_), Some(on)) => Start::From(on.to_owned()),
        (Some(_), None) => Start::NotYet,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_indefinite_life_gets_no_default() {
        assert_eq!(start(None, Some("2027-01-01")), Start::Indefinite);
        assert_eq!(start(Some(60), None), Start::NotYet);
        assert_eq!(
            start(Some(60), Some("2027-01-01")),
            Start::From("2027-01-01".into())
        );
    }
}
