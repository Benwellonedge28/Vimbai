<!-- Recorded exact rejected disposition distinct from refund; planned design only, no implementation claimed. -->

# Ownership

This file owns Recorded exact rejected disposition distinct from refund.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. One held or rejected remains separate without stock effects.

# Integration

~~~text
Qualified scoped rejection source and exact declared references
   ↓
Recorded exact rejected disposition distinct from refund
   ↓
procurement acceptance review and audit
~~~

# Scalability

Index scoped rejection records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating rejection

# Resource safety

Verify live grant before rejection refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched rejection keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and rejection result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** One held or rejected remains separate without stock effects
