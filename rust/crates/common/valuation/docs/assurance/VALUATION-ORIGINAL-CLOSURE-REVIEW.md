# Valuation original closure review — Batch 89

Proposed design, not D4 approval. Fresh repository retrieval: Benwellonedge28/Vimbai at a8b5ac33941a5a008718c45c6771f0d78de503d3, rust/crates/common/valuation/VALUATION-DESIGN.md, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36. Reviewed opening 15,000 characters only. The historical source findings in that document are not freshly verified consumer code. Its older commit inventory must not be treated as current workspace evidence.

## Ownership and migration
Valuation owns measurement basis, method applicability, model composition, assumptions and evidence-bearing results. Financial Mathematics owns generic discounting, root solving and curve construction; Statistics owns estimation and probability; Actuarial owns life-contingent models; Market Data owns observations; Accounting selects recognition and applicable measurement policy; Ledger Core remains unchanged. Capital Valuation retains corporate finance workflows and consumes approved reusable models; no duplicate DCF or option pricing engines. Existing common Money is authoritative; no floating-point monetary conversion without explicit qualified boundary. No new Cargo edges admitted.

Historical design reports default EV/EBITDA 10, P/E 15, dividend discount required return 12% and growth 5%, composite weights 40/40/20, fixed 85–115% range, empty results zero, invalid rates zero, DCF f64, unknown option type treated as put, and theta unit issues. Reinspect actual consumers before migration; remove silent assumptions only with compatibility plan and explicit policy. Missing methods require explicit rejection or approved renormalisation, never implicit zero.

## Existing candidate bindings
FC-381 cost, FC-382 income, FC-383 market, FC-386 reproduction, FC-387 evidence, FC-389 hierarchy, FC-391 recoverable amount, FC-393 registry, FC-396 options, FC-398 quantisation, FC-400 sensitivity, FC-467 specification, FC-468 portable vectors, FC-469 executable tests. These are existing anchors, not new contracts or verified dependency edges. All 23 candidate contracts require individual qualification.

## Proposed independent acceptance vectors
| ID | Input | Expected |
|---|---|---|
| V89-01 | Cash flow 100, discount factor 4/5 | 80 exactly |
| V89-02 | Cash flow 100, certified factor interval [0.79,0.81] | [79,81], no unique rounded amount |
| V89-03 | Missing comparable multiple | Unavailable, no default 10 or 15 |
| V89-04 | Dividend 5, required return 0.10, growth 0.10 | Invalid Gordon model domain |
| V89-05 | Values 100 and 200, weights 0.4 and 0.4, third missing | Reject unless explicit renormalisation; if approved result 150 |
| V89-06 | Empty model results | Unavailable, not zero |
| V89-07 | Unknown option type | Invalid input, not put |
| V89-08 | Cash flows in different currencies without conversion evidence | Reject |
| V89-09 | Revised quote after knowledge cutoff | Pinned replay unchanged |
| V89-10 | Linear model y=3x+2, x changes 4 to 5 | Change 3, sensitivity 3 |
| V89-11 | Unsupported model or nonconvergence | Distinct typed outcomes |
| V89-12 | Cancellation or resource exhaustion | No authoritative result or posting |

## Reproduction and failure
Bind subject, purpose, effective date, knowledge cutoff, method edition, input evidence, currency, unit, assumptions, algorithm and dependency editions, precision context and rounding policy. Separate numerical enclosure from model uncertainty and scenario ranges. Preserve historical results and corrections. No implicit latest observations. No persistence or posting authority. Caller supplies resource budget; no arbitrary fixed limit. Safe Rust. Independent oracle and cross-platform verification pending; no executable tests run. Full clause comparison, consumer inspection, package allocation and individual prerequisite qualification remain open.
