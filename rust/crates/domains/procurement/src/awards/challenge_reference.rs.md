<!-- Scoped challenge observation and supporting ref; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped challenge observation and supporting ref.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Require exact current version and scope; approval or score evidence cannot authorize changed intent. Unauthorized reviewer sees no values.

# Integration

~~~text
Qualified scoped challenge reference source and exact declared references
   ↓
Scoped challenge observation and supporting ref
   ↓
procurement awards review and audit
~~~

# Scalability

Index scoped challenge reference records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating challenge reference

# Resource safety

Verify live grant before challenge reference refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched challenge reference keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and challenge reference result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Unauthorized reviewer sees no values
