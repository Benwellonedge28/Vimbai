<!-- Scope report to exact Book and fiscal entity; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified report boundary or denied.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Equal lender names cannot reuse another Book's viewer scope.

# Integration

~~~text
Current authorized actor and requested scope
   ↓
Scope report to exact Book and fiscal entity
   ↓
Authorized advisory and evidence review consumers
~~~

# Scalability

Bound scope and time windows; page original facts with fixed cursor coverage.

# Determinism

Pin source revision, native denomination and the effective cut.

# Resource safety

Do not elevate partial or stale observations into qualified actions.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source refs, separate proof state and version.

# Testing

**Proposed; NotRun.** An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt.
