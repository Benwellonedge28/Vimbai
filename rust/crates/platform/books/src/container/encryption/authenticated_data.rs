//! The data bound to each sealed chunk besides its bytes: the package, the edition, the policy revision, the segment and
//! the chunk's number. A chunk moved to another place or package no longer opens.

use super::context::Context;

pub fn for_chunk(context: &Context, segment: &str, index: u32) -> Vec<u8> {
    format!(
        "vbook|{}|{}|{}|{}|{}",
        context.package, context.edition, context.policy_revision, segment, index
    )
    .into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_chunk_place_has_its_own_data() {
        let context = Context::new("p", 1, 1).unwrap();
        assert_ne!(
            for_chunk(&context, "ledger", 0),
            for_chunk(&context, "ledger", 1)
        );
        let other = Context::new("p", 2, 1).unwrap();
        assert_ne!(
            for_chunk(&context, "ledger", 0),
            for_chunk(&other, "ledger", 0)
        );
    }
}
