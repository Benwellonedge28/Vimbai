//! The Book container: one file that carries a Book's snapshot from one place to another. It has a recognisable
//! header, a manifest, segments cut into checked chunks, and an envelope for protection, keys and signatures that other
//! owners supply. Whether a container is structurally complete, whether it is protected, and whether it was published
//! durably are three answers, never one flag, and opening a container changes no authority.
//!
//! The layout, version 1:
//!
//! ```text
//! magic "VBOOK\0" | major u16 LE | minor u16 LE | manifest length u32 LE | manifest (canonical JSON)
//! | chunks of every segment, in manifest order | container digest (64 hex bytes)
//! ```

pub mod chunking;
pub mod compatibility;
pub mod compression;
pub mod encryption;
pub mod envelope;
pub mod format;
pub mod integrity;
pub mod key_envelopes;
pub mod manifest;
pub mod reader;
pub mod segments;
pub mod serialization;
pub mod signatures;
pub mod streaming;
pub mod writer;

/// The three separate answers about a container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// Every part the manifest names is present and matches its digest.
    pub structurally_complete: bool,
    /// A protection owner's qualified result covers it.
    pub protected: bool,
    /// The writer's publication was durable.
    pub published: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_answers_stay_apart() {
        let status = Status {
            structurally_complete: true,
            protected: false,
            published: true,
        };
        assert!(status.structurally_complete && !status.protected && status.published);
    }
}
