<!-- Compare qualified isolated charge basis per scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare qualified isolated charge basis per scope.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. No duplicate charge inferred from unsupported held item.

# Integration

~~~text
Qualified scoped charges source and exact declared references
   ↓
Compare qualified isolated charge basis per scope
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped charges records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating charges

# Resource safety

Verify live grant before charges refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched charges keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and charges result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** No duplicate charge inferred from unsupported held item
