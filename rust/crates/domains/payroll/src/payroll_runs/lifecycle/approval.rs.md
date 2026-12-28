> **Do not create this Rust file.** `approve` in `revision.rs` does this. Reason and full list: [the folder page](../mod.rs.md). The rest of this page is kept as
> design history.

<!-- Run review version approval; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify scoped manual approval reference on actual run revision.

# Does not own

This file does not own making payment or posting.

# Invariants

Original USD240 approval cannot qualify later USD20 correction revision by implication.

# Integration

~~~text
Reviewed run revision and owner approval
   ↓
Run review version approval
   ↓
Payroll finalisation gate
~~~

# Scalability

Resolve approval per original run identity.

# Determinism

Pin semantic digest and actor scope.

# Resource safety

Do not borrow original approval for new amount.

# Errors

ApprovalMismatch, ApprovalRevoked.

# Serialization

Preserve original and correction approval proofs independently.

# Testing

**Proposed; NotRun.** Original approval leaves adjustment still unapproved.
