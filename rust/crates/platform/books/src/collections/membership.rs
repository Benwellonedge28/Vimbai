//! Who could see a collection in the past, kept linked to the owner scope they belonged to then. Migrating the
//! collection does not move those people into another scope.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastMember {
    pub user: String,
    pub owner_scope: String,
}

pub fn after_migration(members: &[PastMember]) -> Vec<PastMember> {
    members.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn past_members_keep_their_original_scope() {
        let members = [PastMember {
            user: "rudo".into(),
            owner_scope: "household-a".into(),
        }];
        assert_eq!(after_migration(&members), members);
    }
}
