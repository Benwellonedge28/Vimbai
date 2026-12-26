# Duration-banded capital gains fixture

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The tax on selling something for more than it cost. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Held for more than 365 days it is 20%, otherwise 35% | `long_term_twenty_percent`, `exactly_365_days_is_short_term` |
| A loss gives no tax | `loss_produces_zero_gain_and_zero_tax` |

The rates are fixed. Nothing outside this crate uses it yet.

Pinned source: [rust/crates/calculations/tax/src/capital_gains.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/capital_gains.rs). Git blob `56d4d9d10161ffc913f2d9cad97a57e171a10941`.

**Observed at the pin.** capital_gains_tax floors losses at zero and applies its legacy 20 percent only above365 days, otherwise35 percent.

**Implementation and preservation contract.** Preserve pinned threshold and loss behavior, not current tax policy or eligibility proof.

**Acceptance and floor.** Positive gain100 at day365 yields35, day366 yields20; negative gain modeled zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/capital_gains.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/capital_gains.rs). Start at the pinned review anchor **struct CapitalGainsResult**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 56d4d9d10161ffc913f2d9cad97a57e171a10941): Capital gains uses a named calculation entry point.

Proposed qualified behavior: Require documented acquisition/disposal basis, date and qualified conversion; estimate only, no approval or Ledger action.

Revision 48 source observation at 2187ba166dcc (blob 56d4d9d10161ffc913f2d9cad97a57e171a10941): Compatibility uses fixed holding threshold/rates and floors loss at zero gain.

Proposed protected behavior: Preserve historical route; qualified gain/loss, asset dates and exemptions require versioned policy and source basis.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/capital_gains.rs:8` (`pub struct CapitalGainsResult {`): Result carries company, asset name, fiscal year and computed gain but no source disposal receipt.

Reconciliation rule: An asset label and fiscal year do not uniquely identify a disposal; retain source record identity and calculation revision for every candidate result.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/capital_gains.rs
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

File-specific proposed acceptance (NotRun): Two synthetic disposals of identically named chairs in one year produce distinct source-linked results; neither constitutes a journal or verified filing.

Proposed acceptance IDs TFX01, TFX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC02, TC08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0815 · rust/crates/calculations/tax/src/capital_gains.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/capital_gains.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/capital_gains.rs.md)

Source Git blob: 56d4d9d10161ffc913f2d9cad97a57e171a10941. Companion SHA-256: b26ed7c353c378806970da264d3e44e64ddc67fc606234cd10f774e43ea18fed.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct CapitalGainsResult, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/capital_gains.rs#L8)
- [fn capital_gains_tax, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/capital_gains.rs#L18)
- [mod tests, L42](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/capital_gains.rs#L42)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
