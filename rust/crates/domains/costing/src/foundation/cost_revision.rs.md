<!-- Cost revision supersession; planned design only, no implementation claimed. -->

# Ownership

This file owns ordered original and corrected eligible source versions.

# Does not own

This file does not own editing original evidence or settling cash.

# Invariants

Effective USD22 supersedes effective USD20 without a net add; both accepted versions retained

# Integration

~~~text
Source component accepted by owner
   ↓
Cost revision supersession
   ↓
Cost snapshot readers
~~~

# Scalability

query indexed source lineage by version

# Determinism

pin effective cut and source sequence

# Resource safety

conflicting payload under revision refuses

# Errors

ConflictingRevision, UnknownOrigin

# Serialization

original revision and predecessor fields

# Testing

**Proposed; NotRun.** Capture USD20 twice then correct to USD22; qualified latest cost is 22.
