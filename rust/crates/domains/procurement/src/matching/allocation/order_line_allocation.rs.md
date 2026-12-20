<!-- Tie bill allocation to exact authorized order and acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns Tie bill allocation to exact authorized order and acceptance.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Held1 not used in eligible22.50.

# Integration

~~~text
Qualified scoped order line allocation source and exact declared references
   ↓
Tie bill allocation to exact authorized order and acceptance
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped order line allocation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating order line allocation

# Resource safety

Verify live grant before order line allocation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched order line allocation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and order line allocation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Held1 not used in eligible22.50
