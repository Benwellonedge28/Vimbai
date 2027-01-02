//! A projection read with how fresh it is. A stale read is labelled stale; the caller cannot make it current by holding a cursor.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read<T> {
    Current(T),
    Stale { value: T, behind: u64 },
}

pub fn read<T>(value: T, watermark: u64, head: u64) -> Read<T> {
    if watermark >= head {
        Read::Current(value)
    } else {
        Read::Stale {
            value,
            behind: head - watermark,
        }
    }
}
