//! An identity another system can carry and give back unchanged: the Book, the kind of record and its id, written as one text. Reading
//! it back gives the same three parts or a refusal.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortableId {
    pub book: String,
    pub kind: String,
    pub id: String,
}

impl PortableId {
    pub fn written(&self) -> String {
        format!("vimbai:{}:{}:{}", self.book, self.kind, self.id)
    }

    pub fn read(text: &str) -> Result<Self, LedgerError> {
        let refused = || LedgerError::Unreadable {
            what: "a portable identity",
            said: text.to_owned(),
        };
        let rest = text.strip_prefix("vimbai:").ok_or_else(refused)?;
        let mut parts = rest.splitn(3, ':');
        let (book, kind, id) = (
            parts.next().ok_or_else(refused)?,
            parts.next().ok_or_else(refused)?,
            parts.next().ok_or_else(refused)?,
        );
        if book.is_empty() || kind.is_empty() || id.is_empty() {
            return Err(refused());
        }
        Ok(Self {
            book: book.to_owned(),
            kind: kind.to_owned(),
            id: id.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identity_comes_back_unchanged_and_a_broken_one_is_refused() {
        let one = PortableId {
            book: "b1".into(),
            kind: "entry".into(),
            id: "e:7".into(),
        };
        assert_eq!(PortableId::read(&one.written()), Ok(one));
        assert!(PortableId::read("vimbai:b1:entry").is_err());
        assert!(PortableId::read("other:b1:entry:e").is_err());
    }
}
