//! A package by its format, id, schema edition and the cut it was taken at. A format this build does not know is not read.

pub const KNOWN_FORMATS: [&str; 1] = ["vimbai-dump-1"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageRef {
    pub format: String,
    pub id: String,
    pub schema: u64,
    pub cut: u64,
}

impl PackageRef {
    pub fn known(&self) -> bool {
        KNOWN_FORMATS.contains(&self.format.as_str())
    }
}
