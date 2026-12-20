<!-- Amend requisition revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Persist a successor requisition with field-level lineage.

# Does not own

This file does not own Their prior approvals or issued orders.

# Invariants

A price or quantity amendment invalidates prior intent binding

# Integration

~~~text
Expected revision and retained draft digest
   ↓
Amend requisition revision
   ↓
Workflow reevaluation
~~~

# Scalability

Write only changed aggregate nodes and history

# Determinism

Stable previous and successor keys

# Resource safety

No overwrite on stale edit

# Errors

Conflict returns original readable version

# Serialization

Revision and explicit changed fields

# Testing

**Proposed; NotRun.** Approve R1, change R2 price, preserve and reject old proof use
