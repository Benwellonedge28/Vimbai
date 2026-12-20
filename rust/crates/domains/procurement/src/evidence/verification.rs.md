<!-- Check issuer, scope and source evidence digest; planned design only, no implementation claimed. -->

# Ownership

This file owns Check issuer, scope and source evidence digest.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Resolve exact original owner evidence or retain uncertainty; no new effect on replay. Same aggregate and swapped vendor fails.

# Integration

~~~text
Qualified scoped verification source and exact declared references
   ↓
Check issuer, scope and source evidence digest
   ↓
procurement evidence review and audit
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

**Proposed; NotRun.** Same aggregate and swapped vendor fails
