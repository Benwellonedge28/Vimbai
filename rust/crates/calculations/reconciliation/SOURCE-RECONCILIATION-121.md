# Source reconciliation 121 — Capital Valuation targeted review

Pinned commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Repository Manager context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Four implementation bodies reviewed through their test boundary; tests not executed. Overall retrieval remains 36/179.

## IRR — irr.rs (154d25dfb8753977829a244af23a3f8a54b50fad)
Negative percentage conversion omits multiplication by 100. Negative terminal residual excluded. Newton accepts small rate movement without checking residual; fallback uses 200 iterations, fixed bracket -0.9999 to 10, and returns midpoint after exhaustion as converged. NaN represents failure. Require canonical Financial Mathematics solver, signed flows, explicit numerical domain and caller budget, residual and convergence diagnostics, typed no-root/nonconvergence/ambiguous-root outcomes. Test 100 -> 90: -10%; 100 -> 120: 20%; flows -100,230,-132 have roots 10% and 20%; terminal liabilities included. Preserve compatibility until consumer migration.

## Capital budgeting — capital_budgeting.rs (dd9a6b0fdb6f3b70ea098292d9ebfc1a269329ac)
IRR proxy r+0.1*NPV/investment is not IRR. For 100 -> 120 at 10%, NPV=9.090909..., proxy=10.90909%, IRR=20%. Budget limit ignored, take(5), rank rounded NPV, unrecovered payback reported as horizon. Finance owns constraints and selection, Statistics canonical optimization, Financial Mathematics appraisal. Test budget 100 with two projects costing 60 each: cannot select both. Unrecovered payback typed absent. Distinguish total candidate investment from selected investment. No fixed project cap.

## Merger — merger.rs (fa9b217b88cc6006eac5be4487af451f1b3fa4e2)
DCF=1.1*target equity; asset=0.9*equity; comparable=equity*(1+premium); fixed weights 0.4/0.4/0.2. Offer equals comparable so ratio is zero for nonzero offer. EPS proxy equity/revenue is not earnings per share. Offer/EBITDA is not P/E. Preserve Money inputs and exact sums; invalid rate conversion must not silently become zero. Valuation owns models, Accounting owns EPS methodology, Finance/Investment own recommendations. Test offer 100, terminal receipt 121 after two years: annual IRR 10%. Require actual earnings and weighted shares for EPS, supplied model assumptions and signed cash flows. No fabricated valuations.

## Queued — queued.rs (10c4a5d53cee18077cb06dfc71431087c64b7491)
Documentation-only formula inventory, not runtime queue. ARR, WACC/CAPM, EVA, CROIC, DuPont, asset turnover listed; comments refer to ratios_statements ports. Verify canonical Common APIs and existing consumers before retirement. Correct earlier runtime-boundary uncertainty for this file only.

## Gates
OVL-048,049,058,069,073,116,149,151,204,210 remain open. No Rust changes, no repository edits, no Common/Domain/Ledger Core redesign. Source review targeted, not exhaustive. Independent numerical acceptance cases proposed, not executed Rust tests. Preserve all interfaces until equivalence and consumer migration are verified.
