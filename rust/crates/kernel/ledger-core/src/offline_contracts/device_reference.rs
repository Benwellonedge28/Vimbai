//! A device named by an opaque id and the generation of its authorisation. Its nickname, or the fact that it is present, gives it no
//! authority; a device from an older generation is no longer the one authorised.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRef {
    pub device: String,
    pub generation: u32,
    pub nickname: String,
}

impl DeviceRef {
    pub fn is_authorised(&self, device: &str, current_generation: u32) -> bool {
        self.device == device && self.generation == current_generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phone_reauthorised_since_is_not_the_one_authorised_and_a_nickname_proves_nothing() {
        let phone = DeviceRef {
            device: "d-7".into(),
            generation: 2,
            nickname: "Office phone".into(),
        };
        assert!(phone.is_authorised("d-7", 2));
        assert!(!phone.is_authorised("d-7", 3));
        assert!(!phone.is_authorised("Office phone", 2));
    }
}
