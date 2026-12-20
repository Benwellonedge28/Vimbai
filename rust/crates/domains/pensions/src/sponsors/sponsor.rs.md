<!-- Use stable sponsor-to-scheme mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns use stable sponsor-to-scheme mapping for SponsorRef and scheme revision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Amount totals cannot prove sponsor/member mapping

# Integration

~~~text
Scoped SponsorRef and scheme revision
   ↓
Use stable sponsor-to-scheme mapping
   ↓
Authorized sponsor review
~~~

# Scalability

Page indexed sponsor records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior sponsor status and immutable history.

# Serialization

Versioned scope, SponsorRef and scheme revision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Changed owner binding blocks adoption.
