//! The lineage of a request: the operation, its source and each attempt to send it, kept as separate records added in order. Several
//! attempts at one operation make one effect.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lineage {
    pub operation: String,
    pub source: String,
    attempts: Vec<String>,
}

impl Lineage {
    pub fn new(operation: &str, source: &str) -> Self {
        Self {
            operation: operation.to_owned(),
            source: source.to_owned(),
            attempts: Vec::new(),
        }
    }

    pub fn attempted(&mut self, attempt: &str) {
        self.attempts.push(attempt.to_owned());
    }

    pub fn attempts(&self) -> &[String] {
        &self.attempts
    }

    /// However many attempts, one operation makes one effect.
    pub fn effects(&self) -> usize {
        usize::from(!self.attempts.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_attempts_keep_four_references_and_make_one_effect() {
        let mut lineage = Lineage::new("X", "D");
        lineage.attempted("A1");
        lineage.attempted("A2");
        assert_eq!(
            (lineage.operation.as_str(), lineage.source.as_str()),
            ("X", "D")
        );
        assert_eq!(lineage.attempts(), ["A1", "A2"]);
        assert_eq!(lineage.effects(), 1);
    }
}
