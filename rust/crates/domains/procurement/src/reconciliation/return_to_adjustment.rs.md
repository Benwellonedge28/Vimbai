<!-- Retain procurement return and independent adjustment proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain procurement return and independent adjustment proof.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Held quantity doesn't automatically generate credit.

# Integration

~~~text
Qualified scoped return to adjustment source and exact declared references
   ↓
Retain procurement return and independent adjustment proof
   ↓
procurement reconciliation review and audit
~~~

# Scalability

Index scoped return to adjustment records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating return to adjustment

# Resource safety

Verify live grant before return to adjustment refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched return to adjustment keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and return to adjustment result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Held quantity doesn't automatically generate credit
