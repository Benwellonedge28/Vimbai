<!-- Recurring occurrence identity; planned design only, no implementation claimed. -->

# Ownership

This file owns retain one planned occurrence across scheduler restarts.

# Does not own

This file does not own dispatching substantive actions.

# Invariants

Scheduler restart cannot create duplicate instance for same series/time occurrence.

# Integration

~~~text
Versioned recurrence and scoped logical occurrence
   ↓
Recurring occurrence identity
   ↓
Activity planning
~~~

# Scalability

Page bounded occurrence windows.

# Determinism

Derive stable key from series and intended calendar instant.

# Resource safety

No automatic execution from planned occurrence.

# Errors

OccurrenceConflict, CoverUnknown.

# Serialization

Store scope and logical occurrence key.

# Testing

**Proposed; NotRun.** Replay same occurrence after restart and verify one record.
