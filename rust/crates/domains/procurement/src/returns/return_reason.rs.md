<!-- Record qualified disposition reason and edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Record qualified disposition reason and edition.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Hold reason not assertion of payment effect.

# Integration

~~~text
Qualified scoped return reason source and exact declared references
   ↓
Record qualified disposition reason and edition
   ↓
procurement returns review and audit
~~~

# Scalability

Index scoped return reason records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating return reason

# Resource safety

Verify live grant before return reason refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched return reason keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and return reason result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Hold reason not assertion of payment effect
