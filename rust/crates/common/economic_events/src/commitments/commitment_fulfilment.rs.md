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
