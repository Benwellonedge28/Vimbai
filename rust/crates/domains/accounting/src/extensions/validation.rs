//! Provider validation before activation: its schemas are admitted, its scope is in range, and the same input gives the
//! same output every time, as its stated capabilities promise.

pub fn deterministic<F: Fn(&str) -> String>(provider: F, samples: &[&str]) -> Result<(), String> {
    for sample in samples {
        let first = provider(sample);
        for _ in 0..3 {
            if provider(sample) != first {
                return Err(format!(
                    "The provider answered {sample} differently on the same input."
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn a_provider_that_changes_its_answer_is_not_activated() {
        assert!(deterministic(|input| input.to_uppercase(), &["a", "b"]).is_ok());
        let counter = Cell::new(0);
        assert!(deterministic(
            |_| {
                counter.set(counter.get() + 1);
                counter.get().to_string()
            },
            &["a"]
        )
        .is_err());
    }
}
