<!-- Original correction identity; planned design only, no implementation claimed. -->

# Ownership

This file owns admit linked approved time correction once.

# Does not own

This file does not own rewriting original observation or payroll run.

# Invariants

Lost reply resolves original receipt; revoked offline assignment cannot approve queued change.

# Integration

~~~text
Original correction operation and current authority
   ↓
Original correction identity
   ↓
Time evidence owner
~~~

# Scalability

Index immutable receipt by scoped operation.

# Determinism

Pin original digest and expected revision.

# Resource safety

Unknown cannot license new write.

# Errors

OutcomeUnknown and RevokedAuthority.

# Serialization

Preserve original and delta receipts separately.

# Testing

**Proposed; NotRun.** Kill after commit then resolve one correction; revoked replay has no effect.
