# Ownership

This file owns the book creation contract for Books `benches`. The planned target `benches/book_creation.rs` appears in the [pinned master](../BOOKS-DESIGN.md) at pinned source line 1880.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. Run book creation with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. A benchmark cannot qualify semantic acceptance.

Book creation timing measures fully declared profile records, not legacy relabelling or readiness.

# Integration

```text
pinned legacy records and module verification fixtures
   ↓
book creation
   ↓
cutover and compatibility review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible book creation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Benchmark each of the six fixture profiles and compare distinct IDs and owner edges to a reference table; unresolved legacy types are separately reported, never counted as new Books.

Original acceptance context: Apply [B05](../BOOKS-ACCEPTANCE-167.md#b05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `book_creation.rs`. It checks its answer is right before it times anything, and prints the time; run it with `cargo bench -p vimbai_books`.
