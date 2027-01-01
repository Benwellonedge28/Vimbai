//! A snapshot asked for: the Book, the level wanted and the business days. A store that cannot give the level refuses; it is not
//! quietly lowered.

use crate::foundation::ServiceError;
use crate::snapshots::consistency_level::{obtained, Level};

pub fn open(asked: Level, store_supports: Level) -> Result<Level, ServiceError> {
    let got = obtained(asked, store_supports);
    if got < asked {
        return Err(ServiceError::Refused(
            "this store cannot read at the consistency asked".into(),
        ));
    }
    Ok(got)
}
