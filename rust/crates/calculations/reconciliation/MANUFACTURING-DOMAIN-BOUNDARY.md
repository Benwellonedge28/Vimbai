# Manufacturing domain boundary — revision 57

Source: rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md at pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Complete continuation retrieval: 90,584 characters; selected ownership passages reviewed, not a source implementation audit.

The design states settlement calculations are delegated to vimbai_cost_accounting, and costing algorithms remain outside Manufacturing. Manufacturing owns production metric definitions and evidence; generic optimisation is shared. Costing owns WIP cost determination, Accounting recognition, Inventory physical balances.

| Capability | Disposition and acceptance |
|---|---|
| Equivalent units | Preserve existing cost_accounting authority; weighted average example 800 completed + 200 at 50% conversion = 900 conversion units; material completion separately supplied; FIFO opening WIP work distinct. |
| Job settlement | Preserve settle and JobSettlement compatibility; inputs explicit; opening WIP + eligible additions = transferred costs + closing WIP + separately identified adjustments. |
| Overhead absorption | Retain unique costing composition; supplied capacity basis, zero denominator explicit; no automatic eligibility decisions. |
| Joint products | Costing selects allocation basis; pure allocation conserves total, e.g. 100 at weights 3:2 yields 60 and 40; residual deterministic. |
| Material/labour variance | Preserve existing authoritative formulas; 10 units at actual 12 versus standard 10 gives 20 price difference under actual-minus-standard convention; sign interpretation external. |
| Yield and loss | Manufacturing supplies population and stage definitions; generic ratio delegated; 90 good out of 100 gives 90%; zero denominator undefined; rework not counted twice. |
| Planning and optimisation | Common Statistics generic solver; Manufacturing supplies objectives and constraints; no MRP, scheduling or dispatch inside Calculations. |
| Lifecycle and target costs | Delegate generic discounting to Financial Mathematics; retain unique cost compositions only; no valuation or policy duplication. |

Physical quantities use Common Units; exact Money for authoritative costs; six-decimal wire precision is not an internal ceiling. Reject incompatible units, invalid completion fractions, missing inputs and unsupported methods. Preserve method versions and explicit rounding. No persistence, ledger posting, production records or approvals in pure calculations. No separate Manufacturing package justified. OVL-063,064,079,116,210 remain open. Canonical API availability, consumer mapping, regression and equivalence tests required before migration; no deletion or domain changes authorised.
