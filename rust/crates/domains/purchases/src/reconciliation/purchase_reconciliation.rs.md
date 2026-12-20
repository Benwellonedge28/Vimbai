<!-- Compare actual acceptance versus purchase and receipt facts; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare actual acceptance versus purchase and receipt facts.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Counts, units and scoped owner stages remain distinct; never promote observed receipts into acceptance. 12 ordered,10 received,9 accepted,1 held.

# Integration

~~~text
Qualified scoped purchase reconciliation source and exact declared references
   ↓
Compare actual acceptance versus purchase and receipt facts
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped purchase reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating purchase reconciliation

# Resource safety

Verify live grant before purchase reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched purchase reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and purchase reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 12 ordered,10 received,9 accepted,1 held
