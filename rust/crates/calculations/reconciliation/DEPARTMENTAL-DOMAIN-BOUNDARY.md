# Departmental domain boundary — revision 46

Source: rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval: 137894 characters; selected ownership passages reviewed. Design comparison only.

Evidence: Budgeting owns budget definitions, approved amounts, forecasts and variance calculations; Costing owns cost allocation rules and calculations (DPT-029); Analytics owns reusable benchmarking calculations; Finance and Costing retain authoritative financial calculations. DPT-060 requires equivalent measurement bases. Historical findings include budget variance against revenue and missing variance defaulting to zero.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Revenue/expenditure variance | Budgeting semantics; existing specialised variance kernels conditional on uniqueness | actual 120, budget 100: difference 20; favourable interpretation differs for revenue and expense; caller supplies convention |
| Missing budget | Explicit unavailable result | missing budget never becomes zero; genuine zero budget permits absolute difference but percentage undefined |
| Measurement basis | Caller supplies comparable currency, unit, period, scope and basis | reject incompatible inputs; no implicit FX or period conversion |
| Allocation | Common arithmetic, Costing policy | allocated amounts plus explicit residual equal source; zero total weight handled explicitly |
| Benchmark | Analytics semantics, Statistics algorithms | missing observations and weights explicit; no fabricated peer group |
| Department hierarchy | Departmental | no traversal, membership or organisational policy in numerical kernel; caller supplies non-overlapping population |
| Interdepartmental transfers | Accounting and Ledger Core | no posting or elimination policy; avoid double-counting supplied transfer populations |
| Performance composition | Existing performance_measures only if unique | reproducible output for same inputs and method; no fixed KPI thresholds |

No new package authorised. Preserve existing interfaces until canonical APIs and equivalence tests exist. Reconcile with Budgeting, Costing and Analytics boundary documents. OVL-063, OVL-064, OVL-073, OVL-116 and OVL-210 remain open; no finding closed. No changes to Common, Domains or Ledger Core.
