<!-- Version subclass assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns version subclass assignment for SubclassId and policy edition.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Later repricing never updates prior class fact

# Integration

~~~text
Scoped SubclassId and policy edition
   ↓
Version subclass assignment
   ↓
Authorized insurance subclass review
~~~

# Scalability

Page indexed insurance subclass records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior insurance subclass status and immutable history.

# Serialization

Versioned scope, SubclassId and policy edition, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Old quote remains reproducible.
