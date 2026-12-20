<!-- Event scope before storage; planned design only, no implementation claimed. -->

# Ownership

This file owns bind authorized tenant and stream to exact candidate.

# Does not own

This file does not own granting subscription visibility.

# Invariants

Scope disagreement blocks admission/publication even on equal payload.

# Integration

~~~text
Current scope proof and candidate descriptor
   ↓
Event scope before storage
   ↓
Admission gate
~~~

# Scalability

Verify scope before indexing rows.

# Determinism

Freeze accepted scope in original key.

# Resource safety

Refuse without revealing alternate scopes.

# Errors

ScopeMismatch, AuthorityUnknown.

# Serialization

Keep safe scope-class result and private proof reference.

# Testing

**Proposed; NotRun.** Same ID/payload wrong Book rejected without broadcast.
