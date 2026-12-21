<!-- Original departmental mutation identity; planned design only, no implementation claimed. -->

# Ownership

This file owns retain accepted local result independently of transport reply.

# Does not own

This file does not own rerunning downstream side effects.

# Invariants

Same original ID/digest resolves retained commit; changed intent conflicts and unknown downstream remains unknown.

# Integration

~~~text
Original request ID/digest and owner readback
   ↓
Original departmental mutation identity
   ↓
Resume coordinator
~~~

# Scalability

Index Book and original action scope.

# Determinism

Preserve canonical binding across restart.

# Resource safety

No new mutation on uncertainty.

# Errors

IntentConflict, OutcomeUnknown.

# Serialization

Keep stable operation and source decision.

# Testing

**Proposed; NotRun.** Lose reply after commit and run identical/changing replays once.
