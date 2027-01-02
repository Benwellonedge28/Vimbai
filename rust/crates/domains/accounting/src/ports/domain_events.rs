//! The domain events port: versioned domain facts with their owner's original typed event id. When retrieval is incomplete,
//! it says so.

pub struct Batch {
    pub events: Vec<(String, u32)>,
    pub complete: bool,
}

pub trait DomainEvents {
    fn read(&self, owner: &str, after: Option<&str>) -> Batch;
}

pub fn all_read(batch: &Batch) -> Result<usize, String> {
    if batch.complete {
        Ok(batch.events.len())
    } else {
        Err(format!(
            "Only {} events were retrieved; more remain.",
            batch.events.len()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_incomplete_batch_says_so() {
        assert!(all_read(&Batch {
            events: vec![("sales:inv-1".into(), 2)],
            complete: false
        })
        .is_err());
        assert_eq!(
            all_read(&Batch {
                events: vec![],
                complete: true
            })
            .unwrap(),
            0
        );
    }
}
