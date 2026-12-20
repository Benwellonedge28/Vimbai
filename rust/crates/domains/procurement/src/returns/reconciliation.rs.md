<!-- Compare exact original return owner identity and received quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare exact original return owner identity and received quantities.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Resolve exact original owner evidence or retain uncertainty; no new effect on replay. Recovered reply must not duplicate supplier return.

# Integration

~~~text
Qualified scoped reconciliation source and exact declared references
   ↓
Compare exact original return owner identity and received quantities
   ↓
procurement returns review and audit
~~~

# Scalability

Index scoped reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating reconciliation

# Resource safety

Verify live grant before reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Recovered reply must not duplicate supplier return
