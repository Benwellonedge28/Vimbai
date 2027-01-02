# Ownership

This file owns the key revocation contract for Books `security`. The planned target `src/security/key_revocation.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1499.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1499](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1499).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For key revocation, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

**File-specific invariant:** Historical package and delivery records remain distinct from independently provided current revocation disposition; prior receipt cannot override a revoked or unknown status.

# Integration

```text
authorized versioned Book package and approved library interfaces
   ↓
key revocation
   ↓
verified package reader and selected importer
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible key revocation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B03](../../BOOKS-ACCEPTANCE-167.md#b03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A fictional package has prior qualified result and current revocation outcome. Preserve history, report access unqualified and no activation.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b03`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `key_revocation.rs`. Tested by `an_earlier_receipt_does_not_override_revocation`.
