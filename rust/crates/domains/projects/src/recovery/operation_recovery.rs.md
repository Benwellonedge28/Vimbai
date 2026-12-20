<!-- Original project effect resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns recover original committed operation and outbox trace.

# Does not own

This file does not own rerunning project work.

# Invariants

Lost reply after commit returns existing revision and occurrence; precommit abort yields none.

# Integration

~~~text
Scoped original ID and durable lookup
   ↓
Original project effect resolution
   ↓
Recovery coordinator
~~~

# Scalability

Use indexed original IDs.

# Determinism

Compare canonical digest.

# Resource safety

Unknown is not definitely absent.

# Errors

OutcomeUnknown, IntentConflict.

# Serialization

Persist original identity and confirmed receipt.

# Testing

**Proposed; NotRun.** Crash both sides of commit and verify one or zero effects.
