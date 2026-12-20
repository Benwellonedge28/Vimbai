<!-- Epoch and revision fence for local work; planned design only, no implementation claimed. -->

# Ownership

This file owns block stale administrative worker admission.

# Does not own

This file does not own overwriting original effect record.

# Invariants

After worker replacement stale writer cannot mutate; original confirmed proof remains.

# Integration

~~~text
Current owner epoch and expected revision
   ↓
Epoch and revision fence for local work
   ↓
Commit guard
~~~

# Scalability

Serialize only same scoped task keys.

# Determinism

Verify current fence and exact original operation.

# Resource safety

Reconcile unknown before retry.

# Errors

StaleFence, RevisionConflict.

# Serialization

Store current accepted fence and outcome separately.

# Testing

**Proposed; NotRun.** Stale writer after simulated lost reply denied.
