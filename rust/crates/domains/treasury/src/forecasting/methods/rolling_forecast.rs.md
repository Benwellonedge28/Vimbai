<!-- Keep predecessor predictions unchanged; planned design only, no implementation claimed. -->

# Ownership

This file owns Successor with aligned horizon.

# Does not own

This file does not own Rewriting history.

# Invariants

Advance start date and explicitly qualify inherited inputs.

# Integration

~~~text
Prior forecast plus recognized cut
   ↓
Keep predecessor predictions unchanged
   ↓
Forecast view
~~~

# Scalability

Page version lineage.

# Determinism

Pin update anchor.

# Resource safety

No retroactive replacement.

# Errors

RollingCutMismatch.

# Serialization

Predecessor and successor ranges.

# Testing

**Proposed; NotRun.** New forecast year preserves earlier forecast.
