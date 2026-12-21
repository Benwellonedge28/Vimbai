<!-- Retain independently approved tax basis without deciding applicability; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain independently approved tax basis without deciding applicability.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Qualified fact and estimate stay separate; amount or delivery-label agreement alone cannot qualify other stages. 2.50 unexplained can't default to tax.

# Integration

~~~text
Qualified scoped tax reconciliation source and exact declared references
   ↓
Retain independently approved tax basis without deciding applicability
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped tax reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating tax reconciliation

# Resource safety

Verify live grant before tax reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched tax reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and tax reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 2.50 unexplained can't default to tax
