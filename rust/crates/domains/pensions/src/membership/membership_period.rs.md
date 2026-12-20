<!-- Keep membership period separate from credited service; planned design only, no implementation claimed. -->

# Ownership

This file owns keep membership period separate from credited service for MemberId, interval and source edition.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Membership dates do not establish unconditional credit

# Integration

~~~text
Scoped MemberId, interval and source edition
   ↓
Keep membership period separate from credited service
   ↓
Authorized membership period review
~~~

# Scalability

Use indexed scoped membership period reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior membership period and history.

# Serialization

Versioned scope, MemberId, interval and source edition, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Overlapping service facts remain unresolved before award.
