<!-- Original project command receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve original mutation intent and outbox linkage.

# Does not own

This file does not own starting a new command.

# Invariants

Commit then lost reply returns one original effect and outbox event; abort before commit creates neither.

# Integration

~~~text
Scoped original ID and immutable proposal
   ↓
Original project command receipt
   ↓
Project resume
~~~

# Scalability

Index by original ID and scope.

# Determinism

Canonical semantic digest and qualified result.

# Resource safety

No new ID while uncertain.

# Errors

PayloadConflict, OutcomeUnknown.

# Serialization

Record original attempt and owner receipt reference.

# Testing

**Proposed; NotRun.** Interrupt before and after commit and compare exact counts.
