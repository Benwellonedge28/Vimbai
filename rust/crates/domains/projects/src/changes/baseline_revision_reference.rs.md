<!-- Original change baseline pointer; planned design only, no implementation claimed. -->

# Ownership

This file owns validate exact referenced approval basis.

# Does not own

This file does not own authorizing change on current pointer by default.

# Invariants

Change referencing A is not authorized for active B even if similar.

# Integration

~~~text
Original version and authoritative active pointer
   ↓
Original change baseline pointer
   ↓
Change validation
~~~

# Scalability

Read by stable revision.

# Determinism

Compare precise expected revision under commit fence.

# Resource safety

Do not rename A to B on retry.

# Errors

StaleBaseline.

# Serialization

Record both revision refs and mismatch class.

# Testing

**Proposed; NotRun.** Try A approval against B; no mutation.
