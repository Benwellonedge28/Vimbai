//! Work from a device that meets other work on reconnecting is sorted: a retry of what the server has, a change made to an older
//! edition, or a different intent for the same thing. The last one written never simply wins.

#[derive(Debug, PartialEq, Eq)]
pub enum OfflineConflict {
    Retry,
    Stale,
    Competing,
}

pub fn classify(
    server_content: &str,
    server_edition: u32,
    device_content: &str,
    device_base_edition: u32,
) -> OfflineConflict {
    if device_content == server_content {
        OfflineConflict::Retry
    } else if device_base_edition < server_edition {
        OfflineConflict::Stale
    } else {
        OfflineConflict::Competing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_to_an_older_edition_is_stale_not_the_winner() {
        assert_eq!(classify("x", 3, "x", 2), OfflineConflict::Retry);
        assert_eq!(classify("x", 3, "y", 2), OfflineConflict::Stale);
        assert_eq!(classify("x", 3, "y", 3), OfflineConflict::Competing);
    }
}
