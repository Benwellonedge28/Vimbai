<!-- Scoped inspection proof lineage independent of dispatch; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped inspection proof lineage independent of dispatch.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Ten warehouse proof, nine accepted proof, one held.

# Integration

~~~text
Qualified scoped acceptance evidence source and exact declared references
   ↓
Scoped inspection proof lineage independent of dispatch
   ↓
procurement acceptance review and audit
~~~

# Scalability

Index scoped acceptance evidence records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating acceptance evidence

# Resource safety

Verify live grant before acceptance evidence refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched acceptance evidence keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and acceptance evidence result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Ten warehouse proof, nine accepted proof, one held
