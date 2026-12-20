<!-- Market replay evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns ensuring staged replay uses original sequence and event identity.

# Does not own

This file does not own new publish authorization or venue order execution.

# Invariants

Exact replay reuses prior result. Changed payload under same identity drives conflict even after reconnect; no new price revision is minted.

# Integration

~~~text
Observed replay and original event index
   ↓
Market replay evidence boundary
   ↓
Stream recovery
~~~

# Scalability

Page sequences and bound reconciliation work.

# Determinism

Pin epoch and stable canonical comparison revision.

# Resource safety

Avoid mutation in lookup path or unapproved external calls.

# Errors

ScopeMismatch, OriginalUnavailable and ReplayConflict remain explicit.

# Serialization

Carry original event/stream refs and disposition separately.

# Testing

**Proposed; NotRun.** Replay same sequence/price leaves one observation; altered price keeps conflict, not new qualified value.
