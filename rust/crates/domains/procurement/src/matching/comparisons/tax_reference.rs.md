<!-- Retain tax-basis reference independently without making determination; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain tax-basis reference independently without making determination.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Unqualified2.50 remains discrepancy.

# Integration

~~~text
Qualified scoped tax reference source and exact declared references
   ↓
Retain tax-basis reference independently without making determination
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped tax reference records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating tax reference

# Resource safety

Verify live grant before tax reference refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched tax reference keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and tax reference result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Unqualified2.50 remains discrepancy
