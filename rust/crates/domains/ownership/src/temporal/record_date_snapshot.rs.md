<!-- Version record-date eligible rights snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns version record-date eligible rights snapshot for RecordDateRev and evidence by right kind.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Stale date not authorization to exercise

# Integration

~~~text
Scoped RecordDateRev and evidence by right kind
   ↓
Version record-date eligible rights snapshot
   ↓
Authorized record date snapshot review
~~~

# Scalability

Page indexed record date snapshot by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous record date snapshot and historical proof.

# Serialization

Versioned scope, RecordDateRev and evidence by right kind, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Historic reserved consent readable, new stale action blocked.
