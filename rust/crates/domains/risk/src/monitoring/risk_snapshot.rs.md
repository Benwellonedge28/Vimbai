<!-- Freeze risk snapshot evidence links; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze risk snapshot evidence links for SnapshotId, source cut and exact record keys.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Compare actual evidence mappings, not counts only

# Integration

~~~text
Scoped SnapshotId, source cut and exact record keys
   ↓
Freeze risk snapshot evidence links
   ↓
Authorized risk snapshot review
~~~

# Scalability

Use indexed scoped risk snapshot reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior risk snapshot and history.

# Serialization

Versioned scope, SnapshotId, source cut and exact record keys, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Swapped evidence refuses activation.
