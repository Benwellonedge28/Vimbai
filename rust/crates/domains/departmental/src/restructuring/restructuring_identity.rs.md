<!-- Original restructure request identity; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish exact replay from changed proposal.

# Does not own

This file does not own making or repeating owner effect.

# Invariants

After approval, different proposal content cannot use original identity to repeat cutover.

# Integration

~~~text
Scoped restructure request and canonical digest
   ↓
Original restructure request identity
   ↓
Lifecycle admission
~~~

# Scalability

Index by Book and original stable ID.

# Determinism

Bind immutable digest once before effects.

# Resource safety

Unknown outcome blocks new ID substitution.

# Errors

IntentConflict, OutcomeUnknown.

# Serialization

Keep initial ID and qualified result receipt.

# Testing

**Proposed; NotRun.** Retry altered proposal and original cutover unchanged.
