//! Slot types the reader does not know are refused, whatever they are called; none becomes a recipient.

use vimbai_books::container::envelope::key_slots::SlotType;

use crate::Lcg;

#[test]
fn unknown_slot_types_are_refused() {
    let known = [
        "recipient",
        "device",
        "institutional",
        "password",
        "recovery",
    ];
    let mut rng = Lcg(3);
    for _ in 0..200 {
        let name: String = (0..rng.below(12) + 1)
            .map(|_| char::from(b'a' + u8::try_from(rng.below(26)).unwrap()))
            .collect();
        let parsed = SlotType::parse(&name);
        assert_eq!(parsed.is_ok(), known.contains(&name.as_str()), "{name}");
    }
}
