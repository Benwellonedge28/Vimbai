<!-- Sales contract: amendment; planned design only, no implementation claimed. -->

# Ownership

This file owns Create a quote successor revision.

# Does not own

This file does not own Amending earlier acceptance.

# Invariants

Amendment never alters a fatally expired or already accepted snapshot

# Integration

~~~text
Scoped quote revision and edit intent
   ↓
Sales contract: amendment
   ↓
Quotation history
~~~

# Scalability

Persist changed line set with immutable predecessor

# Determinism

Canonical line IDs and prior amounts

# Resource safety

Reject stale writes before saving

# Errors

Conflict returns current revision

# Serialization

Scoped amendment ID and predecessor

# Testing

**Proposed; NotRun.** V2 editing prices leaves accepted V1 unchanged
