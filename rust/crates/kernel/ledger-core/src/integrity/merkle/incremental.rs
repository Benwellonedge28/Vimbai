//! Adding leaves to a tree kept as its right edge: one perfect subtree root for each set bit of the size. The root worked out from the
//! edge equals a full build over every leaf, at every size.

use crate::integrity::merkle::leaf::leaf;
use crate::integrity::merkle::node::node;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Edge {
    size: u64,
    /// Perfect subtree roots, largest first, with their heights.
    peaks: Vec<(u32, [u8; 32])>,
}

impl Edge {
    pub fn size(&self) -> u64 {
        self.size
    }

    pub fn push(&mut self, data: &[u8]) {
        let mut carry = (0u32, leaf(data));
        while let Some((height, peak)) = self.peaks.last().copied() {
            if height != carry.0 {
                break;
            }
            self.peaks.pop();
            carry = (height + 1, node(&peak, &carry.1));
        }
        self.peaks.push(carry);
        self.size += 1;
    }

    /// The root: the peaks folded from the right. None for an empty tree, whose root is fixed and needs no edge.
    pub fn root(&self) -> Option<[u8; 32]> {
        let mut peaks = self.peaks.iter().rev();
        let mut acc = peaks.next()?.1;
        for (_, peak) in peaks {
            acc = node(peak, &acc);
        }
        Some(acc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::merkle::construction::root_of;
    use crate::tests::budget;

    #[test]
    fn every_size_from_one_to_sixty_four_matches_a_full_build() {
        // MRK-03 of the design.
        let data: Vec<Vec<u8>> = (0..64u8).map(|i| vec![i]).collect();
        let mut edge = Edge::default();
        for n in 1..=64 {
            edge.push(&data[n - 1]);
            let all: Vec<&[u8]> = data[..n].iter().map(Vec::as_slice).collect();
            assert_eq!(
                edge.root(),
                Some(root_of(&all, &mut budget()).unwrap()),
                "size {n}"
            );
        }
        assert_eq!(edge.size(), 64);
    }
}
