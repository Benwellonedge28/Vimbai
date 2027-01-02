//! A package's report: readable, exact, complete, and whether it is ready for its owner to look at. It never switches anything on.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageReport {
    pub readable: bool,
    pub exact: bool,
    pub complete: bool,
}

impl PackageReport {
    pub fn ready_for_review(&self) -> bool {
        self.readable && self.exact && self.complete
    }
}
