<!-- Compute admitted issued total only; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact issued units from same class version.

# Does not own

This file does not own Payment execution, title mutation, Book grants or financial posting.

# Invariants

Missing receipt leaves facts unqualified.

# Integration

~~~text
Scoped confirmed issue records
   ↓
Compute admitted issued total only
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
