# Ownership

This file owns the decryption contract for Books `benches`. The planned target `benches/decryption.rs` appears in the [pinned master](../BOOKS-DESIGN.md) at source line 1884.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1884](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1884).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. Run decryption with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. A benchmark cannot qualify semantic acceptance.

**File-specific invariant:** Benchmark evidence identifies the synthetic input-size class, provider contract edition and measurement result; it must not imply confidentiality, valid access or successful recovery.

# Integration

```text
pinned legacy records and module verification fixtures
   ↓
decryption
   ↓
cutover and compatibility review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible decryption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B05](../BOOKS-ACCEPTANCE-167.md#b05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Isolated tiny fixture reports two input-size classes but only one measured outcome; preserve the unmeasured class as NotRun and separate performance from recovery qualification.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b05`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `decryption.rs`. It checks its answer is right before it times anything, and prints the time; run it with `cargo bench -p vimbai_books`.
