<!-- Bind reviewed appraisal to proper reviewer; planned design only, no implementation claimed. -->

# Ownership

This file owns bind reviewed appraisal to proper reviewer for AdjusterRef and evidence cutoff.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Assignment doesn't qualify amount or effect

# Integration

~~~text
Scoped AdjusterRef and evidence cutoff
   ↓
Bind reviewed appraisal to proper reviewer
   ↓
Authorized loss adjuster reference review
~~~

# Scalability

Page indexed loss adjuster reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior loss adjuster reference status and immutable history.

# Serialization

Versioned scope, AdjusterRef and evidence cutoff, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Prior75 estimate retained independently.
