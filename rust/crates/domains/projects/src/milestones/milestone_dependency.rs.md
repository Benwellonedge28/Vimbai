<!-- Required proof before dependent milestone; planned design only, no implementation claimed. -->

# Ownership

This file owns verify dependencies including unresolved external predecessors.

# Does not own

This file does not own automatically starting next stage.

# Invariants

Hidden predecessor leaves dependency unresolved; C→A rejected prior to changing graph.

# Integration

~~~text
Qualified graph cut and predecessor receipts
   ↓
Required proof before dependent milestone
   ↓
Milestone readiness
~~~

# Scalability

Scoped traversal with typed exhaustion.

# Determinism

Freeze edge edition and condition basis.

# Resource safety

No visibility leakage to unauthorized actors.

# Errors

PredecessorUnresolved, CycleDetected.

# Serialization

Persist exact graph edge refs and gap markers.

# Testing

**Proposed; NotRun.** Hide predecessor and dependent milestone not ready.
