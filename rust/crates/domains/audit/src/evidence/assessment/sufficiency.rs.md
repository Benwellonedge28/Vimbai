<!-- Assertion-specific evidence sufficiency; planned design only, no implementation claimed. -->

# Ownership

This file owns determining whether qualified procedures support a named audit assertion.

# Does not own

This file does not own certifying the engagement or assuming other assertions.

# Invariants

Occurrence evidence for one item cannot satisfy population completeness. Required skipped procedure remains NotRun.

# Integration

~~~text
Qualified test results and required assertion basis
   ↓
Assertion-specific evidence sufficiency
   ↓
Audit finding review
~~~

# Scalability

Evaluate in bounded scoped procedure groups.

# Determinism

Pin assertion, basis and test execution state.

# Resource safety

No cross-scope evidence extrapolation.

# Errors

ProcedureNotRun, AssertionMismatch and InsufficientEvidence differ.

# Serialization

Store exact qualified assertion, procedures and sufficiency state.

# Testing

**Proposed; NotRun.** Valid source for one occurrence leaves population completeness unresolved.
