<!-- Split creates a new exact quantity basis; planned design only, no implementation claimed. -->

# Ownership

This file owns representing a qualified corporate split ratio and resultant unit basis.

# Does not own

This file does not own directing cash-in-lieu or rewriting ownership history.

# Invariants

Use exact approved ratio and edition. Preserve prior quantities at earlier cutoffs; unspecified fractional treatment remains unresolved.

# Integration

~~~text
Corporate action decision and scoped units
   ↓
Split creates a new exact quantity basis
   ↓
Share register projection
~~~

# Scalability

Stream holdings with exact accumulators.

# Determinism

Pin original class, cutoff and ratio.

# Resource safety

No payout, entitlement assignment or ledger effect from projection alone.

# Errors

InvalidRatio and FractionPolicyMissing differ.

# Serialization

Store rational ratio, original basis and new exact basis.

# Testing

**Proposed; NotRun.** 2-for-1 transforms ten to twenty in new edition while historical ten remains.
