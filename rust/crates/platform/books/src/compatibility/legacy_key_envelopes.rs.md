# Ownership

This file owns the legacy key envelopes contract for Books `compatibility`. The planned target `src/compatibility/legacy_key_envelopes.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1738.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1738](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1738).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. For legacy key envelopes, consume the approved library/owner interface. Keep package identity and verified-byte status separate from authority, preserve original metadata and reject unsupported editions without weakening protection.

**File-specific invariant:** Legacy envelope type/version is preserved as historical source metadata; unsupported or ambiguous profiles must remain unresolved and not be treated as current access.

# Integration

```text
pinned legacy records and module verification fixtures
   ↓
legacy key envelopes
   ↓
cutover and compatibility review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible legacy key envelopes work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** A fictional old envelope descriptor has an unknown version and a current profile label; retain original descriptor and report unsupported compatibility without conversion or access.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b05`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `legacy_key_envelopes.rs`. Tested by `an_old_envelope_is_read_as_history_and_grants_nothing_by_itself`.
