<!-- Catalogue contract: registration; planned design only, no implementation claimed. -->

# Ownership

This file owns Register qualified definition once.

# Does not own

This file does not own External vendor identity issuance.

# Invariants

Same count with swapped source refs is not identical ingestion

# Integration

~~~text
Approved staged source records
   ↓
Catalogue contract: registration
   ↓
Definition registry
~~~

# Scalability

Index original operation and qualified source

# Determinism

Canonical digest includes source links

# Resource safety

Never publish partial or duplicate staged rows

# Errors

Outcome unknown requires scoped lookup

# Serialization

Operation receipt and input digest

# Testing

**Proposed; NotRun.** Lost reply returns original result and rejects swapped records
