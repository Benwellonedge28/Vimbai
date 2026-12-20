<!-- Check invoice candidate support at exact accepted quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns Check invoice candidate support at exact accepted quantity.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 25 bill22.50 support.

# Integration

~~~text
Qualified scoped receipt to invoice source and exact declared references
   ↓
Check invoice candidate support at exact accepted quantity
   ↓
procurement reconciliation review and audit
~~~

# Scalability

Index scoped receipt to invoice records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating receipt to invoice

# Resource safety

Verify live grant before receipt to invoice refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched receipt to invoice keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and receipt to invoice result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 25 bill22.50 support
