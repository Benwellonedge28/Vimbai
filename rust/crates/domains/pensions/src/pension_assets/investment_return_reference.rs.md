<!-- Actual and expected return evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns a pension asset’s linked owner return observation.

# Does not own

This file does not own investment valuation, actuarial policy or custody.

# Invariants

Explicit actual zero stays zero; expected return does not fill a missing actual.

# Integration

~~~text
Owner return and asset-period ref
   ↓
Actual and expected return evidence
   ↓
Asset reconciliation
~~~

# Scalability

Page periods by asset scope.

# Determinism

Freeze currency, basis, period and source revision.

# Resource safety

Use read-only evidence; never launch investment action.

# Errors

MissingActual and ExpectedOnly differ from VerifiedActualZero.

# Serialization

Persist basis and exact optional return with source edition.

# Testing

**Proposed; NotRun.** USD1,000 opening and zero actual stays USD1,000 without flows despite USD25 expected.
