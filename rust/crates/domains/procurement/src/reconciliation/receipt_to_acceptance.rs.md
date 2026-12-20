<!-- Separate warehouse and independent buyer decisions; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate warehouse and independent buyer decisions.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 10 received9 accepted1 held.

# Integration

~~~text
Qualified scoped receipt to acceptance source and exact declared references
   ↓
Separate warehouse and independent buyer decisions
   ↓
procurement reconciliation review and audit
~~~

# Scalability

Index scoped receipt to acceptance records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating receipt to acceptance

# Resource safety

Verify live grant before receipt to acceptance refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched receipt to acceptance keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and receipt to acceptance result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 10 received9 accepted1 held
