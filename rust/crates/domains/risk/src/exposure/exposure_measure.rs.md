<!-- Store signed exposure evidence precisely; planned design only, no implementation claimed. -->

# Ownership

This file owns store signed exposure evidence precisely for MeasureId, scale and currency.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Unknown value not zero or conversion

# Integration

~~~text
Scoped MeasureId, scale and currency
   ↓
Store signed exposure evidence precisely
   ↓
Authorized exposure measure review
~~~

# Scalability

Page indexed exposure measure records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior exposure measure status and immutable history.

# Serialization

Versioned scope, MeasureId, scale and currency, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Missing rate gives no combined amount.
