# Modeled credit risk

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Rating, loss and return for a sound borrower. The return needs the `margin` of the loan and is null without it; until 2026-12-26 it was 8% | `credit_risk_matches_the_service`, `a_weak_borrower_is_declined_with_covenants` |
| A weak borrower is declined, with covenants; the chance over two years is exact | `a_weak_borrower_is_declined_with_covenants` |
| The bands and the score | `rating_bands_and_financial_score_match_the_service` |
| The interval is that of the level asked for: 90%, 95%, 99% or 99.9%. Until 2026-12-26 every level but 95% gave that of 99% | `historical_pd_uses_the_level_that_was_asked_for` |

Pinned source: [rust/crates/calculations/market_risk/src/credit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/credit.rs). Git blob `39f40233b98489d1b0e9813a9e17be9c75ff5827`.

**Observed at the pin.** analyze weights financial/qualitative 70/30 and estimates PD×LGD×EAD; historical_pd guards empty evidence.

**Implementation and preservation contract.** Preserve legacy grade and facility assumptions without lending approval or verified credit evidence.

**Acceptance and floor.** Grade90 versus below and historical count20/1000=.02 versus empty.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/market_risk/src/credit.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/credit.rs). Start at the pinned review anchor **struct Borrower**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/market_risk/src/credit.rs:9` (`pub struct Borrower {`): The credit calculation module defines typed borrower input with separately named identity and exposure metadata fields.

Revision 41 source observation at 2187ba166dcc (blob 39f40233b98489d1b0e9813a9e17be9c75ff5827): Uses composite rating and separate PD, LGD, EAD and ECL analysis.

Proposed protected behavior: Declare probability interval, model vintage and population; missing risk params are not zero, and model result cannot alone approve credit or impairment.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve input record identity and exact declared source edition independently from a model result; the calculation record does not supply a lending or external transaction decision.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/market_risk/src/credit.rs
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

File-specific proposed acceptance (NotRun): Given mock borrower records B1 and B2 with the same displayed label but different input record IDs, preserve both source references, with decision status unavailable.

Proposed acceptance IDs IV09, IV11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0768 · rust/crates/calculations/market_risk/src/credit.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/credit.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/credit.rs.md)

Source Git blob: 39f40233b98489d1b0e9813a9e17be9c75ff5827. Companion SHA-256: e8830ae0a44b3c3ba89e4b59d2f8325611c3a00c4626748106caa46a639d7039.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/Cargo.toml): vimbai_market_risk. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Borrower, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/credit.rs#L9)
- [fn new, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/credit.rs#L21)
- [fn drawn, L39](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/credit.rs#L39)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
