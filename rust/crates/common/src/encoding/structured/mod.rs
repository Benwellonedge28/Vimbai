//! Reading fields out of JSON. What is missing or wrong stays missing or wrong.

mod extraction;
mod presence;
mod validation;

pub use extraction::{
    date_field, flag_field, moment_field, number_field, read_json, text_field, whole_number_field,
};
pub use presence::field;
pub use validation::{check_fields, Checked, FieldKind, FieldRule};
