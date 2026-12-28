//! Failures of a calculation.

failure_family! {
    /// A calculation that has no answer, or none that may be given.
    ///
    /// Running out of the budget is not here: that is a [`ResourceError`](crate::errors::ResourceError) and says nothing about the numbers.
    ArithmeticError {
        ZeroDenominator = "arithmetic.zero_denominator", Arithmetic, "division by zero";
        Undefined = "arithmetic.undefined", Arithmetic, "the operation has no answer for this value";
        /// The answer exists but the type asked for cannot hold it.
        Overflow = "arithmetic.overflow", Arithmetic, "the answer does not fit the type asked for";
        /// The exact answer has no end, and no rounding was named.
        Inexact = "arithmetic.inexact", Precision, "the exact answer cannot be written and no rounding was named";
        NotConverged = "arithmetic.not_converged", Arithmetic, "the method stopped without an answer";
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dividing_by_zero_is_not_the_same_as_not_converging_or_overflowing() {
        let codes = [
            ArithmeticError::ZeroDenominator,
            ArithmeticError::NotConverged,
            ArithmeticError::Overflow,
        ]
        .map(ArithmeticError::code);
        assert_eq!(
            codes,
            [
                "arithmetic.zero_denominator",
                "arithmetic.not_converged",
                "arithmetic.overflow"
            ]
        );
    }
}
