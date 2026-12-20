<!-- Gap-aware administrative batch checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns verify contiguous coverage of qualified batch items.

# Does not own

This file does not own resubmitting items or skipping failed scope check.

# Invariants

Receiving batch row9 before8 leaves checkpoint below gap despite item9 presence.

# Integration

~~~text
Scoped row identities and coverage proofs
   ↓
Gap-aware administrative batch checkpoint
   ↓
Batch review view
~~~

# Scalability

Iterate bounded range pages.

# Determinism

Pin item order and accepted proof digest.

# Resource safety

Unknown coverage cannot become complete.

# Errors

BatchCoverageIncomplete.

# Serialization

Retain present items and explicit missing ranges.

# Testing

**Proposed; NotRun.** Out-of-order batch cannot advance through9 without8.
