<!-- Retain original register history; planned design only, no implementation claimed. -->

# Ownership

This file owns append-only history lookup for an asset.

# Does not own

This file does not own rewriting original evidence.

# Invariants

Each move links immediately previous revision and exact original event

# Integration

~~~text
Asset change journal
   ↓
Retain original register history
   ↓
Review and migration
~~~

# Scalability

Stream revision ranges, allow explicit budget stops

# Determinism

Stable revision order beats client timestamp

# Resource safety

No visible partial success on abbreviated response

# Errors

HistoryGap if predecessor is missing

# Serialization

Scoped asset, predecessor and evidence cut

# Testing

**Proposed; NotRun.** Removing a predecessor cannot produce a complete migrated history claim.
