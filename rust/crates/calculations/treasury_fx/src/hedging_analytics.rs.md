# Futures, commodity and rate models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Hedges with futures, hedges of what a company buys and sells, and changes of the interest rate. Addresses `futures-hedging-analyze`,
`commodity-hedging-analyze` and `interest-rate-hedging-analyze`.

| Rule | Where it is tested |
| --- | --- |
| Futures are measured against what they cover | `futures_are_measured_against_what_they_cover` |
| A hedge that is too large is made smaller | `a_futures_hedge_that_is_too_large_is_made_smaller` |
| A commodity has one budget; `budget_rate` goes first | `a_commodity_is_over_or_under_one_budget` |
| Futures above a swing of 25%, options below | `the_plan_goes_by_how_far_a_price_swings` |
| `ebitda_impact_pct` is a part of `ebitda`, and null without it | `a_change_of_the_rate_costs_that_much_of_the_variable_debt` |
| When debt is fixed and when it is made longer | `debt_is_fixed_or_made_longer` |

Open, for the owner: the rates 5% plus the slope for new debt, the cost of 15% of the swing, and that the plan says futures where the advice says options.

Pinned source: [rust/crates/calculations/treasury_fx/src/hedging_analytics.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/hedging_analytics.rs). Git blob `eb9d37a921e1c4291ad1ecd490865a3fc36045c7`.

**Observed at the pin.** Separate analyzers model future positions, commodity exposure and interest-rate sensitivity; do not share one recommendation threshold.

**Implementation and preservation contract.** Preserve legacy thresholds, modeled probabilities/variance and result shapes; no trade recommendation authority or effect.

**Acceptance and floor.** Position zero-notional guard, commodity volatility boundary and weighted maturity empty/exposure conditions.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/treasury_fx/src/hedging_analytics.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/hedging_analytics.rs). Start at the pinned review anchor **struct FuturePosition**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/treasury_fx/src/hedging_analytics.rs:10` (`pub struct FuturePosition {`): The calculation module defines a typed future-position input record.

Revision 56 source observation at 2187ba166dcc (blob eb9d37a921e1c4291ad1ecd490865a3fc36045c7): Hedge effectiveness and position descriptions are distinct types.

Proposed qualified behavior: Freeze valuation date, horizon, scope and model basis; computed score does not prove recognition or permission.

Revision 41 source observation at 2187ba166dcc (blob eb9d37a921e1c4291ad1ecd490865a3fc36045c7): Separate pure analyzers produce exposure model outputs.

Proposed protected behavior: Distinguish modeled offset, approved hedge designation, valuation and observed settlement; preserve notional, currency/unit and residual exposure.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain calculation input record identity and observation timestamp separately from result semantics; a model-input record is not proof that a real position exists.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/treasury_fx/src/hedging_analytics.rs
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

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Mock future-position calculation records F1 and F2 with matching display fields and distinct input provenance; preserve both and no observed real position qualification.

Proposed acceptance IDs LQX10, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IV07, IV13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0847 · rust/crates/calculations/treasury_fx/src/hedging_analytics.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/hedging_analytics.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/hedging_analytics.rs.md)

Source Git blob: eb9d37a921e1c4291ad1ecd490865a3fc36045c7. Companion SHA-256: cf91dc1db4f1b8b9dce9e33ab672d0e27369d701e3c2409a0eb5cb32efc91b24.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/Cargo.toml): vimbai_treasury_fx. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct FuturePosition, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/hedging_analytics.rs#L10)
- [struct FuturesHedgingRequest, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/hedging_analytics.rs#L20)
- [struct PositionAnalysis, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/hedging_analytics.rs#L29)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
