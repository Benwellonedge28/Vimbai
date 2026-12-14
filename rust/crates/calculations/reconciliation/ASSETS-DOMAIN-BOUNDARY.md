# Assets domain boundary — revision 39

Source: `rust/crates/domains/assets/ASSETS-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Continuation retrieval completed (59,306 returned characters); comparison uses extracted ownership passages, not current Rust source inspection.

## Controlling evidence
- Assets design assigns asset-specific calculations to Assets and delegates general discounting, probability and statistical calculations to shared capabilities.
- It assigns application of impairment calculations to asset-specific assessment to Assets; exact shared monetary primitives are mandatory.
- It requires component schedules, partial periods, production-based measurement, estimate changes, cessation and disposal-period calculations, and historical reconstruction.
- Inventory cost layers require chronology, returns, conversion costs, overhead allocation, losses and write-downs. These are not a mandate to create a second inventory engine in Calculations.

## Disposition matrix
| Capability | Owner / disposition | Acceptance gate |
|---|---|---|
| Generic depreciation and amortisation | Delegate Common Financial Mathematics | Same method, basis, dates, residual and precision; no duplicate fallback |
| Asset schedules and estimate changes | Assets; exclude lifecycle from Calculations | Explicit effective dates; prospective changes preserve historical results |
| Discounting and day counts | Common Financial Mathematics and Calendar | Irregular dates and zero rates supported |
| Impairment, fair value, NRV | Common Valuation for reusable measurement; Assets applies asset facts; Accounting decides recognition | Explicit assumptions, measurement basis and uncertainty; no competing valuation engine |
| Disposal arithmetic | Common Money and unique pure composition only if needed | Proceeds minus carrying amount and applicable costs reconcile; no journal generation |
| Production cost and equivalent units | Existing Cost Accounting candidate | Cost conservation; delegate generic allocation |
| Inventory cost layers | Assets/Inventory ownership conflict recorded for later Inventory comparison; no new Calculations state engine | Chronology, returns and write-downs preserved; no silent truncation |
| Revaluation and derecognition | Assets lifecycle and Accounting treatment | No policy selection or posting in Calculations |

## Verification requirements
Test zero useful life rejection, residual exceeding cost, partial periods, leap dates, units-of-production with zero denominator, component sums, estimate changes, impairment reversals under supplied policy, disposal at zero proceeds, currency mismatch and exact rounding residuals. Fully depreciated does not imply disposed. Pure numerical outputs are not posted balances. Preserve original capabilities and compatibility until equivalence and consumer tests pass. No Common or domain changes authorised. OVL-048, 079, 080, 116, 151 and 210 remain open; no finding closed by design comparison alone.
