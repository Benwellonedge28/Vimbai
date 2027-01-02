# Ownership

This file owns the key rotation conflicts verification fixture for Books `tests/concurrency`. The planned target `tests/concurrency/key_rotation_conflicts.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1839.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1839](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1839).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. Run key rotation conflicts with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. A benchmark cannot qualify semantic acceptance.

**File-specific invariant:** Proposed fixture evidence distinguishes predecessor edition, conflicting successor observations and owner-selected result; source presence does not prove concurrency qualification.

# Integration

```text
pinned legacy records and module verification fixtures
   ↓
key rotation conflicts
   ↓
cutover and compatibility review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible key rotation conflicts work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two inert successor descriptors refer to same R1 and no confirmed winner. Expected conflict unresolved, retain R1, no effective replacement, NotRun.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b05`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `key_rotation_conflicts.rs`. Tested by `two_unconfirmed_successors_replace_nothing`.
