//! Failures of a check on a value.

failure_family! {
    /// A value that was not admitted. Missing, null and wrong are three different things.
    ValidationError {
        Missing = "validation.missing", MissingValue, "required but absent";
        Null = "validation.null", MissingValue, "required but null";
        Malformed = "validation.malformed", InvalidRepresentation, "not written correctly";
        OutOfRange = "validation.out_of_range", IncompatibleValue, "outside the range allowed";
        Conflict = "validation.conflict", IncompatibleValue, "contradicts another value";
        /// More than one reading is possible, and none was chosen.
        Ambiguous = "validation.ambiguous", IncompatibleValue, "more than one reading is possible";
        /// The check ran and the answer was no.
        Failed = "validation.failed", IncompatibleValue, "a required condition does not hold";
        /// The check could not be made. That is not a yes.
        Unverified = "validation.unverified", MissingValue, "a required condition could not be checked";
    }
}
