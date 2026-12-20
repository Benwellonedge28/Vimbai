<!-- Legacy bill status mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve historic bill references without marking posted.

# Does not own

This file does not own executing ledgers.

# Invariants

Legacy approved bill plus proposed journal is not a durable Ledger effect.

# Integration

~~~text
Existing bill IDs and separate owner receipt scope
   ↓
Legacy bill status mapping
   ↓
Compatibility migration
~~~

# Scalability

Map by stable original IDs.

# Determinism

Pin old label edition separately from proof.

# Resource safety

Never use proposed entry as posting proof.

# Errors

LegacyPostingUnverified.

# Serialization

Keep legacy status and owner evidence availability distinct.

# Testing

**Proposed; NotRun.** Import approved bill with draft journal only; new posted state false.
