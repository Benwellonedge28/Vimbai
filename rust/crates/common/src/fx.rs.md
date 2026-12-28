# Exchange difference and translation arithmetic

Pinned source: [rust/crates/common/src/fx.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/fx.rs). Git blob `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`.

**Observed at the pin.** Defines Item and Rates and uses exact decimals to choose closing for monetary, average for income/expense and historical for equity/nonmonetary; computes signed exchange and translation results.

**Implementation and preservation contract.** Keep item classifications and signs, no live quote, compliance determination or ledger posting; callers prove each rate and item nature.

**Acceptance and floor.** Compare monetary versus stock at different closing/historical rates; signed gain/loss and retained translation difference.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Effective time and recorded rate tie

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns quote shape; authorized rate repository owns immutable quotes; Accounting owns policy selection.

**Typed input and preconditions:** QuoteRevision, DirectedPair, EffectiveDate, RecordedAt, SnapshotCut, AllowedSourceSet, source precedence and max age.

**Required result:** Select latest eligible effective date not after business date, recorded by snapshot cut, then explicit source precedence. Distinct unresolved equal-priority revisions disagreeing on value are Conflict. Persist the selected revision and selection profile with derived evidence.

**Failure/no-effect boundary:** No future quote, inverse or cross pair fallback, stale-rate substitute, invalid civil date or implicit insertion-order tie. No owner receipt from rate selection.

**Acceptance cases (NotRun):**

- B103-04-A: Two eligible USD→EUR quotes on same day at 0.82 and 0.84 with same precedence produce Conflict regardless of order.
- B103-04-B: The 0.80 Monday quote known at the cut is retained if Tuesday 0.81 is recorded after the cut, assuming both satisfy max age.


## Tied effective-date FX observations

### Ownership

This file owns deterministic directional rate eligibility and explicit tie behavior.

### Does not own

This file does not own approving sources, market instructions, or posting financial effects.

### Invariants

Legacy in_force chooses the max eligible date for a pair. A qualified selection also checks supplied source admission and exact edition, retains provenance, and stops on conflicting rate observations at the same chosen date absent authorized tie precedence. No inversion or triangulation without explicit caller-supplied qualified rule.

### Integration

~~~text
Pinned directional rate table and cutoff
   ↓
Tied effective-date FX observations
   ↓
Treasury and calculation inputs
~~~

### Scalability

Filter a stream under a fixed revision; a partial page cannot prove unique eligible observation.

### Determinism

Pin policy, source eligibility and effective instant/day; input row order cannot resolve conflicts.

### Resource safety

Keep rate selection pure and exact; do not fetch or invent missing market inputs.

### Errors

RateCoverageIncomplete, RateTieConflict, NoEligibleRate.

### Serialization

Rate row identity, oriented pair, exact rate, source edition and effective cutoff.

### Testing

**Proposed; NotRun.** Two admitted same-day USD/EUR observations disagree; both input orders produce the same conflict. A later effective day cannot qualify for the current cut.

---

## Reconciled contract: fx.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## fx.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`. Complete source inspected. D2 candidate; proposed interfaces, unclaimed local draft.

### Authority and observed behavior
Item/Rates/restated select closing, average or historical rate by broad classification. RateTable accepts unchecked rows, dates checked only for shape, in_force selects latest effective date regardless of source, ties depend on input order. gap uses fixed 5 percent and permits negative inputs. difference is restated minus carried, not universally a gain for liabilities. Translated::balances subtracts its own residual, so cannot establish source integrity. Existing tests pin simplified IAS 21 examples, not full compliance.

### Proposed contracts
`RateObservation { id, pair, exact_rate, effective_at, recorded_at, source_id, revision, evidence_digest }`; validated positive rate and distinct resolved currency identities; same-unit conversion is identity, not arbitrary rate. `RateQuery { pair, valuation_at, knowledge_cutoff, purpose, policy_revision }`; `select(snapshot, query) -> Result<RateEvidence, FxError>`. Currency registry owns identity; dates owns calendar validation; Money owns checked arithmetic. Domain accounting policy owns eligibility, not this helper. Store immutable observations with supersession links and Book scope. Index by pair/source/effective time; filter recorded_at <= cutoff, approved source and revision, then choose latest effective observation using explicit priority; conflicting equally ranked observations fail. No implicit inverse or triangulation; policy can permit exact rational inversion or path with each leg evidence and rounding only at final boundary. Missing or stale rate fails or explicitly marks nonposting estimate. Offline uses locally verified snapshot, no required network.

### Valuation and reconciliation
Separate functional-currency transaction recognition, settlement, period remeasurement and presentation translation. Policy classifies monetary liabilities/assets, historical-cost and fair-value nonmonetary items, flows, equity and retained earnings. Historical-cost uses transaction rate, fair-value uses valuation date rate; presentation translation uses applicable closing rates for assets/liabilities and transaction rates for flows, average only where policy establishes appropriate approximation. No universal IAS 21 policy for every jurisdiction. Compute signed carrying change; recognition policy determines gain/loss direction and destination (profit/loss or OCI as applicable). Validate source trial balance and completeness before translation; independently reconcile opening equity, movements and closing translated balances. Record CTA with rate evidence and rounding residual separately; never use residual as proof of balance. `gap_checked(official, market, threshold, policy)` rejects nonpositive rates, compares exact cross-products before rounding output. Threshold is configurable, not fixed. Persist selected rate IDs, source and policy revision with posting; later revisions never silently rewrite history.

### Integration, security and resilience
Retain legacy Rate/RateTable only behind explicit compatibility adapter pending consumer inventory. Reject invalid dates and unknown currencies at boundary; bounded parsing, lookup and arithmetic budgets; no arbitrary lifetime record cap. Authorization and atomic audit delegated to storage/domain, not calculator. Redact protected values in errors. Deterministic replay uses immutable snapshots and explicit valuation dates; failed conversion leaves posting unchanged. Safe Rust, no float bridges in posting.

### Acceptance criteria
1. Reject impossible calendar dates.
2. Reject zero and negative rates.
3. Unknown currency fails.
4. As-of lookup excludes future effective and recorded observations.
5. Equal-priority conflicts fail deterministically.
6. Source policy distinguishes market and official rates.
7. Same-unit conversion preserves exact amount.
8. Liability and asset gain signs follow policy.
9. Fair-value and historical-cost cases select correct evidence.
10. Unbalanced source cannot pass via CTA.
11. Gap threshold configurable and exact at boundary.
12. Offline replay reproduces historical posting from evidence.
