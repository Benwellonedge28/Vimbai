# Ownership

This file owns the encrypted index contract for Books `collections`. The planned target `src/collections/encrypted_index.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1094.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1094](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1094).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

A collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. For encrypted index, consume the approved library/owner interface. Keep package identity and verified-byte status separate from authority, preserve original metadata and reject unsupported editions without weakening protection.

**File-specific invariant:** Index references bind the specific collection and source edition; an index is not proof of complete or authorized contents, and nonqualified entries cannot be disclosed.

# Integration

```text
verified Tenancy and Book role references
   ↓
encrypted index
   ↓
scoped Book lifecycle and readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible encrypted index work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture collection C@1 has three opaque record references and index evidence for two. Return incomplete index status and no missing-record content.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b02`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `encrypted_index.rs`. Tested by `a_stale_index_or_unqualified_entry_shows_nothing`.
