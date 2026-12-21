<!-- Work state context; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative data cut and execution evidence scope.

# Does not own

This file does not own work execution and posting.

# Invariants

Different owner cuts may be displayed but not merged as one committed status.

# Integration

~~~text
Work status owner
   ↓
Work state context
   ↓
Operational handoff reviewer
~~~

# Scalability

Read owner cuts independently with bounded pagination.

# Determinism

Label unavailable or stale cuts explicitly.

# Resource safety

Avoid any automatic equipment action.

# Errors

MissingCut, OwnerScopeMismatch.

# Serialization

Serialize independent source scope and cut refs.

# Testing

**Proposed; NotRun.** Eight recorded complete and five accepted stock outputs are not collapsed.
