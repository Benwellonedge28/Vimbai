<!-- Competent revocation reference and original lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Competent revocation reference and original lineage.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Resolve exact original owner evidence or retain uncertainty; no new effect on replay. Recovered original award retains separate later revocation.

# Integration

~~~text
Qualified scoped award revocation source and exact declared references
   ↓
Competent revocation reference and original lineage
   ↓
procurement awards review and audit
~~~

# Scalability

Index scoped award revocation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating award revocation

# Resource safety

Verify live grant before award revocation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched award revocation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and award revocation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Recovered original award retains separate later revocation
