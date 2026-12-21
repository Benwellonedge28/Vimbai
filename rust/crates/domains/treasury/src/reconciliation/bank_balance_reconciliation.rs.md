<!-- Compare exact original bank scopes; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent balance discrepancy.

# Does not own

This file does not own Moving money or adjusting ledger.

# Invariants

Currency and date associations required even with equal totals.

# Integration

~~~text
Bank and Treasury snapshots
   ↓
Compare exact original bank scopes
   ↓
Review
~~~

# Scalability

Page original rows.

# Determinism

Pin account and fiscal date.

# Resource safety

No guessed mapping.

# Errors

ScopeAssociationMismatch.

# Serialization

Native balances and source refs.

# Testing

**Proposed; NotRun.** Equal totals, different fiscal-year/currency IDs fail.
