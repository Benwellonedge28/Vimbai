# Capital valuation exports

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The doors of what a company, a project or a deal is worth. Every file has its own functions, and nothing is repeated here. Rules for all of them:

- Amounts and rates are exact decimals, and leave as text.
- A figure nobody sent is not made up. What needs it is null, and its name is in `missing_figures`.
- Nothing is divided by zero: the ratio is null then.
- These are sums and no advice. Nothing is recorded and nothing is paid.

Net present value and payback are answered by `vimbai_service_finance`, which finds a rate with [irr.rs](irr.rs.md). A disposal is in `vimbai_group_accounting::divestiture`.

Pinned source: [rust/crates/calculations/capital_valuation/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/lib.rs). Git blob `4dbc7212a3a45fe3286b32faa1c72cab560921b9`.

**Observed at the pin.** Exports budgeting, value, returns, corporate events, liquidity timing and allocation math with financing JSON facade.

**Implementation and preservation contract.** Preserve exports and wrapper contracts; no route, authority or runtime qualification by export.

**Acceptance and floor.** Compile known imports and compare financing direct versus wrapper result.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


---

| Rule | Where it is tested |
| --- | --- |
| Interest between two days | see `interest_dates.rs` |

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/capital_valuation/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/lib.rs). Start at the pinned review anchor **mod acquisition_financing**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/capital_valuation/src/lib.rs:19` (`pub mod appraisal;`): The valuation facade declares appraisal independently from capital budgets and allocation modules.

Revision 58 source observation at 2187ba166dcc (blob 4dbc7212a3a45fe3286b32faa1c72cab560921b9): Provides JSON facades for separately named valuation methods.

Proposed qualified behavior: Accept intent/version isolated from Accounting and external receipts; label projections and maintain backwards-compatible parsed values.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain module-specific request/output type provenance across exports, and distinguish calculation from an adopted record.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/capital_valuation/src/lib.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Present mock appraisal and capital-budget results under their exact module IDs with one source unavailable; facade exposes distinct availability without inferring decision.

Proposed acceptance IDs ASR05, ASR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0698 · rust/crates/calculations/capital_valuation/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/lib.rs.md)

Source Git blob: 4dbc7212a3a45fe3286b32faa1c72cab560921b9. Companion SHA-256: 02fa951c7f51a5bc26426cdbfab81e73209fa023b09eff56a3bb9e0df8a543dc.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/Cargo.toml): vimbai_capital_valuation. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod acquisition_financing, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/lib.rs#L17)
- [mod allocation, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/lib.rs#L18)
- [mod appraisal, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/lib.rs#L19)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Check item/unit and authorized layer/currency provenance against exact owner snapshots. Verify whether effect is computation only or qualified movement; no inferred financial posting.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
