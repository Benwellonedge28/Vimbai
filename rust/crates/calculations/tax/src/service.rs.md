# Legacy corporate tax estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Company tax, the tax set aside during a year, prices between related companies, and the record of a return. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| The rate is the one that is sent. A country that is not in the short table needs one | `an_unlisted_jurisdiction_needs_its_rate` |
| A period carries the tax on its own income; the year is estimated from the income so far | `each_period_carries_the_tax_on_its_own_income` |
| Deferred tax comes from temporary differences of a known type, at the rate that was sent | `deferred_tax_comes_from_temporary_differences_of_a_known_type` |
| A return is `filed` only with the date it was filed on | `a_return_is_filed_only_when_the_caller_gives_the_date` |
| A price more than 5% off the average needs a look | `transfer_pricing_flags_a_move_beyond_five_percent` |

Still open: with nothing to compare with, prices are compared with 0. See the readiness register.

Pinned source: [rust/crates/calculations/tax/src/service.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/service.rs). Git blob `5360444b7392a46d5cf56c3d594f00dbdd5da513`.

**Observed at the pin.** calculate uses fixed jurisdiction values and unknown 25 percent fallback; provision annualizes by integer 12 divided by period, with legacy deferred labels.

**Implementation and preservation contract.** Keep fixed assumptions as compatibility only, no current tax or filing claim.

**Acceptance and floor.** Unknown jurisdiction, period1 versus4 factors12 and3, no filing receipt generated.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/service.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/service.rs). Start at the pinned review anchor **fn round2**, line 27; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 5360444b7392a46d5cf56c3d594f00dbdd5da513): Calculate, provision, transfer pricing and compliance calculations are independent methods.

Proposed qualified behavior: Do not attach effects or statutory authority to compatibility output; strict versioned prerequisite matrix qualifies result separately.

Revision 48 source observation at 2187ba166dcc (blob 5360444b7392a46d5cf56c3d594f00dbdd5da513): Source documents compatibility receipt and result quirks.

Proposed protected behavior: Receipt generated from caller input is not tax authority acknowledgement; use explicit synthetic/real receipt types.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/service.rs:54` (`pub fn calculate(payload: &Value) -> Result<Value, String> {`): Service exposes JSON calculation function independently from provision and compliance functions.

Reconciliation rule: Record the exact endpoint result kind and input schema edition at the compatibility boundary; a numeric figure alone cannot establish provenance.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/service.rs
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

File-specific proposed acceptance (NotRun): Two synthetic service responses both contain amount 10 but are typed provision and calculation; preserve both kinds and reject cross-kind substitution.

Proposed acceptance IDs TFX02, TFX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC03, TC05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0823 · rust/crates/calculations/tax/src/service.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/service.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/service.rs.md)

Source Git blob: 5360444b7392a46d5cf56c3d594f00dbdd5da513. Companion SHA-256: 80d34525231fc7e55cdd316fa40487ae352a4bfd83421033f62dea0199e77ca5.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round2, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/service.rs#L27)
- [fn amount_sum, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/service.rs#L31)
- [fn rate_for, L43](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/service.rs#L43)

Local test declarations located: 9; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
