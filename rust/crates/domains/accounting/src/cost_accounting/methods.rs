//! Costing methods: one approved method revision applies to a scope and period. Methods on incompatible bases are not
//! applied together.

pub mod activity_based;
pub mod job_costing;
pub mod process_costing;
pub mod standard_costing;

pub fn resolve<'a>(approved: &[(&'a str, u32)]) -> Result<(&'a str, u32), String> {
    match approved {
        [only] => Ok(*only),
        [] => Err("No costing method is approved for this scope.".into()),
        _ => Err("More than one costing method is approved for the same scope and period.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_method_per_scope() {
        assert_eq!(resolve(&[("job", 2)]).unwrap(), ("job", 2));
        assert!(resolve(&[("job", 2), ("process", 1)]).is_err());
    }
}
