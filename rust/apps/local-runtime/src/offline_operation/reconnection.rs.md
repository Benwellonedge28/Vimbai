<!-- Local reconnect authority handoff; planned design only, no implementation claimed. -->

# Ownership

This file owns coordinating freshness checks for local pending operations when online.

# Does not own

This file does not own making membership decisions or posting financial records.

# Invariants

A durable local draft is not authorizable from cached grants after reconnect. Obtain current owner decisions before effects.

# Integration

~~~text
Local pending operations and current owner policy ports
   ↓
Local reconnect authority handoff
   ↓
Scoped reconciliation
~~~

# Scalability

Page pending work and checkpoint processed refs.

# Determinism

Keep the original operation ID and bind authority revision per retry.

# Resource safety

Stop protected operations on unclear scope or revocation.

# Errors

Revoked, AuthorityUnavailable and PendingReconciliation remain typed.

# Serialization

Record original IDs, checkpoint and qualified decision refs.

# Testing

**Proposed; NotRun.** A revoked prior offline writer reconnects; no protected write or disclosure follows.
