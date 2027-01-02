//! Who takes part in a Book, as Tenancy and Access Control say. Books reads memberships and shows them; it does not
//! grant roles. Putting Books in a collection changes no owner, passes on no grant and merges no history, and a Book
//! that changes legal owner does not silently carry old debts, stock or grants to the new one.

pub mod access_context;
pub mod compatibility;
pub mod invitation_request;
pub mod invitation_status;
pub mod key_delivery;
pub mod membership_reference;
pub mod membership_view;
pub mod participants;
