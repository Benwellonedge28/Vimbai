<!-- Stage authorized read-only reconciliation work context; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage authorized read-only reconciliation work context.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Only qualified original outcome may be shown after interruption. Power loss receipt known distinct from unknown.

# Integration

~~~text
Qualified scoped reconciliation request source and exact declared references
   ↓
Stage authorized read-only reconciliation work context
   ↓
procurement reconciliation review and audit
~~~

# Scalability

Index scoped reconciliation request records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating reconciliation request

# Resource safety

Verify live grant before reconciliation request refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched reconciliation request keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and reconciliation request result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Power loss receipt known distinct from unknown
