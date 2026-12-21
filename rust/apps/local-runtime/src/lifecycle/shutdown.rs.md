<!-- Checkpointed local shutdown; planned design only, no implementation claimed. -->

# Ownership

This file owns draining local admission and capturing the final durable checkpoint.

# Does not own

This file does not own proving owner effect completion or withdrawing Book authority.

# Invariants

Shutdown stops new admissions; admitted but unresolved effects remain resumable and not cancelled merely by stopping.

# Integration

~~~text
Local stop request and recorded progress
   ↓
Checkpointed local shutdown
   ↓
Runtime lifecycle status
~~~

# Scalability

Drain within a configured budget, without imposing semantic count limits.

# Determinism

Order the shutdown record by scope and committed checkpoint.

# Resource safety

Budget expiration retains durable evidence and leaves unknown work unknown.

# Errors

GracefulStop, StopTimedOut and PendingEffects differ.

# Serialization

Persist shutdown reason, checkpoint and unresolved operation refs.

# Testing

**Proposed; NotRun.** Stop during pending work and verify only durable progress is reported, with remainder resumable.
