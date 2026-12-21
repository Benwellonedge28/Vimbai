<!-- Track exact allowed, received, credited and refunded units by owner; planned design only, no implementation claimed. -->

# Ownership

This file owns Track exact allowed, received, credited and refunded units by owner.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 2 authorized 1 received1 credited no refund.

# Integration

~~~text
Qualified scoped return reconciliation source and exact declared references
   ↓
Track exact allowed, received, credited and refunded units by owner
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped return reconciliation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating return reconciliation

# Resource safety

Verify live grant before return reconciliation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched return reconciliation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and return reconciliation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 2 authorized 1 received1 credited no refund
