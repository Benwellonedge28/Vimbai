# Ownership

This file owns the test vectors verification fixture for Books `tests/cryptography`. The planned target `tests/cryptography/test_vectors.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1822.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1822](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1822).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. Run test vectors with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. A benchmark cannot qualify semantic acceptance.

**File-specific invariant:** Test-vector catalogue references an approved fixture corpus edition and independent execution record without including live keys or protected data.

# Integration

```text
pinned legacy records and module verification fixtures
   ↓
test vectors
   ↓
cutover and compatibility review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible test vectors work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B05](../../BOOKS-ACCEPTANCE-167.md#b05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two fictional vector-corpus descriptors share a title but only one has a linked outcome. The other remains NotRun, not a passing test.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b05`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `test_vectors.rs`. Tested by `the_digest_matches_the_published_vectors`.
