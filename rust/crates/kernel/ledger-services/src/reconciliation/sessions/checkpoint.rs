//! How far a session has got: the ranges examined and the rows placed in them, kept together.

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Checkpoint {
    pub revision: u64,
    pub examined: Vec<(String, String)>,
    pub placed: Vec<String>,
}

impl Checkpoint {
    pub fn advance(&self, range: (&str, &str), placed: &[String]) -> Self {
        let mut next = self.clone();
        next.revision += 1;
        next.examined.push((range.0.to_owned(), range.1.to_owned()));
        for id in placed {
            if !next.placed.contains(id) {
                next.placed.push(id.clone());
            }
        }
        next
    }
}
