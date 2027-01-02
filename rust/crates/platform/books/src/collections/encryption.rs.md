# Ownership

This file owns the encryption contract for Books `collections`. The planned target `src/collections/encryption.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1095.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1095](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1095).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

A collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. For encryption, consume the approved library/owner interface. Keep package identity and verified-byte status separate from authority, preserve original metadata and reject unsupported editions without weakening protection.

**File-specific invariant:** Collection protection status comes from its owner-provided qualified evidence for the exact collection edition; membership labels and container metadata cannot substitute.

# Integration

```text
verified Tenancy and Book role references
   ↓
encryption
   ↓
scoped Book lifecycle and readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible encryption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two synthetic collections share a display name but different editions; only one has qualified protection evidence. Preserve nonqualified status for the other with no content disclosure.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b02`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `encryption.rs`. Tested by `only_the_owners_answer_for_this_edition_counts`.
