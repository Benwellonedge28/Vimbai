<!-- Balance stage-specific exact units without collapsing counts; planned design only, no implementation claimed. -->

# Ownership

This file owns Balance stage-specific exact units without collapsing counts.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Counts, units and scoped owner stages remain distinct; never promote observed receipts into acceptance. One held remains among received and outside accepted9.

# Integration

~~~text
Qualified scoped quantity reconciliation source and exact declared references
   ↓
Balance stage-specific exact units without collapsing counts
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped quantity reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating quantity reconciliation

# Resource safety

Verify live grant before quantity reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched quantity reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and quantity reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** One held remains among received and outside accepted9
