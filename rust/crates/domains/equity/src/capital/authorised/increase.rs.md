<!-- Capacity amendment proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns Read-only prior/new ceiling evidence.

# Does not own

This file does not own Payment execution, title mutation, Book grants or financial posting.

# Invariants

Proposal cannot increment ceiling or outstanding units.

# Integration

~~~text
Current ceiling and proposed issuer-approved revision
   ↓
Capacity amendment proposal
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

**Proposed; NotRun.** **NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count.
