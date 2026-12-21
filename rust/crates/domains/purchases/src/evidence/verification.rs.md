<!-- Require separate scoped verification of invoice and posting; planned design only, no implementation claimed. -->

# Ownership

This file owns Require separate scoped verification of invoice and posting.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

This owner record does not establish another owner's independently qualified outcome. Accepted invoice no journal receipt still unconfirmed posting.

# Integration

~~~text
Qualified scoped verification source and exact declared references
   ↓
Require separate scoped verification of invoice and posting
   ↓
purchases evidence review and audit
~~~

# Scalability

Index scoped verification records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating verification

# Resource safety

Verify live grant before verification refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched verification keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and verification result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Accepted invoice no journal receipt still unconfirmed posting
