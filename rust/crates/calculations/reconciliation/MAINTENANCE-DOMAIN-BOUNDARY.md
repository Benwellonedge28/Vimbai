# Maintenance domain boundary — Revision 56

Source: `rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Full continuation retrieval: 120,877 characters; selected ownership passages reviewed, not a source implementation audit.

Sections 26, 28.1 and 77 assign operational reliability definitions and application to Maintenance, shared mathematics to approved calculation/statistics components, and reusable models to Common Actuarial and Statistics. No new Maintenance calculation package is justified.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| MTBF and MTTR | Maintenance supplies observation and repair definitions; Common Statistics supplies reusable means | Explicit exposure and failure counts; zero failures gives undefined empirical MTBF, not perfect reliability; censored observations identified |
| Inherent availability | Pure ratio delegates to Common; Maintenance supplies model assumptions | 1000 h / (1000 h + 10 h) = 99.00990099%; reject negative durations and zero denominator; distinguish achieved and operational availability |
| Failure-time distributions and reliability blocks | Statistics/Actuarial own reusable models; Maintenance owns equipment topology and applicability | Independent series reliability 0.9 × 0.8 = 0.72; correlated failures require explicit joint model; no implicit independence |
| Condition and remaining useful life | Units and Statistics provide conversions and estimates; Maintenance owns condition evidence | Preserve dimensions, censoring, uncertainty and observation windows; no invented sensor values |
| Maintenance due dates | Calendar owns reusable date arithmetic; Maintenance owns strategy and triggers | Explicit calendar, time zone, meter units and schedule inputs; no clock reads |
| Maintenance costs | Costing owns allocation policy; cost_accounting retains unique pure formulas | Allocated amounts conserve original cost, including rounding residuals; no work-order persistence |
| Lifecycle economics | Financial Math owns discounting and NPV; Valuation owns measurement models; Assets/Accounting own depreciation treatment | Explicit cash-flow timing, rates, currency and scenarios; zero rate valid; no replacement decision |
| Maintenance optimisation | Statistics owns reusable solver; Maintenance supplies objectives and constraints | Explicit infeasibility, convergence and uncertainty; no dispatch or scheduling side effects |

## Migration and verification
No duplicate statistical, actuarial, financial or scheduling engine. Exact Money for authoritative monetary results; approximate reliability estimates labelled with assumptions and uncertainty. Preserve existing consumers and formulas until differential and property tests demonstrate equivalence. Missing canonical APIs block migration; no fallback engine. Maintenance records, approvals, work orders, equipment state and return-to-service decisions remain outside Calculations. Open findings OVL-116 and OVL-210; no closure. Common, Domains and Ledger Core unchanged.
