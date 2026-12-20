<!-- Verify exact holder allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns Position at cut or conflict.

# Does not own

This file does not own Payment execution, title mutation, Book grants or financial posting.

# Invariants

Equal units with wrong holder fail.

# Integration

~~~text
Holder class, units and scoped register proof
   ↓
Verify exact holder allocation
   ↓
Authorized scope and register review
~~~

# Scalability

Page scoped holders, classes or facts at a common source cut.

# Determinism

Pin quantity basis, scope and effective/evidence edition.

# Resource safety

No implicit effects or disclosure from admission of a projection.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **NotRun.** Two share registers total the same units with different holder assignments. Block cutover and retain history unchanged until reconciled.
