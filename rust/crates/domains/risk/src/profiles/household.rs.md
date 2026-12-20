<!-- Separate Household context from personal grant; planned design only, no implementation claimed. -->

# Ownership

This file owns separate household context from personal grant for HouseholdId and approved threshold.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Book profile not identity grant

# Integration

~~~text
Scoped HouseholdId and approved threshold
   ↓
Separate Household context from personal grant
   ↓
Authorized household review
~~~

# Scalability

Page indexed household records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior household status and immutable history.

# Serialization

Versioned scope, HouseholdId and approved threshold, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Shared member name does not authorize other threshold.
