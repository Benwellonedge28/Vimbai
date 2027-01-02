# Ownership

This file owns the signature verification contract for Books `verification`. The planned target `src/verification/signature_verification.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1538.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1538](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1538).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. For signature verification, consume the approved library/owner interface. Keep package identity and verified-byte status separate from authority, preserve original metadata and reject unsupported editions without weakening protection.

**File-specific invariant:** A signature-result descriptor qualifies only the exact package and edition indicated by independent verifier evidence; mismatched or missing evidence cannot be equated to success.

# Integration

```text
pinned legacy records and module verification fixtures
   ↓
signature verification
   ↓
cutover and compatibility review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible signature verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy verification record refers to P@1 while the requested record is P@2. Return mismatch, no verified claim.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b05`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `signature_verification.rs`. Tested by `a_verification_for_another_edition_fails`.
