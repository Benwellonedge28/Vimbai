<!-- Registration replay and conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped initial contract registration and receipt reference.

# Does not own

This file does not own assigning legal authority or assuming execution.

# Invariants

Book and operation ID bind original request; replay resumes original result; changed intent conflicts

# Integration

~~~text
Authorized draft origin
   ↓
Registration replay and conflict
   ↓
Registry and operation reader
~~~

# Scalability

keyed receipt resolution before reservation

# Determinism

bind canonical source ref and Book to op

# Resource safety

do not leak other Book ID collisions

# Errors

ReplayConflict, WrongScope

# Serialization

contract identity and immutable registration receipt

# Testing

**Proposed; NotRun.** Lost reply replays one registration; equal title in separate Book remains distinct.
