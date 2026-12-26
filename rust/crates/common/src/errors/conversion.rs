//! Failures to turn one form of a value into another.

failure_family! {
    /// A conversion that cannot be done without changing the value.
    ConversionError {
        /// It can be done, but only by losing digits, and the caller asked for an exact conversion.
        Inexact = "conversion.inexact", Precision, "converting would lose digits";
        /// No rounding would help: the target cannot hold a value of this size or kind.
        Unrepresentable = "conversion.unrepresentable", Precision, "the target cannot hold this value";
        InvalidSource = "conversion.invalid_source", InvalidRepresentation, "the original is not valid";
        UnitMismatch = "conversion.unit_mismatch", IncompatibleValue, "the units do not convert to each other";
    }
}
