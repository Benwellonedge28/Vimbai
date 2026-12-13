//! Read complete trusted documents within their configured byte budget.

use std::io::{self, Read};

use super::budgets::ByteBudget;

pub fn read_complete(reader: impl Read, budget: ByteBudget) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    read_complete_into(reader, budget, &mut bytes)?;
    Ok(bytes)
}

pub(crate) fn read_complete_into(
    reader: impl Read,
    budget: ByteBudget,
    bytes: &mut Vec<u8>,
) -> io::Result<()> {
    let limit = budget.probe_limit().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "security document byte budget is out of range",
        )
    })?;
    reader.take(limit).read_to_end(bytes)?;
    if !budget.contains(bytes.len()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "security document exceeds its byte budget",
        ));
    }
    Ok(())
}
