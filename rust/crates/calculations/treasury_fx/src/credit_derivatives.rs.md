# Credit derivative approximation

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What insurance against somebody not paying is worth. Address `credit-derivatives-analyze`. Each position needs the spread of today.

| Rule | Where it is tested |
| --- | --- |
| A position is worth the agreed spread less the one of today, for as long as nobody fails | `a_position_is_worth_the_spread_it_is_ahead_of_the_market` |
| Insurance that was bought is worth the opposite | `insurance_that_was_bought_is_worth_the_opposite` |
| Without a rate and a chance of failing, every year counts in full | `without_a_rate_or_a_chance_of_failing_every_year_counts_in_full` |
| A name without a spread of today is refused | `a_name_without_a_market_spread_is_refused` |

Pinned source: [rust/crates/calculations/treasury_fx/src/credit_derivatives.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/credit_derivatives.rs). Git blob `9440d2e1c9f60cfaeb558917ec4bf6386c5a42ef`.

**Observed at the pin.** analyze_credit_derivatives discounts maturity and models expected loss with fixed .01; CDS premium less protection, spread bps.

**Implementation and preservation contract.** Preserve distinct CDS/index outputs and labelled fixed assumptions. No verified quote or advice.

**Acceptance and floor.** CDS fixture spread difference30 positive mark, index −20 negative mark, recovery.4 echoed.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/treasury_fx/src/credit_derivatives.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/credit_derivatives.rs). Start at the pinned review anchor **struct CreditPosition**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 9440d2e1c9f60cfaeb558917ec4bf6386c5a42ef): The code exposes request, position valuation and response types.

Proposed qualified behavior: Require versioned assumptions and quote cut for each position and label estimates; never certify a trade, payable or actual exposure observation from model output.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/treasury_fx/src/credit_derivatives.rs:35` (`pub struct CreditPositionValuation {`): Valuation record carries position ID, market and current spreads and computed amounts.

Reconciliation rule: Retain input snapshot and model edition as valuation provenance; a valuation record is never a confirmed position transfer or settlement.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/treasury_fx/src/credit_derivatives.rs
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

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Equal synthetic valuations for two distinct position IDs remain separate; missing settlement evidence cannot be replaced by the equal computed value.

Proposed acceptance IDs LQX10, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0840 · rust/crates/calculations/treasury_fx/src/credit_derivatives.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/credit_derivatives.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/credit_derivatives.rs.md)

Source Git blob: 9440d2e1c9f60cfaeb558917ec4bf6386c5a42ef. Companion SHA-256: 85d6c248f71b83a5cb20e270f35c901a9fab8b1840130c3472cc10586dbfe9b1.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/Cargo.toml): vimbai_treasury_fx. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct CreditPosition, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/credit_derivatives.rs#L13)
- [struct CreditDerivativesRequest, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/credit_derivatives.rs#L25)
- [struct CreditPositionValuation, L35](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/credit_derivatives.rs#L35)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
