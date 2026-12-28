# Grant recognition projection

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Money given by a government, spread over the years. Exact decimals; amounts are answered as text with two decimal places. The part of a year is rounded to the cent before it is taken off, so the parts add up.

| Rule | Where it is tested |
| --- | --- |
| A grant for an asset is spread over its life | `asset_grant_matches_the_service` |
| A grant for income counts at once | `income_grant_matches_the_service_including_its_wording` |

Pinned source: [rust/crates/calculations/tax_reporting/src/grants.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/grants.rs). Git blob `7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e`.

**Observed at the pin.** recognize separates asset and income grants, guards zero useful life and returns proposed recognition/journal rows, with default conditions text.

**Implementation and preservation contract.** Preserve model outputs without implying cash, eligibility or actual journal.

**Acceptance and floor.** Asset300 over3 years gives100 each year; income300 annual300 deferred0; zero useful life tested separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax_reporting/src/grants.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/grants.rs). Start at the pinned review anchor **enum GrantType**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e): Recognition helper receives a typed grant request.

Proposed qualified behavior: Require conditions and applicable policy version for any qualified basis, and keep predicted income, recognized income and external receipt separate.

Revision 58 source observation at 2187ba166dcc (blob 7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e): Grant model stores recognition class and conditions separately.

Proposed qualified behavior: Use applicable policy revision and admitted eligibility evidence; distinguish expected award, recognized amount and externally settled receipt rather than netting automatically.

Revision 48 source observation at 2187ba166dcc (blob 7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e): Grant module returns recognition/amortisation candidates.

Proposed protected behavior: Keep eligibility, receipt and Accounting decision separately linked; suggested lines not authoritative posted proof.

Revision 29 source observation at 2187ba166dcc (blob 7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e): recognize computes a projection using f64 and returns journal text including Dr Bank; it does not independently observe receipt.

Proposed protected behavior: Use approved classification, verified scope and conditions, exact basis and recognition schedule to build a draft. Missing or zero useful life must be explicitly interpreted under applicable policy, not silently turned into a qualified value. No illustrative bank leg can become observed settlement or posting evidence.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax_reporting/src/grants.rs:40` (`pub struct GrantRequest {`): Grant request includes granting authority, grant name and conditions but is a local input object.

Reconciliation rule: Grant amount and condition text in the local model must not be treated as independently confirmed grant receipt or satisfaction evidence.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax_reporting/src/grants.rs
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

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Protected representation: Keep calculator assumptions and exact terms apart from independent cash observation, approved accounting treatment and verified posting.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Given a synthetic grant amount and condition text without external references, return calculation candidate and leave receipt and satisfaction unresolved.

Proposed acceptance IDs TFX08, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs ASR12, ASR15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC06, TC08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs NF01, NF04, NF06, NF10, NF13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0828 · rust/crates/calculations/tax_reporting/src/grants.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/grants.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/grants.rs.md)

Source Git blob: 7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e. Companion SHA-256: efd12143193417f0aa2069093ed311bec27ffe2acda221b50e1a565122dca25d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/Cargo.toml): vimbai_tax_reporting. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [enum GrantType, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/grants.rs#L9)
- [fn value, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/grants.rs#L15)
- [enum GrantRecognition, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/grants.rs#L25)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
