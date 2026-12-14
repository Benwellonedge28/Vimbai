# Treasury domain boundary — Revision 34

Source: `rust/crates/domains/treasury/TREASURY-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Complete continuation retrieval (103790 characters); comparison of extracted ownership passages, not a source-code audit.

Evidence: Treasury declares `vimbai_treasury_fx` as a dependency; its design requires mathematical reuse and historical analytical snapshots, assigns reusable amortisation to Financial Mathematics, forecasting to Statistics, instrument definitions to Financial Instruments, pricing to Valuation and hedge accounting applicability to Accounting. Regulatory calculations require applicable jurisdiction-specific requirements.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| FX conversion | Delegate Common Financial Mathematics using supplied Market Data observations | Missing rate errors; explicit quote direction; no implicit unity except identical currency |
| Debt amortisation | Delegate Financial Mathematics and Calendar | Irregular dates, zero rates, principal conservation |
| Liquidity and runway | Retain only unique pure numerical composition | Explicit restricted cash, dated obligations and uncertain receipts; no fabricated inputs |
| Hedge effectiveness | Candidate specialised composition; delegate pricing and statistical primitives | Explicit methodology, aligned observations, zero denominator handling; no eligibility decision |
| FX exposure and stress | Reconcile treasury_fx with market_risk | One implementation per formula; signed exposures, explicit shocks, currency consistency |
| Cash forecasting | Delegate general forecasting to Statistics | Missing observations, uncertainty, reproducible supplied assumptions |
| Regulatory ratios | Candidate parameter-driven formula only | No hardcoded thresholds or legal applicability decisions |

Treasury owns funding decisions, cash restrictions, position records, scenario selection and operational snapshots. Calculations accepts immutable numerical inputs and returns results with method/version and uncertainty; no persistence, network, clock, policy selection or posting. Accounting owns hedge recognition. Preserve existing interfaces until equivalence and consumer compatibility are demonstrated. No deletions authorised. Common and Domains frozen. Findings OVL-065, OVL-066, OVL-116, OVL-210 remain open.
