<!-- Compare authorized order edition with actual purchase references; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare authorized order edition with actual purchase references.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Require exact current version and scope; approval or score evidence cannot authorize changed intent. Supplier or price changed under R2 requires new proof.

# Integration

~~~text
Qualified scoped order reconciliation source and exact declared references
   ↓
Compare authorized order edition with actual purchase references
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped order reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating order reconciliation

# Resource safety

Verify live grant before order reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched order reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and order reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Supplier or price changed under R2 requires new proof
