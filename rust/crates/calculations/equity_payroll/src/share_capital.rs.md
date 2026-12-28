# Capital reserves and dividends

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-26 to the equity domain, which had the same rules and keeps the records: bonus and rights issues to
[share_events.rs](../../../domains/equity/src/share_events.rs.md) and the interim dividend to
[retained_profits.rs](../../../domains/equity/src/retained_profits.rs.md).

Pinned source: [rust/crates/calculations/equity_payroll/src/share_capital.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/share_capital.rs). Git blob `60fbd26912e985841d64960f3723ef4643617c0d`.

**Observed at the pin.** issue_bonus_shares uses nominal values and unknown reserve fallback; rights_acceptance separates issuance and nominal; interim dividend emits proposed journal.

**Implementation and preservation contract.** Keep existing proposal shapes and negative premium behavior without authorizing share issuance, funds or posting.

**Acceptance and floor.** Unknown reserve uses legacy fallback; discounted rights premium negative; dividend proposed legs kept distinct.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/equity_payroll/src/share_capital.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_capital.rs). Start at the pinned review anchor **struct JournalLine**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/share_capital.rs:11` (`pub struct JournalLine {`): The share-capital calculation module defines a journal line-shaped output structure.

Revision 53 source observation at 2187ba166dcc (blob 60fbd26912e985841d64960f3723ef4643617c0d): Separate share capital calculation module.

Proposed protected behavior: Distinguish nominal, premium, authorised ceiling and actual received funds; no downstream effect from calculated totals.

Revision 34 source observation at 2187ba166dcc (blob 60fbd26912e985841d64960f3723ef4643617c0d): The pinned functions illustrate bonus issues, rights and interim dividend entries.

Proposed protected behavior: Require explicit per-class terms and exact whole or approved fractional quantity policy. Round declared amounts once under an approved basis with deterministic residual handling. Enforce balanced qualified amounts at the posting owner, not from displayed journal text.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Separate proposed journal-line identifiers and source calculation references from independently committed ledger receipt, preserving proposed entries despite absent commitment.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/equity_payroll/src/share_capital.rs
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

Protected representation: Persist exact signed amounts and issued edition references; preserve compatibility outputs separately from verified financial effects.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Mock two proposed lines attached to one synthetic request and no committed receipt; retain lines and proposal metadata while actual posting remains unverified.

Proposed acceptance IDs GCX01, GCX02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs EQ03, EQ04, EQ06, EQ10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0743 · rust/crates/calculations/equity_payroll/src/share_capital.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_capital.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_capital.rs.md)

Source Git blob: 60fbd26912e985841d64960f3723ef4643617c0d. Companion SHA-256: dd83d4647261206d1b57ed03a9fe54c8c60ae193af5902b0e355949c5efc54f6.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/Cargo.toml): vimbai_equity_payroll. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct JournalLine, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_capital.rs#L11)
- [struct JournalEntry, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_capital.rs#L19)
- [struct BonusIssue, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/share_capital.rs#L29)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
