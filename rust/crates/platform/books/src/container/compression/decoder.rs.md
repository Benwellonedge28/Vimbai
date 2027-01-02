# Ownership

This file owns the decoder contract for Books `container/compression`. The planned target `src/container/compression/decoder.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at source line 871.

Exact planned placement: [pinned master](../../../BOOKS-DESIGN.md) at source line 871; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For decoder, bind the container / compression record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: Compression decode observation metadata identifies source package edition and observed result category separately from authorised content access and full verification.

# Integration

```text
authorized versioned Book package and approved library interfaces
   ↓
decoder
   ↓
verified package reader and selected importer
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible decoder work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock compressed package P recognized, decode observation absent. Display recognition and unresolved decode, no record payload or inferred completeness.

Apply [B03](../../../BOOKS-ACCEPTANCE-167.md#b03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `decoder.rs`. Tested by `encode_and_decode_round_trip`.
