<!-- Compare acquisition and independent movement proof by stage; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare acquisition and independent movement proof by stage.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Counts, units and scoped owner stages remain distinct; never promote observed receipts into acceptance. 9 accepted with separate movement evidence absent.

# Integration

~~~text
Qualified scoped inventory reconciliation source and exact declared references
   ↓
Compare acquisition and independent movement proof by stage
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped inventory reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating inventory reconciliation

# Resource safety

Verify live grant before inventory reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched inventory reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and inventory reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 9 accepted with separate movement evidence absent
