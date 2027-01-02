//! How long backups are kept. A backup keeps its original ids, cut-off and metadata for as long as it is kept, and the
//! newest complete backup is never the one let go.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptBackup {
    pub id: String,
    pub taken_year: i32,
    pub complete: bool,
}

pub fn expired(backups: &[KeptBackup], years: i32, year: i32) -> Vec<&str> {
    let newest_complete = backups
        .iter()
        .filter(|one| one.complete)
        .max_by_key(|one| one.taken_year)
        .map(|one| one.id.as_str());
    backups
        .iter()
        .filter(|one| year - one.taken_year >= years && Some(one.id.as_str()) != newest_complete)
        .map(|one| one.id.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_complete_backup_is_kept() {
        let backups = [
            KeptBackup {
                id: "old".into(),
                taken_year: 2010,
                complete: true,
            },
            KeptBackup {
                id: "only-good".into(),
                taken_year: 2012,
                complete: true,
            },
        ];
        assert_eq!(expired(&backups, 5, 2027), ["old"]);
    }
}
