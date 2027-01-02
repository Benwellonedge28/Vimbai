//! Reading a container: recognise it, open it, inspect it, unlock it when it is protected, extract its segments and
//! close it. Checking the metadata, the provider's answer, the completeness of the content and the reader's current
//! access are separate steps, and a partial read is never reported as a verified recovery.

pub mod closing;
pub mod extraction;
pub mod inspection;
pub mod opening;
pub mod recognition;
pub mod unlocking;
