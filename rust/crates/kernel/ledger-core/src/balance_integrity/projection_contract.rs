//! A figure worked out from the ledger, such as a report's balance, stands only with the editions it was worked out from and all of its
//! sources covered. Without them it is shown as unqualified.

#[derive(Debug, PartialEq, Eq)]
pub struct Projection<T> {
    pub value: T,
    pub source_editions: Option<Vec<u64>>,
    pub sources_complete: bool,
}

impl<T> Projection<T> {
    pub fn qualified(&self) -> bool {
        self.sources_complete
            && self
                .source_editions
                .as_ref()
                .is_some_and(|all| !all.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_without_its_editions_or_with_missing_sources_is_unqualified() {
        assert!(Projection {
            value: 5,
            source_editions: Some(vec![3]),
            sources_complete: true
        }
        .qualified());
        assert!(!Projection {
            value: 5,
            source_editions: None,
            sources_complete: true
        }
        .qualified());
        assert!(!Projection {
            value: 5,
            source_editions: Some(vec![3]),
            sources_complete: false
        }
        .qualified());
    }
}
