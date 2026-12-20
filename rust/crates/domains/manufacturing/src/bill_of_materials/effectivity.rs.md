<!-- BOM effective selection; planned design only, no implementation claimed. -->

# Ownership

This file owns approved BOM validity cut for new records.

# Does not own

This file does not own changing already released work.

# Invariants

New candidates only consume qualified editions effective at their own cut.

# Integration

~~~text
BOM revision registry
   ↓
BOM effective selection
   ↓
Planning evidence assembly
~~~

# Scalability

Search indexed effectivity windows.

# Determinism

No wall-clock dependent fallback.

# Resource safety

Overlapping qualified editions block selection.

# Errors

AmbiguousBOMEdition, BookMismatch.

# Serialization

Carry decision cut and edition ID.

# Testing

**Proposed; NotRun.** A V1 work record stays pinned after V2 becomes effective.
