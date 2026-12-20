<!-- Prove same-cut coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified or partial position evidence.

# Does not own

This file does not own Making available funds.

# Invariants

Reconcile authorized sources one at a time, preserving missing coverage.

# Integration

~~~text
Scoped independent cash observations
   ↓
Prove same-cut coverage
   ↓
Position view
~~~

# Scalability

Page allowed account list.

# Determinism

Pin expected population and cut.

# Resource safety

No latest fallback.

# Errors

CoverageIncomplete.

# Serialization

Observed and missing scope IDs.

# Testing

**Proposed; NotRun.** Unverified bank observation keeps view partial.
