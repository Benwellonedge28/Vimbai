//! Charge nested role relationships and permission patterns before compiling a signed snapshot.

use vimbai_rbac::Role;

pub(crate) fn charge_role_contents(remaining: usize, roles: &[Role]) -> Option<usize> {
    roles.iter().try_fold(remaining, |balance, role| {
        balance
            .checked_sub(role.inherits.len())?
            .checked_sub(role.permissions.len())?
            .checked_sub(role.denies.len())
    })
}
