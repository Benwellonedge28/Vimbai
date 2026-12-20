<!-- Dated finance snapshot retained; planned design only, no implementation claimed. -->

# Ownership

This file owns read historic financial dimensions tied to original posting scope.

# Does not own

This file does not own restating ledger or adopting current alias for past.

# Invariants

After changing dimensions on date, old transaction view still shows old posted category.

# Integration

~~~text
Original posted snapshot and approved historical map
   ↓
Dated finance snapshot retained
   ↓
Department history
~~~

# Scalability

Page financial links under fixed snapshot.

# Determinism

Pin posting effective cut and dimension mapping revision.

# Resource safety

Avoid late/latest dimension substitution.

# Errors

HistoricMappingUnavailable.

# Serialization

Keep original snapshot and current map independently.

# Testing

**Proposed; NotRun.** Map department today; yesterday's journal dimension unchanged.
