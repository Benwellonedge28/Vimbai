//! Time in accounting: a bitemporal reading. Every fact has when it took effect and when it was known, and neither the
//! source's clocks nor the ledger's history are changed. A fact effective on day 2 and recorded on day 6 appears only in
//! views known as of day 6 or later.

pub mod backdated_events;
pub mod economic_time;
pub mod effective_intervals;
pub mod historical_queries;
pub mod knowledge_time;
pub mod late_arrivals;
pub mod posting_time;
pub mod recognition_time;
pub mod reporting_time;
pub mod restatements;
pub mod subsequent_events;

/// One fact with its two times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub id: String,
    pub effective: String,
    pub known: String,
}

/// The facts effective by `effective_cut` as they were known at `knowledge_cut`.
pub fn view<'a>(facts: &'a [Fact], effective_cut: &str, knowledge_cut: &str) -> Vec<&'a str> {
    facts
        .iter()
        .filter(|fact| {
            fact.effective.as_str() <= effective_cut && fact.known.as_str() <= knowledge_cut
        })
        .map(|fact| fact.id.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fact_appears_only_once_known() {
        let facts = vec![Fact {
            id: "f1".into(),
            effective: "day-2".into(),
            known: "day-6".into(),
        }];
        assert!(view(&facts, "day-9", "day-5").is_empty());
        assert_eq!(view(&facts, "day-9", "day-6"), vec!["f1"]);
    }
}
