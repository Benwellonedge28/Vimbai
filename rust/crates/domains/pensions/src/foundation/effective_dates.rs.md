<!-- Explicit service effective dates; planned design only, no implementation claimed. -->

# Ownership

This file owns explicit service effective dates from SourceInterval and recorded cut.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Backdated correction creates new edition without erasing earlier service

# Integration

~~~text
Scoped SourceInterval and recorded cut
   ↓
Explicit service effective dates
   ↓
Service review
~~~

# Scalability

Page scoped effective dates records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by service review.

# Errors

UnqualifiedEvidence keeps the original effective dates state unchanged.

# Serialization

Versioned scope, SourceInterval and recorded cut, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Overlapping correction remains visible at later cut only.
