# Final treatment and assurance path crosswalk 100

Proposed allocation, not a final file tree. Retain legacy modules until compatibility is demonstrated. A path may be a thin adapter or a policy definition, not a new engine.

| Original path family | Accounting target responsibility | Excluded or delegated |
|---|---|---|
| payroll_accounting/* | engine/treatment: remuneration, benefits, liability, settlement | Payroll facts and statutory calculations |
| equity/* | engine/treatment and statements: capital, distributions, reserves | Ownership registry, securities operations |
| fund_accounting/*, public_sector/* | perspectives/fund and treatment: grants, restrictions, appropriations | Budgeting and operational fund administration |
| consolidation/* | perspectives/consolidation: scope, alignment, eliminations, acquisition, NCI | Ledger Services matching, Common valuation and math |
| specialised/leases/* | treatment: recognition, modification, disclosure | Discounting and contract primitives |
| specialised/financial_instruments/* | treatment: classification, impairment, derecognition | Common instruments and valuation, Risk models |
| specialised/provisions/* | treatment: obligation, uncertainty, settlement | Generic probability and discounting |
| specialised/borrowing_costs/* | treatment: capitalisation eligibility and attribution | Financial math |
| specialised/employee_benefits/* | treatment: benefit obligation and expense | Payroll/Pensions facts, Common actuarial methods |
| specialised/agriculture/* | treatment: biological assets and produce | Operational facts and valuation |
| specialised/hyperinflation/* | treatment and statements: restatement policy | Market indices and numerical primitives |
| opening_balances/*, migration/* | compatibility/migration and execution: mapping, cutover, receipt resolution | Adapter persistence, Ledger Core integrity |
| suspense/*, corrections/* | engine/treatment and posting_intent: investigation outcome, correction lineage | Ledger Services matching, Core reversal validation |
| queries/* | api/queries: financial filters and interpretation | Authoritative retrieval and pagination services |
| progress/*, measures/* | statements and temporal: completeness, typed measure definitions | Generic analytics and runtime scheduling |
| governance/* | policy: business approval requirements, evidence and restrictions | Identity, RBAC, ABAC, workflow execution |
| reliability/* | execution/outcome_resolution and recovery: uncertain operation handling | Storage recovery, consensus, sync, runtime retry execution |
| extensions/* | extensions: registry, validation, compatibility | No consumer allowlist or integrity bypass |
| assets/*, contracts/* | Accounting-specific versioned definitions | No second canonical event, Money or receipt schema |
| tests/*, benches/*, examples/* | Accounting-specific verification and illustrative consumers | No claim of executed tests or supported throughput |

## Next gate
Merge original master with all amendments; enumerate individual paths and function dispositions, check Rust module filename collisions (foo.rs versus foo/mod.rs), verify callers and declared dependency contracts. Require approved migration, executable tests and adapter conformance before retiring any legacy path. No new regression count claimed.
