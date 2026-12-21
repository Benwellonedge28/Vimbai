<!-- Current authority for resumed work; planned design only, no implementation claimed. -->

# Ownership

This file owns admit resumption only if scope and prerequisites still current.

# Does not own

This file does not own invoking execution or overriding cancel.

# Invariants

Stale approved resume after cancellation cannot restore work release; prior progress unchanged.

# Integration

~~~text
Current state and approved resume intent
   ↓
Current authority for resumed work
   ↓
Project lifecycle
~~~

# Scalability

Serialize conflicting transition intents.

# Determinism

Check current expected revision and exact prerequisite edition.

# Resource safety

No silent override of canceled state.

# Errors

TransitionConflict, AuthorizationExpired.

# Serialization

Keep original suspend, cancel and resume refs.

# Testing

**Proposed; NotRun.** Race cancel then stale resume, cancel remains.
