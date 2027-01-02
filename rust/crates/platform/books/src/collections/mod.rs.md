# Ownership

This file owns the collections module surface contract for Books `collections`. The planned target `src/collections/mod.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1087.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1087](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1087).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

A collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. Expose only these mapped local interfaces: `addition.rs`, `collection.rs`, `compatibility.rs`, `descriptor.rs`, `encrypted_index.rs`, `encryption.rs`, `extraction.rs`, `identity.rs`, `key_envelopes.rs`, `manifest.rs`, `membership.rs`, `references.rs`, `removal.rs`, `selective_access.rs`, `streaming.rs`, `verification.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Collection facade preserves collection identity, record coverage, index edition and independent protection evidence; it cannot grant membership or publish records. Direct owner-local child contracts: `addition.rs.md`, `collection.rs.md`, `compatibility.rs.md`, `descriptor.rs.md`, `encrypted_index.rs.md`, `encryption.rs.md`, `extraction.rs.md`, `identity.rs.md`, `key_envelopes.rs.md`, `manifest.rs.md`, `membership.rs.md`, `references.rs.md`, `removal.rs.md`, `selective_access.rs.md`, `streaming.rs.md`, `verification.rs.md`.

# Integration

```text
verified Tenancy and Book role references
   ↓
collections module surface
   ↓
scoped Book lifecycle and readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible collections module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipConflict`, `GrantUnverified`, `RelationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_ref`, `member_ref`, `relation_revision`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B02](../../BOOKS-ACCEPTANCE-167.md#b02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic collection C contains an incomplete index and a nonqualified envelope. Facade exposes coverage status only, and does not report qualified readability.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b02`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `mod.rs`.
