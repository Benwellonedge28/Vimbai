<!-- Exact line quantity and qualified inspection linkage; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact line quantity and qualified inspection linkage.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Held1 not counted among nine accepted.

# Integration

~~~text
Qualified scoped acceptance line source and exact declared references
   ↓
Exact line quantity and qualified inspection linkage
   ↓
procurement acceptance review and audit
~~~

# Scalability

Index scoped acceptance line records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating acceptance line

# Resource safety

Verify live grant before acceptance line refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched acceptance line keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and acceptance line result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Held1 not counted among nine accepted
