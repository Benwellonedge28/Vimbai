//! Every figure that goes into one answer was read at one cut, or the answer says they were not.

use crate::foundation::ServiceError;

pub fn one_cut(cuts: &[u64]) -> Result<u64, ServiceError> {
    match cuts.split_first() {
        Some((first, rest)) if rest.iter().all(|cut| cut == first) => Ok(*first),
        Some(_) => Err(ServiceError::IncompatibleCut),
        None => Err(ServiceError::Refused("no figures to bind".into())),
    }
}
