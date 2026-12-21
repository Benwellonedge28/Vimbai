<!-- Exact milestone and qualified bill amount comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact milestone and qualified bill amount comparison.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Bill25 and qualified22.50 remainder2.50.

# Integration

~~~text
Qualified scoped milestone match source and exact declared references
   ↓
Exact milestone and qualified bill amount comparison
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped milestone match records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating milestone match

# Resource safety

Verify live grant before milestone match refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched milestone match keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and milestone match result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Bill25 and qualified22.50 remainder2.50
