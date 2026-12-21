<!-- Conserve authorized share quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns exact units and arithmetic by class.

# Does not own

This file does not own cash valuation or share issuance permission.

# Invariants

Issued plus unissued equals authorized on same class revision

# Integration

~~~text
Confirmed share register
   ↓
Conserve authorized share quantities
   ↓
Equity capacity query
~~~

# Scalability

Use scoped incremental totals with rebuild proof

# Determinism

Exact integer or explicitly permitted unit scale

# Resource safety

Reject incompatible basis before subtraction

# Errors

QuantityBasisMismatch without effect

# Serialization

UnitQuantity, ClassId, basis revision

# Testing

**Proposed; NotRun.** Authorization 100 and confirmed issue 60 leaves 40, never implied cash.
