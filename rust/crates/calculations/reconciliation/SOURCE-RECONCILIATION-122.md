# Source reconciliation 122 — Cost Accounting, Variance, Equity Payroll

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Inventory: 28 + 4 + 10 = 42 Rust files; 14 retrieved to EOF in this batch, selected implementation lines inspected. Overall retrieval 50/179. No implementation or finding closure.

## Cost Accounting
- equivalent_units.rs: zero equivalent units return zero cost per unit; require typed undefined and conservation of beginning plus added cost across completed units and WIP; verify FIFO treatment of beginning WIP before migration.
- activity_based.rs: raw units sum unrelated unit driver counts; require independent production quantity and dimension-compatible drivers; reconcile allocation to supplied pools.
- job_costing.rs: protect exact Money settle; invalid float conversion must not become zero. Zero contract margin undefined. Preserve consumer facade.
- labour_variance.rs: department rate/efficiency formula duplicates variance/labour.rs; canonical Variance candidate, no removal until compatibility.
- target_cost.rs and target_costing.rs: duplicate target profit/cost/reduction formulas, both use fixed 30% feasibility. Preserve exact Money path, reject lossy numeric conversion, defer feasibility to Costing; round only at explicit boundary. Example price 100 margin 20% current 90 gives target 80 and reduction 10.
- overhead_apportionment.rs: missing basis becomes zero; validate complete basis and reconcile allocations, explicit zero denominator.

## Variance
- generic.rs: price and volume bridge; preserve signed actual-minus-standard identity.
- labour.rs: individual and department formulas have opposing signs; explicit sign convention, idle hours must not double count; verify definition of paid/productive hours. Standard 10h x12, actual 12h x15: rate 36, efficiency 24, total 60.
- sales.rs: preserve price/volume and mix/quantity bridges; zero baseline must not fabricate ratios; exact amounts and explicit units.

## Equity Payroll
- eps.rs: zero weighted shares must be undefined; Accounting supplies numerator, dilution eligibility and instrument methodology. Preserve treasury-stock arithmetic candidate pending canonical API verification.
- pension.rs: zero actual return triggers fallback; distinguish missing from zero, reconcile Actuarial/Pensions/Accounting and Group Accounting before migration.
- payroll.rs: hardcoded federal/state/social security/Medicare/FUTA rates and ceilings; Taxation supplies versioned jurisdiction rules, Payroll owns decisions, exact Money sums.
- partnership.rs: buyout and goodwill compositions require explicit supplied shares, zero total share validation, Accounting recognition and Partnerships policy.

## Gates
No source deletion, no Common/Domain/Ledger Core edits. OVL-018,060,063,064,069,116,210 remain open. Tests above are proposed, not executed. Remaining 28 files in these packages require retrieval and review; full semantic review of retrieved files also outstanding. No claims of implementation readiness.
