# fx.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`. Complete source inspected. D2 candidate; proposed interfaces, unclaimed local draft.

## Authority and observed behavior
Item/Rates/restated select closing, average or historical rate by broad classification. RateTable accepts unchecked rows, dates checked only for shape, in_force selects latest effective date regardless of source, ties depend on input order. gap uses fixed 5 percent and permits negative inputs. difference is restated minus carried, not universally a gain for liabilities. Translated::balances subtracts its own residual, so cannot establish source integrity. Existing tests pin simplified IAS 21 examples, not full compliance.

## Proposed contracts
`RateObservation { id, pair, exact_rate, effective_at, recorded_at, source_id, revision, evidence_digest }`; validated positive rate and distinct resolved currency identities; same-unit conversion is identity, not arbitrary rate. `RateQuery { pair, valuation_at, knowledge_cutoff, purpose, policy_revision }`; `select(snapshot, query) -> Result<RateEvidence, FxError>`. Currency registry owns identity; dates owns calendar validation; Money owns checked arithmetic. Domain accounting policy owns eligibility, not this helper. Store immutable observations with supersession links and Book scope. Index by pair/source/effective time; filter recorded_at <= cutoff, approved source and revision, then choose latest effective observation using explicit priority; conflicting equally ranked observations fail. No implicit inverse or triangulation; policy can permit exact rational inversion or path with each leg evidence and rounding only at final boundary. Missing or stale rate fails or explicitly marks nonposting estimate. Offline uses locally verified snapshot, no required network.

## Valuation and reconciliation
Separate functional-currency transaction recognition, settlement, period remeasurement and presentation translation. Policy classifies monetary liabilities/assets, historical-cost and fair-value nonmonetary items, flows, equity and retained earnings. Historical-cost uses transaction rate, fair-value uses valuation date rate; presentation translation uses applicable closing rates for assets/liabilities and transaction rates for flows, average only where policy establishes appropriate approximation. No universal IAS 21 policy for every jurisdiction. Compute signed carrying change; recognition policy determines gain/loss direction and destination (profit/loss or OCI as applicable). Validate source trial balance and completeness before translation; independently reconcile opening equity, movements and closing translated balances. Record CTA with rate evidence and rounding residual separately; never use residual as proof of balance. `gap_checked(official, market, threshold, policy)` rejects nonpositive rates, compares exact cross-products before rounding output. Threshold is configurable, not fixed. Persist selected rate IDs, source and policy revision with posting; later revisions never silently rewrite history.

## Integration, security and resilience
Retain legacy Rate/RateTable only behind explicit compatibility adapter pending consumer inventory. Reject invalid dates and unknown currencies at boundary; bounded parsing, lookup and arithmetic budgets; no arbitrary lifetime record cap. Authorization and atomic audit delegated to storage/domain, not calculator. Redact protected values in errors. Deterministic replay uses immutable snapshots and explicit valuation dates; failed conversion leaves posting unchanged. Safe Rust, no float bridges in posting.

## Acceptance criteria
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
