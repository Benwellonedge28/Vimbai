//! The prefixes for information that count in powers of 1,024.

/// The name, the sign, and the power of two. IEC 80000-13.
pub(super) const BINARY: [(&str, &str, i16); 8] = [
    ("kibi", "Ki", 10),
    ("mebi", "Mi", 20),
    ("gibi", "Gi", 30),
    ("tebi", "Ti", 40),
    ("pebi", "Pi", 50),
    ("exbi", "Ei", 60),
    ("zebi", "Zi", 70),
    ("yobi", "Yi", 80),
];
