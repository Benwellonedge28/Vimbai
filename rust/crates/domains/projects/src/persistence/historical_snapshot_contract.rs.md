<!-- Restored active pointer proof; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify snapshot only when active edition is witnessed.

# Does not own

This file does not own activating writer or reissuing effects.

# Invariants

Valid snapshot bytes with wrong active edition do not qualify writable recovery.

# Integration

~~~text
Restored snapshot metadata and qualified active pointer
   ↓
Restored active pointer proof
   ↓
Activation reviewer
~~~

# Scalability

Validate scoped evidence read sets.

# Determinism

Freeze manifest cut and current owner revision.

# Resource safety

Fence write path until mismatch repair qualified.

# Errors

ActiveEditionMismatch.

# Serialization

Preserve snapshot and expected/observed pointer separately.

# Testing

**Proposed; NotRun.** Restore wrong active pointer; no writes; recover original result after repair.
