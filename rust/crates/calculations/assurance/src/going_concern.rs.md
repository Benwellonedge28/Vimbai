# Going concern compatibility heuristic

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Whether a company can go on. Exact decimals; scores are answered as text with two decimal places. An amount sent as text counts, and an unreadable one is refused; that is tested in `due_diligence.rs`, which reads its figures the same way.

| Rule | Where it is tested |
| --- | --- |
| Three warnings mean a high risk | `three_indicators_mean_material_uncertainty` |
| The date is the caller's, or today at the address `/calc/going-concern-assess`. Until 2026-12-26 it was always 2024-06-30 | `the_assessment_date_is_the_callers`, `a_going_concern_check_is_dated_today_unless_the_caller_says_otherwise` |
| Without cash figures the cash flow is not called positive | `without_a_debt_or_cash_figures_nothing_is_said_about_the_cash` |
| Late dividends and longer loans are shown but do not count | `arrears_and_extensions_are_disclosed_but_do_not_count` |
| Cash flow over debt is null without cash figures or without a debt. Until 2026-12-27 it was 0.5 without a debt, and otherwise one was added to the debt first | the same test |

Pinned source: [rust/crates/calculations/assurance/src/going_concern.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/going_concern.rs). Git blob `58309205844d8b0d6072b88a18ca5e81534b8cb4`.

**Observed at the pin.** assess derives clamped liquidity/solvency metrics, counts four risk indicators; reports arrears/extensions without counting them; fixed date 2024-06-30.

**Implementation and preservation contract.** Keep legacy verdict and date without claiming freshness, actual viability or audit opinion.

**Acceptance and floor.** Arrears/extensions alter disclosures not verdict; check fixed date and boundaries around liquidity30 and50.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/assurance/src/going_concern.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/going_concern.rs). Start at the pinned review anchor **fn round2**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/assurance/src/going_concern.rs:10` (`fn round2(`): The going-concern calculation module defines its own two-decimal compatibility rounding helper.

Revision 54 source observation at 2187ba166dcc (blob 58309205844d8b0d6072b88a18ca5e81534b8cb4): Absent amounts can map to zero before calculation; output exposes liquidity and solvency scores.

Proposed protected behavior: Pin scenario assumptions, currencies, reporting horizon and source provenance; retain missing cash flows separately from observed zero.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Treat rounded output as a calculation representation attached to a specified input edition, separately from independently reviewed report qualifications.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/assurance/src/going_concern.rs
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

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Mock two calculation replies with same rounded display field but differing input editions; preserve independent input records and do not confer audit qualification.

Proposed acceptance IDs ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0676 · rust/crates/calculations/assurance/src/going_concern.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/going_concern.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/going_concern.rs.md)

Source Git blob: 58309205844d8b0d6072b88a18ca5e81534b8cb4. Companion SHA-256: c639ce370b97b3499bcc48c8fab1c0b0d67256bbcb4fcb701e3aa11edd37fb2a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/Cargo.toml): vimbai_assurance. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round2, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/going_concern.rs#L10)
- [fn round4, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/going_concern.rs#L14)
- [fn financial, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/going_concern.rs#L18)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
