//! Scheduling backups: policy revisions, requests and checkpoints. A window that has passed says nothing about whether
//! the backup ran; only its report does.

pub mod checkpoints;
pub mod policy;
pub mod requests;

pub fn finished(_window_passed: bool, report_received: bool) -> bool {
    report_received
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passed_window_is_not_a_finished_job() {
        assert!(!finished(true, false));
    }
}
