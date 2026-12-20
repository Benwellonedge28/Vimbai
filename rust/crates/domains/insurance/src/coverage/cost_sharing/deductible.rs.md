<!-- Expose reviewed deductible basis separately; planned design only, no implementation claimed. -->

# Ownership

This file owns expose reviewed deductible basis separately for DeductibleRuleRev and assessed amount.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Deductible calculation not actual receipt

# Integration

~~~text
Scoped DeductibleRuleRev and assessed amount
   ↓
Expose reviewed deductible basis separately
   ↓
Authorized deductible review
~~~

# Scalability

Page indexed deductible records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior deductible status and immutable history.

# Serialization

Versioned scope, DeductibleRuleRev and assessed amount, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Requested100 and approved80 maintained separately.
