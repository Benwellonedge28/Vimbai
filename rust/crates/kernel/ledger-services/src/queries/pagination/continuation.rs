//! A page marker past the time its cut is kept asks the caller to start again.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Continue {
    Resume,
    StartAgain,
}

pub fn check(cut_kept: bool) -> Continue {
    if cut_kept {
        Continue::Resume
    } else {
        Continue::StartAgain
    }
}
