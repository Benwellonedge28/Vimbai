# Partner lifecycle journal proposals

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to [partnerships/src/changes.rs](../../../domains/partnerships/src/changes.rs.md), which had the same rules and keeps the record. Its goodwill entries were corrected at the same time.

Pinned source: [rust/crates/calculations/equity_payroll/src/partnership_changes.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/partnership_changes.rs). Git blob `dae37433c03a7e140183c9cc5d274e085aad3685`.

**Observed at the pin.** record_retirement includes goodwill in payable; record_death only capital/current account; record_admission omits zero lines.

**Implementation and preservation contract.** Keep distinct amount composition and labels. Proposal never proves posting or entity authority.

**Acceptance and floor.** Retirement with/without goodwill, death scope limited to stated balances, omit zero lines on admission.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/equity_payroll/src/partnership_changes.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_changes.rs). Start at the pinned review anchor **struct JournalEntry**, line 6; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/partnership_changes.rs:6` (`pub struct JournalEntry {`): The module defines a journal entry-shaped data structure for calculation results.

Revision 53 source observation at 2187ba166dcc (blob dae37433c03a7e140183c9cc5d274e085aad3685): Dedicated math for partner changes separate from obligation storage.

Proposed protected behavior: Keep valuation, contribution and settlement atomic evidence distinct; reject duplicate allocations.

Revision 35 source observation at 2187ba166dcc (blob dae37433c03a7e140183c9cc5d274e085aad3685): The pinned functions calculate candidate change results from supplied inputs.

Proposed protected behavior: Separate effective-date positions, approved valuations, desired terms and independently observed settlement. Approved outcome requires current agreement and accepted legal representative where applicable. No assumed payment or rights transfer on death record alone.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Calculated entries retain their proposal identity and source partner-change request separately from actual owner-issued journal receipts.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/equity_payroll/src/partnership_changes.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Protected representation: Record stable business identities and exact signed amounts by currency and basis. Keep compatibility calculations as projections.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Return two synthetic proposed entries equal amounts but different request IDs; retain both proposal references and no committed ledger evidence.

Proposed acceptance IDs GCX07, GCX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PT02, PT03, PT07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0738 · rust/crates/calculations/equity_payroll/src/partnership_changes.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_changes.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_changes.rs.md)

Source Git blob: dae37433c03a7e140183c9cc5d274e085aad3685. Companion SHA-256: b0d71d9fa307022fc8d33b93a52d9e94e5e4f4c48a49ef422c17229bce92b3c1.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/Cargo.toml): vimbai_equity_payroll. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct JournalEntry, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_changes.rs#L6)
- [struct RetirementResult, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_changes.rs#L14)
- [fn record_retirement, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/partnership_changes.rs#L25)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
