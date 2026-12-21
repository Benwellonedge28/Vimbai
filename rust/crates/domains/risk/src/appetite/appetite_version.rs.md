<!-- Version originally approved limit context; planned design only, no implementation claimed. -->

# Ownership

This file owns version originally approved limit context for VersionTimeline and BookId.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Later policy no cross-Book fallback

# Integration

~~~text
Scoped VersionTimeline and BookId
   ↓
Version originally approved limit context
   ↓
Authorized appetite version review
~~~

# Scalability

Page indexed appetite version records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior appetite version status and immutable history.

# Serialization

Versioned scope, VersionTimeline and BookId, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Each Book retains own historical cut.
