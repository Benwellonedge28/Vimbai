<!-- Incomplete parallel case closure; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve closure only after qualified required steps.

# Does not own

This file does not own inferring downstream success from timeout.

# Invariants

X confirmed and Y timeout leave join incomplete independent of delivery order.

# Integration

~~~text
Scoped required steps and independent receipts
   ↓
Incomplete parallel case closure
   ↓
Case status projection
~~~

# Scalability

Page checkpoints by workflow instance.

# Determinism

Freeze required node set by definition revision.

# Resource safety

No forced closure from missing readback.

# Errors

JoinIncomplete, UnknownNodeOutcome.

# Serialization

Store per-node status and qualified closure state.

# Testing

**Proposed; NotRun.** Permute events; Y remains unknown and case open.
