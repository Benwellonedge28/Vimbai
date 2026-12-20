<!-- Treat committee reviewer role as scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns treat committee reviewer role as scoped evidence for CommitteeMember and ReviewerGrantVersion.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Membership alone no independent sign-off when tester same

# Integration

~~~text
Scoped CommitteeMember and ReviewerGrantVersion
   ↓
Treat committee reviewer role as scoped evidence
   ↓
Authorized audit committee reference review
~~~

# Scalability

Page indexed audit committee reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior audit committee reference status and immutable history.

# Serialization

Versioned scope, CommitteeMember and ReviewerGrantVersion, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Active separate authorized reviewer accepts same revision.
