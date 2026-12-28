# Black-Scholes portfolio estimate

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The prices of options are worked out once, in [market_risk](../../market_risk/src/options.rs.md). This file passes them on under the names they had here.

| Rule | Where it is tested |
| --- | --- |
| The answer is that of `market_risk` | `an_option_is_priced_by_the_one_that_was_kept` |

Pinned source: [rust/crates/calculations/treasury_fx/src/options.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/options.rs). Git blob `51e7d33cd97bbd36fcf8a98419bf62ef940157fa`.

**Observed at the pin.** price_options models call/put price, intrinsic and portfolio Greeks, guarded average premium and warning thresholds.

**Implementation and preservation contract.** Preserve model domains, aggregation and legacy branches; no live pricing guarantee or trade effect.

**Acceptance and floor.** At-the-money boundary, put/call opposite delta, empty portfolio premium guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/treasury_fx/src/options.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/options.rs). Start at the pinned review anchor **struct Option**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 51e7d33cd97bbd36fcf8a98419bf62ef940157fa): Portfolio summary and Greeks are separate outputs.

Proposed qualified behavior: Retain instrument terms, inputs and method precision, and refuse missing/different quote or expired terms; sensitivities are not an action.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/treasury_fx/src/options.rs:57` (`pub struct OptionsPricingResult {`): Result contains option valuations, portfolio summary and Greeks summary in separate fields.

Reconciliation rule: Store calculation results against their input snapshot; summaries remain derived views and do not create positions or actual trade evidence.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/treasury_fx/src/options.rs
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

File-specific proposed acceptance (NotRun): Given a hypothetical estimate with one position record and no trade confirmation, retain its summary and mark trade evidence absent.

Proposed acceptance IDs LQX07, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0852 · rust/crates/calculations/treasury_fx/src/options.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/options.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/options.rs.md)

Source Git blob: 51e7d33cd97bbd36fcf8a98419bf62ef940157fa. Companion SHA-256: 388ce97ea811927b6718e10f425f79fe1ea4186fcaf4a33fd0c915bc29a6ea02.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/Cargo.toml): vimbai_treasury_fx. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Option, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/options.rs#L8)
- [struct OptionsPricingRequest, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/options.rs#L19)
- [struct OptionValuation, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/options.rs#L26)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
