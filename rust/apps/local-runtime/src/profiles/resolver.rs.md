<!-- Resolver; planned design only, no implementation claimed. -->

# Ownership

This file owns resolver scoped result projection. The pinned owner design declares `src/profiles/resolver.rs` at line 749.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Interpret compatible profile precedence without using precedence as readiness.

# Integration

~~~text
scoped independently observed owner input
   ↓
Resolver
   ↓
compatible typed read projection
~~~

# Scalability

No semantic ceiling; use bounded reads, explicit continuation and pressure handling without fabricated completion.

# Determinism

Pin owner cut and evidence edition with stable scope and identity.

# Resource safety

Use safe Rust with bounded resources and keep observation free of owner writes.

# Errors

Return MissingEvidence, Unavailable or PartialCoverage distinctly when applicable.

# Serialization

Record scoped result state and evidence version; distinguish absent and explicit zero.

# Testing

**Proposed; NotRun.** Two conflicting equal-priority descriptors produce unresolved profile and no fallback or ready store.
