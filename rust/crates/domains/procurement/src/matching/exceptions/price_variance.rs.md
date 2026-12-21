<!-- Expose source-qualified variance as unresolved record; planned design only, no implementation claimed. -->

# Ownership

This file owns Expose source-qualified variance as unresolved record.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 2.50 variance not posted or written off.

# Integration

~~~text
Qualified scoped price variance source and exact declared references
   ↓
Expose source-qualified variance as unresolved record
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped price variance records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating price variance

# Resource safety

Verify live grant before price variance refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched price variance keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and price variance result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 2.50 variance not posted or written off
