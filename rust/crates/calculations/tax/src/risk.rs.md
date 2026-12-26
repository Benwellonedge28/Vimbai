# Exposure-weighted risk bands

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a tax dispute could cost, weighed by how likely it is. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| The total has its own limits for low, medium, high and critical | `overall_bands` |
| So has each risk | `per_risk_levels_and_totals` |

Pinned source: [rust/crates/calculations/tax/src/risk.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/risk.rs). Git blob `a5df45fba305c2200909c03bd0e00adf57824e76`.

**Observed at the pin.** Risk multiplies input exposure by probability and uses strict overall 25k/100k/500k and per-risk10k/50k/250k bands.

**Implementation and preservation contract.** Retain threshold equality and empty semantics, no compliance outcome based on score.

**Acceptance and floor.** Overall exactly25000 stays lower; just above changes; empty set low.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/risk.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/risk.rs). Start at the pinned review anchor **enum RiskLevel**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob a5df45fba305c2200909c03bd0e00adf57824e76): Provides a typed tax-risk assessment output.

Proposed qualified behavior: Pin input scope and assumptions; risk scoring isn't regulator acceptance, taxpayer permission or filed status.

Revision 48 source observation at 2187ba166dcc (blob a5df45fba305c2200909c03bd0e00adf57824e76): Risk exposes weighted bands over supplied evidence.

Proposed protected behavior: Insufficient or withheld source does not become low risk; bands remain advisory, not compliance clearance.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/risk.rs:58` (`pub struct TaxRiskAssessment {`): Module declares a tax risk assessment result separate from its risk request.

Reconciliation rule: Store assessment model edition and assessment timestamp as provenance; risk labels are not compliance determinations or completed review receipts.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/risk.rs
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

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Given identical assessment label from model editions A and B, report two distinct results; neither implies a regulator confirmed compliance.

Proposed acceptance IDs TFX04, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC08, TC10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0822 · rust/crates/calculations/tax/src/risk.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/risk.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/risk.rs.md)

Source Git blob: a5df45fba305c2200909c03bd0e00adf57824e76. Companion SHA-256: cfff44e1fb6fab2ddc82e6a38a92f4682d029ce57fc2e7cad067384367307f5d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [enum RiskLevel, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/risk.rs#L8)
- [fn as_str, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/risk.rs#L16)
- [struct TaxRisk, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/risk.rs#L27)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
