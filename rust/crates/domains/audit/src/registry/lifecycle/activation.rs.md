<!-- Check approved edition before making candidate active; planned design only, no implementation claimed. -->

# Ownership

This file owns check approved edition before making candidate active for ActivationDraft, ReviewEdition and artifact hash.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

R1 approval not reusable for changed R2

# Integration

~~~text
Scoped ActivationDraft, ReviewEdition and artifact hash
   ↓
Check approved edition before making candidate active
   ↓
Authorized activation review
~~~

# Scalability

Page indexed activation records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior activation status and immutable history.

# Serialization

Versioned scope, ActivationDraft, ReviewEdition and artifact hash, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Material edits must be reviewed.
