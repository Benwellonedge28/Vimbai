# Source reconciliation 111 — Advisory continuation

Pinned commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`; context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. All seven reads resumed at offset 2286; blob hashes match revision 110. Contracts reached EOF; six remain partial. No tests executed.

| File | Next offset | Evidence and disposition | Acceptance gate (proposed) |
|---|---:|---|---|
| audit.rs | 4571 | calc_ratio and variance return zero for zero base; status uses abs >20; benchmark fallback. Audit owns materiality, Taxation documentation; Common ratios. | prior 0/current 10 yields undefined percentage; missing benchmark distinct from zero |
| contracts.rs | EOF | Returns recognition totals and fixed recommendations. Accounting owns recognition; preserve progress and loss estimate arithmetic separately. | incurred 40/estimated 100 = 40%; missing estimate error; no recognition claim |
| lib.rs | 4571 | Reexports 15 analysis/control functions; parity normalise casts numbers to f64. Preserve public wrappers until consumer migration. | 9007199254740993 and 9007199254740992 must remain distinguishable |
| portfolios.rs | 4571 | Fund return .08, alpha uses .05 minus benchmark, tracking error .02; fixed concentration recommendations. Investment owns decisions; Common Statistics/Financial Math. | return .08 benchmark .03 gives alpha .05, not .02; missing tracking error not fabricated |
| studies.rs | 4571 | PI ranking uses rounded PI; accept >1; optimal_portfolio simply filters accepted projects without capital constraint. Finance owns decisions; Common discounting. | PV 110/outlay 100 gives PI 1.1; no claim of optimal portfolio without constraints |
| substantive_testing.rs | 4571 | Count ratio projection, rounds to 2, qualification at threshold/10, reports requested sample size; recommendations based on >3 exceptions. Preserve exact Money; Audit owns sample selection/conclusion. | 5 items/4 sampled, total 100 gives 125 under count method; reject requested sample > population; no audit opinion |
| treasury.rs | 4571 | Fixed 80% efficiency and account count recommendations; unknown operator falls back to >; zero threshold yields zero headroom percentage. Treasury/Contracts own policy. | unsupported operator rejected; zero threshold percentage undefined; no cash transfer |

## Public interfaces observed in lib.rs

analyze_analytical_procedures, analyze_transfer_pricing, evaluate_controls, analyze_construction_contracts, analyze_fund_management, analyze_interest_rate_risk, analyze_investment_portfolio, analyze_events_after_reporting, analyze_household, analyze_profitability_index, analyze_related_parties, analyze_share_options, analyze_cash_pooling, analyze_debt_covenants, analyze_director_emoluments. Also substantive_testing::evaluate and helpers observed in revision 110. Reexport inventory is not a complete symbol inventory.

## Status

One of 179 Rust files has been retrieved through EOF across revisions 110–111; six partial. No package fully reconciled; no finding closed. Next resume six files at offset 4571. No Common, Domains, Ledger Core or repository modifications.
