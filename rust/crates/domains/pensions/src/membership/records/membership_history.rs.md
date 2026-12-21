<!-- Read historical member identity lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns read historical member identity lineage for MemberId and recorded cutoff.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Historical view uses prior bindings, not latest labels

# Integration

~~~text
Scoped MemberId and recorded cutoff
   ↓
Read historical member identity lineage
   ↓
Authorized membership history review
~~~

# Scalability

Use indexed scoped membership history reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior membership history and history.

# Serialization

Versioned scope, MemberId and recorded cutoff, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Swapped candidate does not overwrite earlier snapshot.
