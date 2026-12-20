<!-- Keep denominated use and approved limits compatible; planned design only, no implementation claimed. -->

# Ownership

This file owns keep denominated use and approved limits compatible for MeasureCut and CurrencyUnit.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No combined ratio without corresponding FX proof

# Integration

~~~text
Scoped MeasureCut and CurrencyUnit
   ↓
Keep denominated use and approved limits compatible
   ↓
Authorized appetite utilization review
~~~

# Scalability

Page indexed appetite utilization records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior appetite utilization status and immutable history.

# Serialization

Versioned scope, MeasureCut and CurrencyUnit, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** USD/EUR views remain separate.
