# Compliance domain boundary — revision 43

Source: rust/crates/domains/compliance/COMPLIANCE-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval: 121061 characters; selected ownership passages reviewed. No Rust source inspection or equivalence proof in this revision.

## Evidence
The design identifies fixed risk scoring thresholds, universal 10% control-test failure and 20% significant-deficiency thresholds as historical weaknesses. It prohibits hardcoded universal legal deadlines, risk thresholds, reporting periods, monetary thresholds and compliance scores. Applicable values originate from versioned legal requirements, organisational policies or authorised configuration. Risk owns risk thresholds and dashboard calculations; Calendar owns date arithmetic; Tax owns tax calculations and treatment; Compliance owns operational obligations. These are design statements, not verification of current code.

## Reconciliation matrix
| Capability | Disposition | Acceptance gate |
|---|---|---|
| Control exception rate | Delegate generic ratio to Financial Math; Compliance supplies population and criteria | Zero population undefined; missing observations not zero; numerator bounded by denominator for count-based rates |
| Confidence and sampling | Delegate Statistics; Audit owns methodology | Validate confidence domain, population and sampling assumptions; no fixed confidence factor |
| Prudential ratios | Retain only distinct pure composition in market_risk/regulatory or existing equivalent | Explicit numerator, denominator, units, currency, methodology version; zero denominator typed error; no automatic compliance verdict |
| Threshold comparison | Common numeric comparison; Compliance owns applicability and outcome | Exact boundary, inclusive/exclusive rule explicit, missing threshold unavailable; no universal 10% or 20% |
| Risk scoring | Risk owns methodology; generic weighted arithmetic delegated | Explicit weights, scales, missing data policy; no fixed risk bands in Calculations |
| Tax thresholds | Taxation owns rules and determination; existing pure tax formulas conditional on uniqueness | Effective version, jurisdiction and supplied rates; no default jurisdiction or rate |
| Deadlines | Calendar owns date arithmetic; Compliance owns obligations | Explicit calendar, timezone and business-day convention; no system clock dependency |
| Compliance coverage | Compliance owns population semantics; generic aggregation delegated | Distinguish unknown, not applicable and assessed; no fabricated complete coverage |
| Regulatory reporting | Reporting/Compliance own composition and submission; pure numeric results only | No XBRL serialization, filing, evidence persistence or legal interpretation in Calculations |

## Numerical contract
Inputs must be immutable, explicit and versioned where methodology affects output. Money uses canonical exact arithmetic; ratios distinguish percentage from fraction. Approximate estimates carry uncertainty. Missing canonical APIs block migration rather than authorising duplicate implementations. Preserve existing APIs until consumer inventory, numerical parity, corrected reference vectors and migration approval are complete. No Common, domain or ledger changes. No findings closed. Relevant existing findings OVL-062, OVL-074, OVL-075, OVL-076, OVL-116, OVL-210 remain open. Proposed ownership assignments require equivalence review.
