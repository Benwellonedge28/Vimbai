//! The movements of one transaction, by the keeper's keys, whatever the transaction is called.

use crate::subsidiary_ledgers::movements::Movement;

pub fn transaction<'a>(movements: &'a [Movement], key_prefix: &str) -> Vec<&'a Movement> {
    movements
        .iter()
        .filter(|movement| movement.key.starts_with(key_prefix))
        .collect()
}
