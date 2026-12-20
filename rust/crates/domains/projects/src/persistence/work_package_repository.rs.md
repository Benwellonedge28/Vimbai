<!-- Work Package Repository; planned design only, no implementation claimed. -->

# Ownership

This file owns work package repository scoped result projection. The pinned owner design declares `src/persistence/work_package_repository.rs` at line 2733.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Scope by project, stable package ID and owner revision; unread package data retains separate missing state.

# Integration

~~~text
scoped independently observed owner input
   ↓
Work Package Repository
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

**Proposed; NotRun.** Two projects share package label but not ID. Retrieve project P at cut R and verify the result cannot contain sibling package V or turn the missing primary row into an empty complete package.
