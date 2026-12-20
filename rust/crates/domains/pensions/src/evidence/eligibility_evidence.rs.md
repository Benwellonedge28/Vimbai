<!-- Keep source overlap status explicit in eligibility proof; planned design only, no implementation claimed. -->

# Ownership

This file owns keep source overlap status explicit in eligibility proof for EligibilityCandidate and exact source intervals.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No automatic award from unreviewed overlap

# Integration

~~~text
Scoped EligibilityCandidate and exact source intervals
   ↓
Keep source overlap status explicit in eligibility proof
   ↓
Authorized eligibility evidence review
~~~

# Scalability

Page indexed eligibility evidence records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior eligibility evidence status and immutable history.

# Serialization

Versioned scope, EligibilityCandidate and exact source intervals, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Both facts retained while credit unresolved.
