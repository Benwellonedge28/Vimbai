<!-- Compare exact qualified price terms and invoice value; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare exact qualified price terms and invoice value.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Qualified fact and estimate stay separate; amount or delivery-label agreement alone cannot qualify other stages. Nine*2.50 supports22.50 not25.

# Integration

~~~text
Qualified scoped price reconciliation source and exact declared references
   ↓
Compare exact qualified price terms and invoice value
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped price reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating price reconciliation

# Resource safety

Verify live grant before price reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched price reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and price reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Nine*2.50 supports22.50 not25
