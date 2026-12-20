<!-- Distinguish award and observed receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish award and observed receipts for MemberCut, entitlement and scoped cash evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

A statement is not payout or posting

# Integration

~~~text
Scoped MemberCut, entitlement and scoped cash evidence
   ↓
Distinguish award and observed receipts
   ↓
Authorized entitlement statement review
~~~

# Scalability

Page indexed entitlement statement records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior entitlement statement status and immutable history.

# Serialization

Versioned scope, MemberCut, entitlement and scoped cash evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 60 approved,40 observed,20 open.
