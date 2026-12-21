<!-- Typed exact residual with mismatch source; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed exact residual with mismatch source.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Qualified fact and estimate stay separate; amount or delivery-label agreement alone cannot qualify other stages. 2.50 residual or separate wrong issuer rejection.

# Integration

~~~text
Qualified scoped discrepancy source and exact declared references
   ↓
Typed exact residual with mismatch source
   ↓
purchases reconciliation review and audit
~~~

# Scalability

Index scoped discrepancy records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating discrepancy

# Resource safety

Verify live grant before discrepancy refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched discrepancy keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and discrepancy result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 2.50 residual or separate wrong issuer rejection
