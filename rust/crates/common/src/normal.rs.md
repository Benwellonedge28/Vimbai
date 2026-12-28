# Normal distribution and option model arithmetic

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The old curve and option prices, in floats. No calculator uses them since 2026-12-26: the curve is in
[normal_curve.rs](numeric/approximation/normal_curve.rs.md) and the option prices are in
[black_scholes.rs](../../calculations/market_risk/src/black_scholes.rs.md), both exact. The old names were taken out on 2026-12-27; `REMOVED` in
[deprecated_exports.rs](compatibility/deprecated_exports.rs.md) says where each kind of work went. Only `payload_text` is left here; its successor is
`encoding::structured::text_field`.

Pinned source: [rust/crates/common/src/normal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/normal.rs). Git blob `659c69aa78b9b26481d995fbf38203db360ca914`.

**Observed at the pin.** erf, norm_cdf, norm_pdf, d1_d2 and call/put paths centralize approximate f64 math and legacy helper payload extraction.

**Implementation and preservation contract.** Retain approximation and domain assumptions and distinguish estimate from market observations, pricing advice or execution.

**Acceptance and floor.** CDF symmetry around zero, midpoint0.5, benchmark model fixture under explicit tolerance and invalid-input caller boundary.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/common/src/normal.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/normal.rs). Start at the pinned review anchor **fn erf**, line 19; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/common/src/normal.rs:19` (`fn erf(`): The Common normal math module declares an error-function approximation helper.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve input numeric representation, approximation method edition and explicitly represented domain limits with any numerical result; do not assert exactness from decimal display precision.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/common/src/normal.rs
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

File-specific proposed acceptance (NotRun): Supply two synthetic numeric inputs whose rounded displayed output matches under one method, preserving distinct source values and method edition, with output classified approximation.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0872 · rust/crates/common/src/normal.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/normal.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/normal.rs.md)

Source Git blob: 659c69aa78b9b26481d995fbf38203db360ca914. Companion SHA-256: 6af3f1b41ba2231a23ccaa2d8a4b4c0b29d2beaafb1770ab3ee6f14fe558c05b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml): vimbai_common. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn erf, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/normal.rs#L19)
- [fn erfc_asymptotic, L48](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/normal.rs#L48)
- [fn norm_cdf, L68](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/normal.rs#L68)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: normal.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## normal.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `659c69aa78b9b26481d995fbf38203db360ca914`. Complete source inspected. D2 candidate; proposed interfaces, unclaimed local draft.

### Authority and observations
This is statistical normal distribution and Black-Scholes, not general normalization. erf uses series with fixed threshold and iteration count; comment claims compensation but loop uses ordinary sum. CDF subtractive cancellation loses extreme lower tails. d1_d2 divides by volatility and sqrt(time) without domain validation. Black-Scholes assumes European options without dividends. payload_text conflates missing and wrong type; it is unrelated to statistical model authority.

### Proposed contract
`ModelInput { spot, strike, years, rate, volatility }`, `ModelPolicy { version, tolerance, work_budget }`, `ModelEstimate { value, error_bound, model_revision }`; checked finite positive spot/strike, nonnegative time/volatility, finite rate; reject invalid inputs. At expiry return intrinsic payoff; at zero volatility use discounted deterministic payoff. Compute log-moneyness with stable log difference, checked discount factor and intermediate finiteness. Use reviewed numerical approximation with documented domain and error bound; evaluate complementary tail directly instead of subtracting nearly equal values. Iteration stops on certified error target or returns convergence/budget error; algorithm constants justified by accuracy analysis, not arbitrary business ceilings. No unsupported precision claims. Verify nonnegative prices, upper/lower no-arbitrage bounds and put-call parity within stated error; do not silently clamp significant violations. Model output approximate, not exact Money; posting boundary explicit valuation policy and evidence. Dividend/other models separate versioned extensions, not silently assumed.

### Payload compatibility and integration
`payload_text` legacy wrapper remains until common input validation authority established; proposed typed field reader distinguishes Missing/Null/Invalid/Present and validates length/encoding per schema. Database read delegates rather than duplicates. Risk/treasury/options consumers reconcile model assumptions and error handling. Pure deterministic functions, no network, no secrets, Safe Rust; resource budget for batch calculations and cancellation. Reference high-precision oracle and adversarial domain tests.

### Acceptance criteria
1. CDF monotonic and bounded.
2. Tail accuracy checked against reference oracle.
3. Invalid spot or strike rejected.
4. Negative time or volatility rejected.
5. Expiry equals intrinsic payoff.
6. Zero volatility uses deterministic limit.
7. Nonfinite intermediate returns error.
8. Put-call parity within declared tolerance.
9. Budget exhaustion explicit.
10. Missing and malformed payload text distinguished.
