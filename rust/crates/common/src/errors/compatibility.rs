//! Failures to agree on a version, a format or a kind.

failure_family! {
    /// Two things that do not go together, or a version this program does not know. Nothing falls back to a neighbour.
    CompatibilityError {
        UnknownEdition = "compatibility.unknown_edition", Compatibility, "this version is not known here";
        UnknownFormat = "compatibility.unknown_format", Compatibility, "this older format is not known here";
        UnknownCode = "compatibility.unknown_code", Compatibility, "this failure code is not known here";
        UnsupportedCapability = "compatibility.unsupported_capability", UnsupportedCapability, "the operation is not supported here";
        CurrencyMismatch = "compatibility.currency_mismatch", IncompatibleValue, "the amounts are in different currencies";
        TypeMismatch = "compatibility.type_mismatch", IncompatibleValue, "the values are of different kinds";
    }
}
