<!-- Resolve explicit start and end; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve explicit start and end for EffectivePeriod and bound receipt.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No assumed dates from quote

# Integration

~~~text
Scoped EffectivePeriod and bound receipt
   ↓
Resolve explicit start and end
   ↓
Authorized coverage period review
~~~

# Scalability

Page indexed coverage period records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior coverage period status and immutable history.

# Serialization

Versioned scope, EffectivePeriod and bound receipt, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Draft dates not confirmed effective.
