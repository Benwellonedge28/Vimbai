<!-- Frozen timezone edition reference; planned design only, no implementation claimed. -->

# Ownership

This file owns identifying immutable zone transitions used in resolved historical values.

# Does not own

This file does not own activating datasets or overwriting existing timestamps.

# Invariants

New active datasets do not change old timezone edition references. Missing pinned revision remains unavailable.

# Integration

~~~text
Qualified timezone dataset and edition
   ↓
Frozen timezone edition reference
   ↓
Zone resolution and replay
~~~

# Scalability

Resolve exact version with bounded reads.

# Determinism

Keep effective and recorded dataset times separate.

# Resource safety

Do not substitute current rules when history is missing.

# Errors

EditionUnavailable and EditionConflict differ.

# Serialization

Serialize canonical zone ID and frozen dataset edition.

# Testing

**Proposed; NotRun.** Reader pinned S1 reproduces original output after S2 activates.
