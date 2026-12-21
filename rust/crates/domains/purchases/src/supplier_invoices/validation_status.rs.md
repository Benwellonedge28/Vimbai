<!-- Typed administrative validation with mismatch reason; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed administrative validation with mismatch reason.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Qualified fact and estimate stay separate; amount or delivery-label agreement alone cannot qualify other stages. 25 billed22.50 supported and residual2.50.

# Integration

~~~text
Qualified scoped validation status source and exact declared references
   ↓
Typed administrative validation with mismatch reason
   ↓
purchases supplier_invoices review and audit
~~~

# Scalability

Index scoped validation status records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating validation status

# Resource safety

Verify live grant before validation status refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched validation status keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and validation status result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 25 billed22.50 supported and residual2.50
