//! Read sensitive bytes into buffers that wipe on normal return and error.

use std::io::{self, Read};

use p256::elliptic_curve::zeroize::Zeroizing;

use crate::resource_security::{admission_control::read_complete_into, budgets::ByteBudget};

pub fn read_exact_key(mut input: impl Read) -> io::Result<Zeroizing<[u8; 32]>> {
    let mut key = Zeroizing::new([0; 32]);
    input.read_exact(&mut key[..])?;
    let mut probe = Zeroizing::new([0; 1]);
    match input.read_exact(&mut probe[..]) {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(key),
        Err(error) => Err(error),
        Ok(()) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incorrect recovery key length",
        )),
    }
}

pub fn read_sensitive(input: impl Read, limit: ByteBudget) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut bytes = Zeroizing::new(Vec::new());
    read_complete_into(input, limit, &mut bytes)?;
    Ok(bytes)
}
