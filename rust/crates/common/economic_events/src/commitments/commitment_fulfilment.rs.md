## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Effective partial fulfillment view; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciling qualified fulfillment and approved corrections against the recorded commitment basis.

# Does not own

This file does not own posting, settlement or proof of transport.

# Invariants

Apply only qualified relationships. Corrected observation is a versioned successor, not cumulative fulfillment.

# Integration

~~~text
Versioned commitment and independently qualified fulfillment relationships
   ↓
Effective partial fulfillment view
   ↓
Outstanding obligation reader
~~~

# Scalability

Stream applicable facts by scoped cutoff.

# Determinism

Use pinned stable ordering and exact quantity comparisons.

# Resource safety

Never count unresolved operations or mismatched units.

# Errors

UnassignedFact, OverFulfillment and UnknownCorrection differ.

# Serialization

Store committed and fulfilled measures separately with as-of edition and state.

# Testing

**Proposed; NotRun.** A later correction from six to five yields five remaining while historical balance remains four.
