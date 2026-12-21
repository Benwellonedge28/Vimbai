<!-- Leave amendment distinct from replay; planned design only, no implementation claimed. -->

# Ownership

This file owns stage linked exact-unit change without modifying consumed original.

# Does not own

This file does not own altering approved movements retroactively.

# Invariants

Request 0.75 amended scope doesn't duplicate or erase receipt if already consumed.

# Integration

~~~text
Prior request/receipt and proposed new duration
   ↓
Leave amendment distinct from replay
   ↓
Leave review
~~~

# Scalability

Page linked scoped revisions.

# Determinism

Use expected revision and canonical changed digest.

# Resource safety

No write while prior outcome unknown.

# Errors

IntentConflict, ReceiptUnknown.

# Serialization

Retain original accepted movement and new draft.

# Testing

**Proposed; NotRun.** Changed replay leaves 1.75 until independently authorized adjustment.
