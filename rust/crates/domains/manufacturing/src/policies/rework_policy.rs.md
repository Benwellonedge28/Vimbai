<!-- Administrative rework status; planned design only, no implementation claimed. -->

# Ownership

This file owns proof requirements for recording rework status.

# Does not own

This file does not own physical rework direction and quality release.

# Invariants

Reviewed rework status cannot clear held stock.

# Integration

~~~text
Administrative work event
   ↓
Administrative rework status
   ↓
Quality disposition liaison
~~~

# Scalability

Resolve only held lot refs in same scope.

# Determinism

Retain exact event and approval versions.

# Resource safety

No effect on equipment or automatic release.

# Errors

NeedsDisposition, WrongLot.

# Serialization

Store administrative status and opaque evidence ref.

# Testing

**Proposed; NotRun.** Two held units remain held after rework status accepted.
