<!-- Scoped revision history; planned design only, no implementation claimed. -->

# Ownership

This file owns ordered view of immutable prior editions.

# Does not own

This file does not own approval, deletion or rendering.

# Invariants

Current head does not replace earlier editions or widen their readership.

# Integration

~~~text
Revision store
   ↓
Scoped revision history
   ↓
Authorized history reader
~~~

# Scalability

Page history by scoped document and fixed cutoff.

# Determinism

Stable order and exact cutoff determine matching rows.

# Resource safety

Do not return older artifact bytes without current authority.

# Errors

Withheld and Incomplete remain distinct.

# Serialization

Bind cursor to scope and included revision range.

# Testing

**Proposed; NotRun.** After R2, an authorized fixed R1 read still returns R1 unchanged.
