# Batch 85 — Financial Instruments original closure review

Status: proposed design reconciliation; no D4 certification or source changes.

## Evidence
Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3; rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md, blob e72ed406ace20b4fbe4012841a8c694b2fe944f4. Fresh retrieval; opening 13,000 characters and final heading inventory reviewed. Original design reports earlier inspection of debentures, share classes, investment monitoring, debt management and IFRS calculations. Those consumer observations are historical claims, not freshly verified source findings. Full clause comparison remains open.

## Ownership and traceability
XO-45 retains OVL-058, OVL-149, OVL-151 as master anchors; no status changes. Instrument terms and identity are not accounting classification, valuation, holdings or lifecycle execution. Contracts owns generic agreement semantics; instrument terms reference immutable agreement revisions. Classification supplies generic taxonomy; Accounting determines framework classification and SPPI assessment. Market Data supplies observations; Valuation owns model application; Financial Mathematics owns generic numerical algorithms. Equity, Treasury and Investment own operational state. Ledger Core binds authoritative financial evidence, not instrument pricing or recognition. No Cargo edges admitted; R1 and ADR-003 remain controlling.

## Proposed contracts and acceptance
| Contract | Required evidence and outcome |
|---|---|
| Identity | Namespaced instrument and issuer identity; reused ticker must not merge instruments. |
| Revision | Immutable terms edition, effective and recorded time; historical lookup must reproduce old terms. |
| Debt | Exact principal, denomination, coupon convention and maturity; missing maturity differs from perpetual. |
| Floating coupon | Index, fixing date, observation revision, spread and fallback policy; missing fixing is unresolved, not zero. |
| Equity | Issuer, class and rights revision; no holdings or voting execution. |
| Derivative | Underlying reference, strike, payoff expression, exercise and settlement terms; unknown expression fails explicitly. |
| Settlement | Distinguish physical and cash settlement; validate currency or quantity evidence, never execute delivery. |
| Schedule | Calendar convention and explicit stub policy; no runtime scheduler. |
| Classification | A label change cannot establish SPPI or recognition eligibility. |
| Numerical | Exact contractual decimals and rationals; model approximations require explicit error and convergence evidence. |
| Registry | Missing offline edition returns unavailable; conflicting definitions are not silently merged. |
| Resource | Bounded expression evaluation and typed exhaustion; no arbitrary business caps. |

## Migration and qualification
Inventory actual consumers before changing public APIs. Verify historical claims of default monthly coupons, default USD, fixed tax assumptions, caller-supplied outstanding positions and bounded list scans against pinned source. Preserve compatibility adapters until differential tests and authorised migration; no destructive rewrite. Test valid, invalid, missing, conflicting and historical terms; permutation and replay tests; independent accounting and ledger boundary checks. No tests executed. Existing FI contracts, payoff and settlement specifications remain controlling. Full FC bindings, package allocation, source consumer verification and original clause review remain pending.
