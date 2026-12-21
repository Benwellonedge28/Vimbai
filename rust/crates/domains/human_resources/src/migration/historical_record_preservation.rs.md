<!-- Retain original unsupported legacy records; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve legacy source before qualified mapping.

# Does not own

This file does not own activating target on ambiguous units.

# Invariants

Equal 1.75 under different/absent unit cannot permit cutover or erase old history.

# Integration

~~~text
Legacy source and typed target conversion proposal
   ↓
Retain original unsupported legacy records
   ↓
Cutover review
~~~

# Scalability

Stream complete scoped historical records.

# Determinism

Pin source digests and unit mappings.

# Resource safety

Keep existing route where staged evidence fails.

# Errors

UnitMismatch, HistoryIncomplete.

# Serialization

Preserve exact original units/values and typed conversion status.

# Testing

**Proposed; NotRun.** Ambiguous unit blocks new writes while original remains readable.
