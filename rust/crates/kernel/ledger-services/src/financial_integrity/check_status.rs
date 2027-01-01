//! How one check came out. Each kind stays itself: an optional check that passed never covers a mandatory one that failed.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail(Vec<String>),
    /// It ran but could not decide, for the reason given.
    Indeterminate(String),
    /// It was not run, for the reason given.
    NotRun(String),
    Cancelled,
}

impl Status {
    pub fn passed(&self) -> bool {
        *self == Status::Pass
    }

    pub fn word(&self) -> &'static str {
        match self {
            Status::Pass => "pass",
            Status::Fail(_) => "fail",
            Status::Indeterminate(_) => "indeterminate",
            Status::NotRun(_) => "not_run",
            Status::Cancelled => "cancelled",
        }
    }

    pub fn of_problems(problems: Vec<String>) -> Self {
        if problems.is_empty() {
            Status::Pass
        } else {
            Status::Fail(problems)
        }
    }
}
