//! Presentation: how recognised amounts are shown. A presentation basis and comparable cut stand on their own, and a
//! display adjustment is never posted back to the ledgers.

pub mod aggregation;
pub mod classification;
pub mod comparative_information;
pub mod disclosure_requirements;
pub mod offsetting;

/// A presented figure points back at the ledger balances it shows; it is not itself a posting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presented {
    pub line: String,
    pub sources: Vec<String>,
    pub posts_back: bool,
}

pub fn present(line: &str, sources: Vec<String>) -> Presented {
    Presented {
        line: line.into(),
        sources,
        posts_back: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presenting_never_posts() {
        assert!(!present("Cash", vec!["cash".into()]).posts_back);
    }
}
