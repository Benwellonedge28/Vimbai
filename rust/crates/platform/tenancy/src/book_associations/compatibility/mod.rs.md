# Ownership

This file owns the book associations / compatibility module surface contract for Tenancy `book_associations/compatibility`. The planned target `src/book_associations/compatibility/mod.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 769.

Exact planned location: [pinned master](../../../TENANCY-DESIGN.md) line 769; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Record invitation created, opened, accepted and active membership separately. For protected access to organisation-owned Books require active organisation authority; do not upgrade the ordinary legacy Book fallback into protected access. Expose only these mapped local interfaces: `legacy_association.rs`, `legacy_membership.rs`, `retired_detachment.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: Historical compatibility views distinguish legacy membership observations, prior association descriptors and retired detachment records; no current access inferred. Exact direct child contracts: `legacy_association.rs`, `legacy_membership.rs`, `retired_detachment.rs`.

# Integration

```text
current organisation membership and approved Book scope change
   ↓
book associations / compatibility module surface
   ↓
access decision consumers and Book registry
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible book associations / compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MembershipInactive`, `ReviewRequired`, `OwnershipConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_id`, `subject_id`, `invitation_state`, `membership_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A legacy association A1 exists with a retirement observation and no current association evidence; preserve history without treating it as current.

Apply [T02](../../../TENANCY-ACCEPTANCE-167.md#t02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
