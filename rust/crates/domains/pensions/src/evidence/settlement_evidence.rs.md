<!-- Read and compare exact receipt to approved award; planned design only, no implementation claimed. -->

# Ownership

This file owns read and compare exact receipt to approved award for BenefitRef, observed scope and amount.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not infer coverage from posting response

# Integration

~~~text
Scoped BenefitRef, observed scope and amount
   ↓
Read and compare exact receipt to approved award
   ↓
Authorized settlement evidence review
~~~

# Scalability

Page indexed settlement evidence records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior settlement evidence status and immutable history.

# Serialization

Versioned scope, BenefitRef, observed scope and amount, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 40 observed against60 leaves20.
