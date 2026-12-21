<!-- Version useful-life estimate separately; planned design only, no implementation claimed. -->

# Ownership

This file owns version useful-life estimate separately for MethodRevision, life evidence and change cut.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

New estimate does not rewrite recorded schedules

# Integration

~~~text
Scoped MethodRevision, life evidence and change cut
   ↓
Version useful-life estimate separately
   ↓
Authorized useful life view
~~~

# Scalability

Page scoped useful life with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior useful life and scoped history.

# Serialization

Versioned scope, MethodRevision, life evidence and change cut, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Original schedule can still show USD100 floor after successor life estimate.
