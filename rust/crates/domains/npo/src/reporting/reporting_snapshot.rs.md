<!-- Freeze aggregate figures and rerun disclosure gate; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze aggregate figures and rerun disclosure gate for SnapshotCut, planned/registered/delivered counts and current reader grant.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Historical aggregate preservation does not allow identity export

# Integration

~~~text
Scoped SnapshotCut, planned/registered/delivered counts and current reader grant
   ↓
Freeze aggregate figures and rerun disclosure gate
   ↓
Authorized reporting snapshot review
~~~

# Scalability

Page indexed scoped reporting snapshot records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior reporting snapshot unchanged.

# Serialization

Versioned scope, SnapshotCut, planned/registered/delivered counts and current reader grant, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** 100/70/50 remain distinct; revocation blocks named export.
