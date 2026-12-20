<!-- Location-keyed stock balances; planned design only, no implementation claimed. -->

# Ownership

This file owns location-keyed stock balances at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Swapping lot IDs between equal-total warehouses remains detectable.

# Integration

~~~text
Qualified inventory administrative evidence for stock by location
   ↓
Location-keyed stock balances
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed stock by location records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating location-keyed stock balances.

# Resource safety

Keep unauthorized or incomplete rows outside published location-keyed stock balances and never mutate source evidence on retry.

# Errors

IncompleteStockByLocationEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Swapping lot IDs between equal-total warehouses remains detectable. Verify no physical or posting side effects.
