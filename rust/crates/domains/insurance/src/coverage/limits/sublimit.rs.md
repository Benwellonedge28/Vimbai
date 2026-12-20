<!-- Bind scoped sublimit separately from main cap; planned design only, no implementation claimed. -->

# Ownership

This file owns bind scoped sublimit separately from main cap for SublimitKey and qualified PolicyCut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No fallback to full cap on missing sublimit

# Integration

~~~text
Scoped SublimitKey and qualified PolicyCut
   ↓
Bind scoped sublimit separately from main cap
   ↓
Authorized sublimit review
~~~

# Scalability

Page indexed sublimit records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior sublimit status and immutable history.

# Serialization

Versioned scope, SublimitKey and qualified PolicyCut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Unknown remains blocked.
