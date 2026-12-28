# R&D credit method comparison

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The tax credit for research costs, worked out in two ways. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Both credits, and the qualifying costs by category | `r_and_d_credit_matches_the_service` |
| When both are equal, the alternative way is recommended | `an_equal_rate_recommends_the_alternative_method` |

Pinned source: [rust/crates/calculations/tax_reporting/src/credit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/credit.rs). Git blob `f8aacbb0ffe35001785d8ae76105c894b473d13a`.

**Observed at the pin.** calculate segregates total and qualifying spend, applies caller rates, preserves category order and favors alternative on tie.

**Implementation and preservation contract.** Keep qualification flags and tie compatibility; not verified eligibility or current policy.

**Acceptance and floor.** 100 qualifying and40 excluded total140; rates15/10 percent give15/10; equal selects alternative.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax_reporting/src/credit.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/credit.rs). Start at the pinned review anchor **struct Expenditure**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob f8aacbb0ffe35001785d8ae76105c894b473d13a): Typed claim request and result are independent of external submission.

Proposed qualified behavior: Preserve eligible source basis, caps, double-use guards via owner and eligibility disposition; calculation does not claim allocation.

Revision 48 source observation at 2187ba166dcc (blob f8aacbb0ffe35001785d8ae76105c894b473d13a): Module compares regular and simplified credit methods.

Proposed protected behavior: Retain evidence and alternatives; same spend must not be credited twice via overlapping rules.

Revision 23 source observation at 2187ba166dcc (blob f8aacbb0ffe35001785d8ae76105c894b473d13a): The pinned module computes claims from submitted expenditure records.

Proposed protected behavior: A calculation is a candidate credit only. Require distinct qualifying evidence and policy period; prevent applying same source benefit twice across overlapping claims. Do not classify a calculated credit as cash, a tax account debit or approved offset.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax_reporting/src/credit.rs:28` (`pub struct ClaimRequest {`): Claim request includes company, fiscal year and expense collection plus rates.

Reconciliation rule: Keep the claim draft identity and underlying recorded expense identities distinct from the calculated summary and any authority decision.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax_reporting/src/credit.rs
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

Protected representation: Store lines and exact eligible amounts, claim snapshot and independently approved application identity.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Draft C references two source lines with the same description; preserve both references and a draft status without inferring approval.

Proposed acceptance IDs TFX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TX11, TX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0827 · rust/crates/calculations/tax_reporting/src/credit.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/credit.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/credit.rs.md)

Source Git blob: f8aacbb0ffe35001785d8ae76105c894b473d13a. Companion SHA-256: fd83cd11b73df4fdc647e271c24d06e428c423e1f8bc50925127ae767b6dabb8.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/Cargo.toml): vimbai_tax_reporting. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Expenditure, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/credit.rs#L9)
- [fn new, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/credit.rs#L17)
- [struct ClaimRequest, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/credit.rs#L28)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
