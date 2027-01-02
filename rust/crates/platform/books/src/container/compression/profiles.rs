//! The compression codecs this engine knows.

use crate::errors::BookError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    Stored,
}

impl Codec {
    pub fn name(self) -> &'static str {
        match self {
            Codec::Stored => "stored",
        }
    }

    pub fn parse(name: &str) -> Result<Self, BookError> {
        match name {
            "stored" => Ok(Codec::Stored),
            other => Err(BookError::UnsupportedEdition(format!(
                "The {other} codec is not one this version reads."
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_codec_is_refused() {
        assert_eq!(Codec::parse("stored").unwrap(), Codec::Stored);
        assert!(Codec::parse("zip9").is_err());
    }
}
