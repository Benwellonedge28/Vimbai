<!-- Original local result after failure; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve one accepted owner outcome under current authority.

# Does not own

This file does not own executing an action again.

# Invariants

After lost commit reply recover by original ID and fence; do not duplicate.

# Integration

~~~text
Original operation, digest and current writer proof
   ↓
Original local result after failure
   ↓
Recovery readback
~~~

# Scalability

Index scoped outstanding results.

# Determinism

Use immutable accepted owner state.

# Resource safety

Unknown never permits new identity.

# Errors

OutcomeUnknown, FenceExpired.

# Serialization

Record original proof and restart epoch separately.

# Testing

**Proposed; NotRun.** Crash after commit and ensure one local effect only.
