<!-- Historic project state across suspension; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct prior qualified progress without reopening work.

# Does not own

This file does not own erasing progress or reactivating suspend.

# Invariants

Suspension preserves accepted work; stale resume after cancel remains denied.

# Integration

~~~text
Prior admitted lifecycle snapshots and transitions
   ↓
Historic project state across suspension
   ↓
Project history read
~~~

# Scalability

Page committed revisions and same-scope proofs.

# Determinism

Use exact temporal cut and order.

# Resource safety

Never backfill current status into old History.

# Errors

HistoryCoverageUnknown.

# Serialization

Store state at requested cut and transition refs.

# Testing

**Proposed; NotRun.** Suspend then cancel; original accepted progress still visible.
