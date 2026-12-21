<!-- Unique receipt-edge and eligible nonoverlap constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns Unique receipt-edge and eligible nonoverlap constraints.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Replay same nine does not double-allocate.

# Integration

~~~text
Qualified scoped receipt allocation source and exact declared references
   ↓
Unique receipt-edge and eligible nonoverlap constraints
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped receipt allocation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating receipt allocation

# Resource safety

Verify live grant before receipt allocation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched receipt allocation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and receipt allocation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Replay same nine does not double-allocate
