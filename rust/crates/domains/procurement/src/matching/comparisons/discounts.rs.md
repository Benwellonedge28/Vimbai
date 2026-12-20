<!-- Compare explicitly sourced discounts independent of variance; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare explicitly sourced discounts independent of variance.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 2.50 residual not assumed discount.

# Integration

~~~text
Qualified scoped discounts source and exact declared references
   ↓
Compare explicitly sourced discounts independent of variance
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped discounts records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating discounts

# Resource safety

Verify live grant before discounts refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched discounts keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and discounts result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 2.50 residual not assumed discount
