//! Reading history needs permission now; having been a member then is not enough.

pub fn may_read(allowed_now: bool) -> bool {
    allowed_now
}
