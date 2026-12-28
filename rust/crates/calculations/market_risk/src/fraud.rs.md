# Indicator score heuristic

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The three groups of signs and their weights | `fraud_risk_matches_the_service` |
| Without signs it says so | `a_clean_audit_reports_the_reassuring_lines_instead_of_nothing` |

**Open, for the owner:** `financial_indicators` and `industry` are accepted and do not count.

Pinned source: [rust/crates/calculations/market_risk/src/fraud.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/fraud.rs). Git blob `2e27000b31e105cfc077e08e4a73cb8a6c06e0c9`.

**Observed at the pin.** assess combines pressure/opportunity/rationalization with high at least70, medium at least40 and explanatory fallbacks.

**Implementation and preservation contract.** Keep output labels, no actual finding, customer restriction or audit determination.

**Acceptance and floor.** Empty retains fallback; add control gaps and compare modeled opportunity separately from overall result.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/calculations/market_risk/src/fraud.rs](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/calculations/market_risk/src/fraud.rs#L56). The pinned calculation response is a typed advisory assessment structure; existing source result category is not an independent audit finding or financial effect.

Reconciliation rule: Advisory result metadata retains original audit identity and assessment status independently of any separately authorized finding. No classification label authorizes a posting, investigation or decision.

File-specific proposed acceptance (NotRun): Use two manually constructed opaque advisory result descriptors sharing category label but distinct audit IDs. Preserve both IDs and no owner finding/posting receipt; do not run a fraud-scoring calculation.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/market_risk/src/fraud.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/fraud.rs). Start at the pinned review anchor **struct FraudAssessmentRequest**, line 9; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

## Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/market_risk/src/fraud.rs
   ↓
authorized domain or financial reader
```

## Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

## Serialization

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

## Testing

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0770 · rust/crates/calculations/market_risk/src/fraud.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/fraud.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/fraud.rs.md)

Source Git blob: 2e27000b31e105cfc077e08e4a73cb8a6c06e0c9. Companion SHA-256: f3ef4aa0b0ca239bfc4ca50efcaca7168a197e38f77a9e7e4381fa7eec1fb3e0.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/Cargo.toml): vimbai_market_risk. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct FraudAssessmentRequest, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/fraud.rs#L9)
- [fn new, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/fraud.rs#L21)
- [fn small_company, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/fraud.rs#L34)

#### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
