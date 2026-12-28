# European pricing model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The arithmetic is in `black_scholes.rs`: every step keeps 34 places, and only the answer is rounded.

| Rule | Where it is tested |
| --- | --- |
| A set of options adds up | `an_option_portfolio_adds_up` |
| Price and the four sensitivities match the textbook to 20 places | `the_right_to_buy_and_to_sell_match_the_textbook` |
| The cost of a day of waiting. Until 2026-12-26 it used the wrong point of the curve, and for a put the wrong sign | `a_day_of_waiting_costs_what_the_textbook_says` |
| A price of 21 digits keeps them | `a_very_long_price_keeps_its_digits` |
| A price, time or volatility that is not above zero is refused by name | `an_option_that_cannot_be_priced_is_refused_by_number_and_name`, `a_figure_that_has_to_be_above_zero_is_refused_by_name` |

Pinned source: [rust/crates/calculations/market_risk/src/options.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/options.rs). Git blob `855bef10fe9c56dd3f4c00cdc54f23176bd572d4`.

**Observed at the pin.** price derives model call/put, Greeks, intrinsic/moneyness and vega per percentage point; DTO wrappers preserve response.

**Implementation and preservation contract.** Retain shape and precision, no real market quote or trade instruction.

**Acceptance and floor.** Model call-put parity, strike equality, zero-notional average guard and wrapper output.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/market_risk/src/options.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/options.rs). Start at the pinned review anchor **struct Option**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/market_risk/src/options.rs:11` (`pub struct Option {`): The module defines a typed instrument calculation input separately from request and response record types.

Revision 41 source observation at 2187ba166dcc (blob 855bef10fe9c56dd3f4c00cdc54f23176bd572d4): The compatibility path implements Black-Scholes, moneyness and Greeks.

Proposed protected behavior: Requires finite admissible model inputs and separately specified expiry and zero-vol handling; disclose approximation and Greek units; theoretical value is not observed price.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep declared instrument identity, input dataset edition and supplied numeric representation separate from pricing-output provenance; a model price cannot establish trade execution.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/market_risk/src/options.rs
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

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Use synthetic input records O1 and O2 with equal displayed calculated result but different source snapshots; preserve both input references and no observed executed trade.

Proposed acceptance IDs IV04, IV11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0773 · rust/crates/calculations/market_risk/src/options.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/options.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/options.rs.md)

Source Git blob: 855bef10fe9c56dd3f4c00cdc54f23176bd572d4. Companion SHA-256: e8c499cb3f0b9908eea34807211b3a69f8abfbda590ade970adb8c044d58219b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/Cargo.toml): vimbai_market_risk. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Option, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/options.rs#L11)
- [fn call, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/options.rs#L24)
- [fn put, L42](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/options.rs#L42)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
