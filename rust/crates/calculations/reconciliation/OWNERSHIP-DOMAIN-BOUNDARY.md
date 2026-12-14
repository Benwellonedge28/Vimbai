# Ownership domain boundary — revision 60

Source: rust/crates/domains/ownership/OWNERSHIP-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Complete retrieval 71,403 characters; selected passages reviewed, not source audit. Nine referenced modules: equity_payroll/src/{share_registry,partnership,partnership_changes,partnership_closure}.rs; group_accounting/src/{consolidation,consolidation_views}.rs; capital_valuation/src/{merger,corporate_events}.rs; tax/src/capital_gains.rs. Design identifies f64 monetary and ownership representations and unverified consolidation inputs.

| Capability | Disposition and acceptance |
|---|---|
| Share proportions | Common exact rational representation; three thirds sum exactly to one; zero total explicit failure; no rounded display values as authoritative inputs. |
| Dilution | Retain unique composition only; 100 existing equal-rights shares plus 25 new shares gives existing holders 4/5 collectively; distinguish voting and economic rights; terms supplied by Equity/Ownership. |
| Indirect ownership | Generic graph/matrix mathematics delegates to verified foundations; acyclic 60% times 50% = 30% economic interest along that path; do not infer control. Cycles require explicit model, cycle detection and convergence/singularity handling; no recursive unbounded traversal. |
| Partnership changes and closure | Preserve unique settlement compositions; Partnerships supplies agreed interests, liabilities and waterfall; exact allocation conservation; no ownership registry. |
| Merger and corporate events | Delegate valuation models; retain only unique numerical compositions; distinguish exchange ratio from legal transfer and accounting recognition. |
| Consolidation | Accounting supplies scope, control and verified interests; no universal percentage threshold; preserve numerical elimination and non-controlling-interest compositions only where unique. |
| Capital gains | Taxation supplies basis, eligibility, rates and rules; preserve specialised formulas only; no automatic legal determination from ownership change. |
| Monetary allocations | Common Money and Financial Mathematics; allocate 100 across thirds with explicit deterministic residual; total exactly 100; no f64 authoritative money. |

Ownership owns records and rights; Identity verifies persons; Equity and Partnerships own their financial administration; Accounting owns recognition. No duplicate ownership package. Missing verified inputs or canonical APIs block migration. Preserve historical method and precision, compatibility and consumer mapping. OVL-059,060,116,148,149,210 remain open pending equivalence. No deletion or domain changes authorised.
