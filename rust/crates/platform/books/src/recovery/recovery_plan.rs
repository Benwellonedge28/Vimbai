//! A plan for recovering from several stopped operations: imports and restorations wait until the migrations and
//! backups they depend on are resolved.

use super::Interrupted;

pub fn order(operations: &[Interrupted]) -> Vec<&str> {
    let rank = |kind: &str| match kind {
        "migration" => 0,
        "backup" => 1,
        "export" => 2,
        "restoration" => 3,
        _ => 4,
    };
    let mut open: Vec<&Interrupted> = operations.iter().filter(|one| !one.finished()).collect();
    open.sort_by_key(|one| rank(one.kind));
    open.into_iter().map(|one| one.operation.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recovery::{interrupted_import, interrupted_migration};

    #[test]
    fn a_migration_is_recovered_before_an_import() {
        let stopped = [
            interrupted_import::found("imp", 0, 1),
            interrupted_migration::found("mig", 0, 1),
        ];
        assert_eq!(order(&stopped), ["mig", "imp"]);
    }
}
