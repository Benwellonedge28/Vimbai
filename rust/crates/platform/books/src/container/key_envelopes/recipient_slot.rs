//! A slot for a named recipient. It keeps the exact recipient and the edition it was made at; receiving a container
//! with your slot in it shows neither permission nor that you received it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipientSlot {
    pub recipient: String,
    pub source_edition: u32,
}

pub fn grants_permission(_slot: &RecipientSlot) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_is_not_permission() {
        assert!(!grants_permission(&RecipientSlot {
            recipient: "rudo".into(),
            source_edition: 1
        }));
    }
}
