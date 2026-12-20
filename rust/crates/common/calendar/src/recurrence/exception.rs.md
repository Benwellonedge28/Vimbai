<!-- Recurrence exclusion targets the nominal slot; planned design only, no implementation claimed. -->

# Ownership

This file owns admitted exception to a specific series occurrence revision.

# Does not own

This file does not own generating series or cancelling executed work.

# Invariants

Exclude one nominal ID without clearing another occurrence with the same adjusted day. Duplicate identical exception is no-op and conflicting scope/revision is unqualified.

# Integration

~~~text
Approved exceptions
   ↓
Recurrence exclusion targets the nominal slot
   ↓
Recurrence expansion
~~~

# Scalability

Index exception scope and page stable keys.

# Determinism

Pin series edition and canonical nominal key.

# Resource safety

Safe Rust and no changed execution history.

# Errors

ConflictingExceptions, InvalidTarget, RevisionMismatch.

# Serialization

Exact series/edition and original occurrence ID.

# Testing

**Proposed; NotRun.** Exclude first of two shifted slots on same day: second persists in full and paged enumeration.
