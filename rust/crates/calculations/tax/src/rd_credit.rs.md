# Modeled R&D credit ranking

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The credit for research, worked out in two ways. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Only spending that qualifies counts | `qualifying_split_and_breakdown` |
| The larger credit is recommended | `regular_credit_wins` |
| Equal credits recommend the second way | `tie_goes_to_alternative` |

Pinned source: [rust/crates/calculations/tax/src/rd_credit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/rd_credit.rs). Git blob `7178b496a86ab0f56967bc33186f7639cfebb743`.

**Observed at the pin.** rd_credit_claim multiplies qualified spend by supplied regular/alternative rates and chooses alternative on tie.

**Implementation and preservation contract.** Keep ranking and wire outputs without inferring verified eligible expenditure or current policy.

**Acceptance and floor.** 100 at .20/.14 yields20 and14; identical rates yield alternative.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/rd_credit.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/rd_credit.rs). Start at the pinned review anchor **struct Expenditure**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 7178b496a86ab0f56967bc33186f7639cfebb743): Dedicated R&D credit claim calculation is exposed.

Proposed qualified behavior: Record exact admitted eligible spend, rate/version and caps, without consuming credit, submitting claim or marking collection.

Revision 48 source observation at 2187ba166dcc (blob 7178b496a86ab0f56967bc33186f7639cfebb743): Legacy regular and simplified calculations are separate alternatives.

Proposed protected behavior: Label modeled alternatives and preserve eligibility and approved source evidence; don't claim entitlement to collected cash.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/rd_credit.rs:8` (`pub struct Expenditure {`): Input carries category, amount and caller-supplied qualification flag.

Reconciliation rule: Preserve source expense record identity and qualification evidence separately from display category and supplied boolean in any calculated historical record.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/rd_credit.rs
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

File-specific proposed acceptance (NotRun): Two expenses named supplies with distinct record IDs remain traceable as separate inputs; neither calculated result represents authority approval.

Proposed acceptance IDs TFX01, TFX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0820 · rust/crates/calculations/tax/src/rd_credit.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/rd_credit.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/rd_credit.rs.md)

Source Git blob: 7178b496a86ab0f56967bc33186f7639cfebb743. Companion SHA-256: 79e6001e8da8c14e1a8e1a4873a0b17d3e204b6d5236b6bdb4166a008b9a5a0e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Expenditure, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/rd_credit.rs#L8)
- [struct RdClaimResult, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/rd_credit.rs#L16)
- [fn rd_credit_claim, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/rd_credit.rs#L28)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
