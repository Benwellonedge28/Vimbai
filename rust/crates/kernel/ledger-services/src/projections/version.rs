//! A projection built under another transform or schema edition is rebuilt, not read.

use crate::projections::descriptor::Descriptor;

pub fn needs_rebuild(built_under: &Descriptor, now: &Descriptor) -> bool {
    built_under.transform != now.transform || built_under.schema != now.schema
}
