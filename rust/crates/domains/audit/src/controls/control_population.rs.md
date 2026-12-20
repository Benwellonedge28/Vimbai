<!-- Freeze complete eligible population for sampling; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze complete eligible population for sampling for PopulationSnapshot and eligible row IDs.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No post hoc inclusion/exclusion

# Integration

~~~text
Scoped PopulationSnapshot and eligible row IDs
   ↓
Freeze complete eligible population for sampling
   ↓
Authorized control population review
~~~

# Scalability

Page indexed control population records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior control population status and immutable history.

# Serialization

Versioned scope, PopulationSnapshot and eligible row IDs, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 10 rows held stable before picking four.
