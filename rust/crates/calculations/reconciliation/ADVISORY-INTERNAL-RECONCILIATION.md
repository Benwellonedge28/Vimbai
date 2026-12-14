# Revision 75 — Advisory internal reconciliation

Design baseline: existing Advisory design inventory and Common/Domain reconciliation documents, pinned repository baseline ba0466dca2a0e33d60f482d6bab25210bc2128e7. No individual Rust implementation inspected in this revision. This decision supersedes candidate expansion trees, not existing functionality.

## Existing file migration matrix
| Path under advisory/ | Destination candidate | Gate |
|---|---|---|
| Cargo.toml | Compatibility package | Preserve crate identity and dependency graph until consumers migrate |
| src/lib.rs | Compatibility facade | Preserve exports, types and error semantics |
| src/audit.rs | Audit / assurance / Statistics | Separate engagement policy from numerical sampling; compare assurance first |
| src/contracts.rs | Contracts / Financial Mathematics | Separate terms evaluation from arithmetic; preserve historical versions |
| src/portfolios.rs | Investment / Statistics / Valuation | Compare capital_valuation and market_risk; no duplicate optimisation or pricing |
| src/studies.rs | Finance / Financial Mathematics | Separate feasibility decision from cash flow arithmetic |
| src/substantive_testing.rs | Audit / Statistics | Compare assurance sampling; preserve population and confidence semantics |
| src/treasury.rs | Treasury / treasury_fx / Financial Mathematics | Compare existing FX and liquidity kernels; preserve quote conventions |

## Candidate file disposition
| Proposed path | Decision |
|---|---|
| feasibility/mod.rs | Do not create; Finance owns orchestration |
| feasibility/commercial.rs | Finance owns commercial assumptions and assessment |
| feasibility/economic.rs | Finance owns appraisal semantics; delegate arithmetic |
| feasibility/financial.rs | Delegate NPV, IRR, discounting to Financial Mathematics |
| decisions/mod.rs | Do not create; domain owns decisions |
| decisions/alternatives.rs | Calling domain owns alternatives |
| decisions/weighted_scoring.rs | Statistics generic weighting; domain selects weights |
| decisions/decision_tree.rs | Statistics probability and expected value; domain owns alternatives |
| decisions/opportunity_cost.rs | Financial Mathematics arithmetic; Finance semantics |
| restructuring/mod.rs | Do not create; Finance owns restructuring |
| restructuring/recovery_scenarios.rs | Risk/Finance assumptions; Statistics and Valuation maths |
| restructuring/debt_capacity.rs | Treasury/Finance methodology; Financial Mathematics arithmetic |
| sensitivity/mod.rs | Do not create duplicate scenario infrastructure |
| sensitivity/breakpoints.rs | Statistics solver or Valuation model sensitivity |
| sensitivity/comparative_scenarios.rs | Statistics generic comparison; domain supplies scenarios |
| tests/decision_models.rs | Preserve candidate vectors in authoritative owner tests; no new advisory model |
| tests/reproducibility.rs | Compatibility parity tests while facade exists |

## Numerical acceptance vectors (design only)
- Weighted score: 80 at 0.6 and 90 at 0.4 = 84; invalid or unnormalised weights follow explicit canonical contract, never silent normalization.
- Expected value: 100 at probability 0.7 and -50 at 0.3 = 55; invalid probability mass rejected under supplied model.
- DCF: 110 due in one year at 10% = 100 under annual compounding; zero rate valid; use canonical calendar for irregular dates.
- Portfolio return: 60% at 10%, 40% at -5% = 4%; currency and weight basis explicit.
- Scenario delta: 120 minus 100 = 20; relative change 20%; zero baseline undefined for relative change.
- Sampling: empty population must not produce an invented confidence estimate; Audit supplies sampling objective, Statistics owns numerical method.
- Missing cross-currency rate must fail explicitly; no implicit unity.

## Migration contract
No new production Advisory files approved. Existing Cargo.toml and src files remain until export inventory, consumer graph, canonical API availability, reference vectors, error parity, exact monetary precision, and feature preservation are verified. A forwarding facade may remain temporarily; no duplicate fallback algorithms. No dependency from Calculations into domain state. Domain consumers must call canonical providers directly where feasible. If no residual unique cross-domain mathematical composition is demonstrated, retire the package only after migration approval. Common and Domains unchanged.

OVL-048,049,051,058,069,075,076,116,210 remain open. No implementation or numerical test execution claimed.
