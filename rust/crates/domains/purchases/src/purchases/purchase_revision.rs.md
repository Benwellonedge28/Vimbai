<!-- Freeze purchase revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain purchase revisions with supplier and price basis.

# Does not own

This file does not own Supplier master or order issue.

# Invariants

Approval for V1 does not authorize changed V2

# Integration

~~~text
Purchase amendment and Workflow evidence
   ↓
Freeze purchase revision
   ↓
Purchase confirmation
~~~

# Scalability

Read expected version by key

# Determinism

Changing supplier changes canonical intent

# Resource safety

No approval reuse across revisions

# Errors

Conflict before any financial effect

# Serialization

Scoped revision ID and predecessor

# Testing

**Proposed; NotRun.** Change supplier on approved 12-unit order and refuse stale proof
