<!-- Personnel history revision continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve supervisor/workplace pointer history by ID.

# Does not own

This file does not own reattributing prior roles retroactively.

# Invariants

Reassignment appends new effective period with original personnel stable ID.

# Integration

~~~text
Original scoped record and approved revised assignment
   ↓
Personnel history revision continuity
   ↓
HR record history
~~~

# Scalability

Page immutable scoped revision log.

# Determinism

Bind expected predecessor and decision receipt.

# Resource safety

No correction by display alias.

# Errors

PersonnelRevisionConflict.

# Serialization

Store older and successor editions separately.

# Testing

**Proposed; NotRun.** Historical query retains prior role after update.
