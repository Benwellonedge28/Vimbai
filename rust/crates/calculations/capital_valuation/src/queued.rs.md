# Historical formula inventory

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

This was a list of sums still to be written, without any code. All of them are written: return and cost of capital in [capital_returns.rs](capital_returns.rs.md) and [valuation.rs](valuation.rs.md), and EVA, CROIC, Du Pont and asset turnover in `vimbai_ratios_statements::investor_metrics`. The file was taken out on 2026-12-26.

Pinned source: [rust/crates/calculations/capital_valuation/src/queued.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/queued.rs). Git blob `10c4a5d53cee18077cb06dfc71431087c64b7491`.

**Observed at the pin.** Commentary records historical formula families and ownership, without callable calculation.

**Implementation and preservation contract.** Treat queued labels as historical, independently pin exports and routes, no new formula owner.

**Acceptance and floor.** Confirm no callable entrypoint originates here; cross-check active owner when packaging a feature.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/capital_valuation/src/queued.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/queued.rs). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/capital_valuation/src/queued.rs:2` (`//! Formula inventory for the remaining capital/valuation services queued`): The pinned file is a documented formula inventory for remaining queued services, rather than an executable calculation entry point.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep queued inventory entries, implementation identifiers and runtime evidence as separate record classes; a formula name alone cannot qualify callable implementation.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/capital_valuation/src/queued.rs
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

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): In synthetic inventory with Q1 documented only and Q2 linked to an independent calculator result, identify Q1 as planned and Q2 separately evidenced, no runtime execution inferred for Q1.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0701 · rust/crates/calculations/capital_valuation/src/queued.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/queued.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/queued.rs.md)

Source Git blob: 10c4a5d53cee18077cb06dfc71431087c64b7491. Companion SHA-256: a57b2242a5e01ecd52e394251a57a4459419c0fe8a663c3466632c4e5ba95b21.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/Cargo.toml): vimbai_capital_valuation. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/queued.rs#L1)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Check item/unit and authorized layer/currency provenance against exact owner snapshots. Verify whether effect is computation only or qualified movement; no inferred financial posting.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
