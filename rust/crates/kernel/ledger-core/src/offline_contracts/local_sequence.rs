//! A device numbers what it records, per device and generation. Position seven on one phone and position seven on another are two
//! records, and neither number is the server's order until the server maps it.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocalPosition {
    pub device: String,
    pub generation: u32,
    pub at: u64,
}

pub fn server_position(local: &LocalPosition, mapping: &[(LocalPosition, u64)]) -> Option<u64> {
    mapping
        .iter()
        .find(|(one, _)| one == local)
        .map(|(_, server)| *server)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_seven_on_two_phones_is_two_records_with_no_server_order_yet() {
        let at = |device: &str| LocalPosition {
            device: device.into(),
            generation: 1,
            at: 7,
        };
        assert_ne!(at("phone-a"), at("phone-b"));
        assert_eq!(server_position(&at("phone-a"), &[]), None);
        assert_eq!(
            server_position(&at("phone-a"), &[(at("phone-a"), 120)]),
            Some(120)
        );
    }
}
