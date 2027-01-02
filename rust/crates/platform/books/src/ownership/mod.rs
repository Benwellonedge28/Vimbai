//! Who owns a Book, as Tenancy records it. Books reads ownership and keeps its evidence; it does not move it. A change
//! of legal owner is a request Tenancy decides, and it never carries the old owner's debts, stock or grants across.

pub mod administration;
pub mod continuity;
pub mod evidence;
pub mod ownership_reference;
pub mod succession_request;
