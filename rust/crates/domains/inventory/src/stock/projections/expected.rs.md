<!-- Expected stock read model; planned design only, no implementation claimed. -->

# Ownership

This file owns expected quantity at a named supply cut.

# Does not own

This file does not own actual stock receipt.

# Invariants

Expected counts cannot inflate owned on-hand.

# Integration

~~~text
Procurement order record
   ↓
Expected stock read model
   ↓
Replenishment reader
~~~

# Scalability

Read via supply key and paginated frontier.

# Determinism

Stable sort by promised window and line identity.

# Resource safety

Missing dispatch state stays unknown.

# Errors

ExpectedScopeMissing, StaleCut.

# Serialization

Report outstanding and physical buckets separately.

# Testing

**Proposed; NotRun.** Show order ten while accepted on hand remains seven.
