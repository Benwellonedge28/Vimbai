<!-- Preserve holder assignment across migrations; planned design only, no implementation claimed. -->

# Ownership

This file owns per-holder position and source-edge trace.

# Does not own

This file does not own access roles or external owner identity.

# Invariants

Compare exact holder positions rather than only class totals

# Integration

~~~text
Issued share register
   ↓
Preserve holder assignment across migrations
   ↓
Equity view migration
~~~

# Scalability

Batch keyed reconciliation with restart checkpoint

# Determinism

Stable matching by HolderId and ClassId

# Resource safety

Reject any unknown holder mapping before cutover

# Errors

PositionLineageMismatch

# Serialization

PositionId, HolderId, ClassId, units, trace

# Testing

**Proposed; NotRun.** Two positions with same share total but swapped assignments fail activation.
