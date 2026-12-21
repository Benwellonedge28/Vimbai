<!-- Evaluate breach against exact owner threshold; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate breach against exact owner threshold for BookId, LimitRevision and scoped observation.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

No cross-Book borrowing of limits

# Integration

~~~text
Scoped BookId, LimitRevision and scoped observation
   ↓
Evaluate breach against exact owner threshold
   ↓
Authorized indicator breach review
~~~

# Scalability

Use indexed scoped indicator breach reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior indicator breach and history.

# Serialization

Versioned scope, BookId, LimitRevision and scoped observation, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Two Books with same exposure can report different qualified states.
