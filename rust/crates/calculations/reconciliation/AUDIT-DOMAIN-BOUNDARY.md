# Audit domain boundary — revision 38

Evidence: domains/audit/AUDIT-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Complete paginated retrieval returned 138,952 characters; selected ownership passages reviewed, not source code. Sections 3.1 and 22 document sampling defects and assign general distributions, quantiles, confidence intervals and random sampling to Statistics. Audit owns objectives, methodology selection, tolerable error, evidence evaluation and conclusions.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| Distribution, quantile, confidence interval | Delegate to Statistics | Reference vectors including extreme confidence levels; reject invalid probabilities |
| Attribute sampling | Audit owns methodology; retain only unique pure formula after equivalence review | Exact binomial/hypergeometric cases; expected and tolerable deviation explicit |
| Monetary-unit sampling | Conditional specialised formula, no competing engine | Independently validated methodology; zero/negative population values explicitly handled |
| Stratified allocation | Delegate generic allocation; specialised composition conditional | Integer allocations sum to requested size and do not exceed stratum capacity |
| Materiality | Audit selects benchmark and policy; pure arithmetic delegates to Common | No default percentage; exact Money and explicit rounding |
| Audit conclusions and evidence | Outside Calculations | No verdict, evidence storage or engagement state in pure API |
| Reperformance | Consume canonical algorithms with explicit versioned inputs | Reproducible output, independent reference vectors, no silent truncation |

Sampling inputs must identify complete population or sufficient validated numerical summary, methodology version, explicit confidence and error parameters, and deterministic seed where applicable. Reject unsupported methods rather than substitute approximations. Audit owns population reconciliation and selection evidence; Calculations cannot claim completeness of external records. No database, network, clock or mutable engagement state. Historical incorrect results remain identifiable; migration requires consumer parity and independent verification. No source inspection or deletion authorised. OVL-075 and OVL-076 remain open; all 300 findings preserved.
