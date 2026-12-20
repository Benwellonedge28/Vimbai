<!-- Record exact scoped supporting amount and unresolved remainder; planned design only, no implementation claimed. -->

# Ownership

This file owns Record exact scoped supporting amount and unresolved remainder.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. 22.50 eligible and2.50 disputed.

# Integration

~~~text
Qualified scoped matching evidence source and exact declared references
   ↓
Record exact scoped supporting amount and unresolved remainder
   ↓
procurement evidence review and audit
~~~

# Scalability

Index scoped matching evidence records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating matching evidence

# Resource safety

Verify live grant before matching evidence refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched matching evidence keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and matching evidence result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** 22.50 eligible and2.50 disputed
