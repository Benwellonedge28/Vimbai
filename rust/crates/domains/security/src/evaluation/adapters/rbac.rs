//! Ask the platform RBAC engine for an effective permission in this organisation.

use vimbai_rbac::{Decision, RbacStore};

pub(in crate::evaluation) fn baseline(
    store: &RbacStore,
    actor_id: &str,
    organisation: &str,
    permission: &str,
    now_micros: i64,
) -> Option<Decision> {
    store.check_scoped(actor_id, organisation, permission, now_micros)
}
