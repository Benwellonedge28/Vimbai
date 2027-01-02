# Ownership

This file owns the chunk decryption contract for Books `container/encryption`. The planned target `src/container/encryption/chunk_decryption.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at source line 818.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:818](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L818).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For chunk decryption, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting.

**File-specific invariant:** The reader reports each chunk's independently supplied provider outcome and completeness; unavailable or nonqualified chunk evidence blocks whole-package recovery qualification.

# Integration

```text
authorized versioned Book package and approved library interfaces
   ↓
chunk decryption
   ↓
verified package reader and selected importer
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible chunk decryption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B03](../../../BOOKS-ACCEPTANCE-167.md#b03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A toy three-chunk manifest has two qualified outcomes and one unknown outcome; return incomplete recovery and no partial readable result.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b03`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `chunk_decryption.rs`. Tested by `one_unopened_chunk_recovers_nothing`.
