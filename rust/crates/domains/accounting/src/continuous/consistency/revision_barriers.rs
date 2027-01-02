//! Revision barriers: new data, new rules and the output computed from them are released together, and only when every
//! required piece is there.

pub struct Barrier {
    pub revision: u64,
    pub required: Vec<String>,
    pub arrived: Vec<String>,
}

impl Barrier {
    pub fn arrive(&mut self, piece: &str) {
        if !self.arrived.iter().any(|held| held == piece) {
            self.arrived.push(piece.to_owned());
        }
    }

    pub fn open(&self) -> bool {
        self.required
            .iter()
            .all(|piece| self.arrived.contains(piece))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_waits_for_every_piece() {
        let mut barrier = Barrier {
            revision: 8,
            required: vec!["facts".into(), "policy".into(), "projection".into()],
            arrived: vec![],
        };
        barrier.arrive("facts");
        barrier.arrive("policy");
        assert!(!barrier.open());
        barrier.arrive("projection");
        assert!(barrier.open());
    }
}
