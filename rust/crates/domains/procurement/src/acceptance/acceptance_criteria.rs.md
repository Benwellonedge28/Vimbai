<!-- Independent qualified inspection requirements and version; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent qualified inspection requirements and version.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Named criterion absent means hold, not auto-acceptance.

# Integration

~~~text
Qualified scoped acceptance criteria source and exact declared references
   ↓
Independent qualified inspection requirements and version
   ↓
procurement acceptance review and audit
~~~

# Scalability

Index scoped acceptance criteria records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating acceptance criteria

# Resource safety

Verify live grant before acceptance criteria refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched acceptance criteria keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and acceptance criteria result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Named criterion absent means hold, not auto-acceptance
