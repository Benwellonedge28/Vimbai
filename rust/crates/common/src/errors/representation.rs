//! Failures of the written form of a value.

failure_family! {
    /// Text or bytes that are not what they claim to be. The text itself is never repeated in the failure.
    RepresentationError {
        Malformed = "representation.malformed", InvalidRepresentation, "not written correctly";
        /// The value is readable, but it is not written in the one accepted form.
        NonCanonical = "representation.non_canonical", InvalidRepresentation, "not written in the accepted form";
        UnsupportedEncoding = "representation.unsupported_encoding", UnsupportedCapability, "this encoding is not supported";
    }
}
