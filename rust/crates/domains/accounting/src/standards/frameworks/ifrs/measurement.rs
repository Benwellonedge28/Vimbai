//! IFRS measurement: decisions about the measurement basis go to Accounting and to the owners of qualified valuation
//! inputs. The adapter holds no formula of its own.

pub fn route(basis: &str) -> Result<&'static str, String> {
    match basis {
        "fair_value" | "value_in_use" => Ok("valuation input owner"),
        "historical_cost" | "amortised_cost" | "current_cost" | "present_value" => {
            Ok("accounting measurement")
        }
        other => Err(format!("{other} is not a basis this edition routes.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bases_route_to_their_owners() {
        assert_eq!(route("fair_value").unwrap(), "valuation input owner");
        assert_eq!(route("amortised_cost").unwrap(), "accounting measurement");
        assert!(route("rule_of_thumb").is_err());
    }
}
