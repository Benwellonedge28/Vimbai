//! The segments a container carries: records, binary content such as attachments, and indexes, each belonging to one
//! component and described by its own descriptor.

pub mod binary_content;
pub mod component;
pub mod descriptor;
pub mod indexes;
pub mod records;
pub mod validation;
