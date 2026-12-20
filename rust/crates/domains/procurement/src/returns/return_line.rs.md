<!-- Retain scoped return units and original receipt line; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain scoped return units and original receipt line.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. One held remains distinct from nine accepted.

# Integration

~~~text
Qualified scoped return line source and exact declared references
   ↓
Retain scoped return units and original receipt line
   ↓
procurement returns review and audit
~~~

# Scalability

Index scoped return line records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating return line

# Resource safety

Verify live grant before return line refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched return line keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and return line result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** One held remains distinct from nine accepted
