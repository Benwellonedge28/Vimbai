<!-- Retain distinct forecasts per fiscal basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Immutable forecast version.

# Does not own

This file does not own Retroactive Book changes.

# Invariants

F2 must not replace F1 even with same entity and amount.

# Integration

~~~text
Forecast inputs
   ↓
Retain distinct forecasts per fiscal basis
   ↓
Historical report
~~~

# Scalability

Page version history.

# Determinism

Pin fiscal calendar.

# Resource safety

No silent overwrite.

# Errors

VersionConflict.

# Serialization

Entity period and revision.

# Testing

**Proposed; NotRun.** F2 preserves F1 USD100 unchanged.
