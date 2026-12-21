<!-- Read aggregate limits at named policy edition; planned design only, no implementation claimed. -->

# Ownership

This file owns read aggregate limits at named policy edition for AggregateCap and period scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Policy version required for comparison

# Integration

~~~text
Scoped AggregateCap and period scope
   ↓
Read aggregate limits at named policy edition
   ↓
Authorized aggregate limit review
~~~

# Scalability

Page indexed aggregate limit records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior aggregate limit status and immutable history.

# Serialization

Versioned scope, AggregateCap and period scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Quoted amount not aggregate coverage.
