<!-- Duplicate administrative request check; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish exact replay from different intent.

# Does not own

This file does not own performing service or posting.

# Invariants

Changed same-ID request conflicts; accepted original remains and no new effects.

# Integration

~~~text
Original command and new proposal
   ↓
Duplicate administrative request check
   ↓
Request admission
~~~

# Scalability

Resolve scoped repeat under original owner.

# Determinism

Digest exact semantic fields.

# Resource safety

No matching by display labels or total alone.

# Errors

DuplicateIntentMismatch.

# Serialization

Record original request and typed conflict.

# Testing

**Proposed; NotRun.** Retry changed quantity and preserve original result.
