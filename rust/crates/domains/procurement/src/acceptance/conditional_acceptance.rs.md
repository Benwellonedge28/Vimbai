<!-- Hold and distinct required-condition lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Hold and distinct required-condition lineage.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Held unit never supports billed amount automatically.

# Integration

~~~text
Qualified scoped conditional acceptance source and exact declared references
   ↓
Hold and distinct required-condition lineage
   ↓
procurement acceptance review and audit
~~~

# Scalability

Index scoped conditional acceptance records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating conditional acceptance

# Resource safety

Verify live grant before conditional acceptance refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched conditional acceptance keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and conditional acceptance result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Held unit never supports billed amount automatically
