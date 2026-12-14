# Individual findings reconciliation — OVL-001–030

Design-level semantic review; no source verification or closure. Original destination and acceptance retained verbatim from register.

## OVL-001 — Identity duplicate designs

- Original authority: Merge canonical domain identity specification; platform Identity authenticates operators, domain Identity owns economic parties.
- Original acceptance: One canonical domain design preserves unique requirements; no domain identity authentication engine.
- Calculations decision: Exclude identity operations; accept opaque party references only.
- Numerical/boundary acceptance: Changing a party label cannot change a numerical result.
- Status: open; source, consumer and canonical API verification pending.

## OVL-002 — Payroll and HR

- Original authority: HR owns workforce plans and leave quantities; Payroll values remuneration; Accounting recognises.
- Original acceptance: One enrolment and leave authority; monetary payroll consumes verified facts.
- Calculations decision: Delegate leave quantities to HR and remuneration to Payroll; preserve legacy payroll math until migration.
- Numerical/boundary acceptance: 12 verified hours at 15 yields 180 before supplied deductions; absent hours error.
- Status: open; source, consumer and canonical API verification pending.

## OVL-003 — Tax obligations

- Original authority: Taxation determines statutory obligations; Accounting owns recognised balances.
- Original acceptance: Reconcile statutory and posted balances with effective dates, reversals and provenance.
- Calculations decision: Tax retains supplied-band arithmetic only; statutory and recognised balances remain separate.
- Numerical/boundary acceptance: 100 at supplied 15% yields 15; no rate means error.
- Status: open; source, consumer and canonical API verification pending.

## OVL-004 — Procurement and Purchases

- Original authority: Procurement owns sourcing; Purchases orders and acquisition; Contracts agreements; Payables obligations; Inventory receipt.
- Original acceptance: One order lifecycle and explicit fulfilment contracts.
- Calculations decision: No sourcing or order lifecycle; Cost Accounting may allocate supplied acquisition costs.
- Numerical/boundary acceptance: 100 freight at weights 3:2 allocates 60 and 40.
- Status: open; source, consumer and canonical API verification pending.

## OVL-005 — Transport and Logistics

- Original authority: Transport owns carriage, fleet and trips; Logistics shipments and distribution; Maintenance condition; Assets register.
- Original acceptance: No duplicate trip or consignment authority.
- Calculations decision: No trip or shipment state; use supplied quantities and Cost Accounting allocation.
- Numerical/boundary acceptance: 100 cost over 20 compatible distance units yields 5 per unit via canonical ratio.
- Status: open; source, consumer and canonical API verification pending.

## OVL-006 — Assets inventory

- Original authority: Inventory owns stock; migrate asset inventory functionality to Inventory and canonical costing.
- Original acceptance: Asset register no longer maintains competing stock balances.
- Calculations decision: No asset or stock register; delegate stock facts to Inventory.
- Numerical/boundary acceptance: Missing quantity cannot be interpreted as zero stock.
- Status: open; source, consumer and canonical API verification pending.

## OVL-007 — Inventory valuation

- Original authority: Inventory cost layers; Costing allocation; Accounting measurement policy; canonical calculation.
- Original acceptance: Exact quantities and amounts; framework-specific methods; reject invalid stock movements.
- Calculations decision: Inventory owns cost layers, Accounting method eligibility; preserve costing algorithms pending canonical equivalence.
- Numerical/boundary acceptance: 10 units at 4 and 5 at 6 total 70; reject oversale at inventory boundary.
- Status: open; source, consumer and canonical API verification pending.

## OVL-008 — Equity and Ownership

- Original authority: Ownership legal interests; Equity capital instruments and issuance; Accounting recognition.
- Original acceptance: One ownership register and linked issuance facts.
- Calculations decision: No ownership registry; delegate generic fractions and preserve dilution math pending migration.
- Numerical/boundary acceptance: 100 existing plus 25 equal-rights units gives 80% existing fraction, not legal control.
- Status: open; source, consumer and canonical API verification pending.

## OVL-009 — Partnerships and Ownership

- Original authority: Partnerships lifecycle and allocations; Contracts agreements; Ownership interests; Accounting capital.
- Original acceptance: No competing legal ownership or recognised capital balances.
- Calculations decision: No partnership lifecycle; delegate allocation and preserve contractual numerical semantics.
- Numerical/boundary acceptance: 100 split by 3:2 yields 60 and 40; missing agreement weights error.
- Status: open; source, consumer and canonical API verification pending.

## OVL-010 — Finance investment monitoring

- Original authority: Investment owns holdings and portfolio performance; Finance decision support.
- Original acceptance: Single holdings authority; Finance consumes it.
- Calculations decision: No holdings authority; Common Financial Mathematics computes returns, Valuation prices.
- Numerical/boundary acceptance: 100 to 110 without flows gives 10%; no invented holding.
- Status: open; source, consumer and canonical API verification pending.

## OVL-011 — Treasury debt

- Original authority: Liabilities owns debt and schedules; Treasury funding and liquidity.
- Original acceptance: Debt balances reconcile to authoritative obligations.
- Calculations decision: Treasury FX retains funding gap; debt schedules use Common Financial Mathematics and Liabilities facts.
- Numerical/boundary acceptance: 100 principal plus 5 interest gives 105, not a debt register.
- Status: open; source, consumer and canonical API verification pending.

## OVL-012 — Bank reconciliation

- Original authority: Banking owns reconciliation; Accounting provides posted cash facts and adjustments.
- Original acceptance: One matching authority, explicit tolerances, complete scoped data and historical migration.
- Calculations decision: No matching or reconciliation authority; numerical difference is not evidence of reconciliation.
- Numerical/boundary acceptance: 100 minus 100 equals zero but does not prove matching completeness.
- Status: open; source, consumer and canonical API verification pending.

## OVL-013 — Debentures

- Original authority: Liabilities debt; Equity conversion; Treasury funding; Accounting classification.
- Original acceptance: Verify source before migration; no duplicate debt register.
- Calculations decision: No debenture register; instrument terms Common, valuation Common, classification Accounting.
- Numerical/boundary acceptance: Supplied principal 100 and coupon 5% gives 5 for specified annual basis.
- Status: open; source, consumer and canonical API verification pending.

## OVL-014 — Equity journal preparation

- Original authority: Equity supplies issuance facts; Accounting prepares recognition; Ledger Services resolves accounts.
- Original acceptance: No hardcoded nominal value or competing posting contract.
- Calculations decision: No journal preparation or nominal-value defaults; supplied issuance arithmetic only.
- Numerical/boundary acceptance: 10 units at 3 gives 30; absent price error.
- Status: open; source, consumer and canonical API verification pending.

## OVL-015 — Finance and Treasury

- Original authority: Finance planning and feasibility; Treasury liquidity, funding and exposure.
- Original acceptance: Distinct planning and operational funding contracts.
- Calculations decision: Treasury FX liquidity composition distinct from Finance appraisal delegated to Common.
- Numerical/boundary acceptance: 100 cash plus 40 receipts minus 180 obligations gives -40.
- Status: open; source, consumer and canonical API verification pending.

## OVL-016 — Insurance and Pensions

- Original authority: Insurance contracts and coverage; Pensions entitlements and retirement administration.
- Original acceptance: Explicit pension insurance integration without duplicate entitlement records.
- Calculations decision: Actuarial models delegated; no insurance or pension entitlement records.
- Numerical/boundary acceptance: Missing mortality assumption must not become zero mortality.
- Status: open; source, consumer and canonical API verification pending.

## OVL-017 — Finance insurance claims

- Original authority: Insurance owns claims and settlement using authoritative policy terms.
- Original acceptance: No competing claim register or unverified settlement terms.
- Calculations decision: Insurance settlement terms external; preserve any specialised settlement arithmetic until owner verified.
- Numerical/boundary acceptance: 100 covered loss minus supplied 20 deductible gives 80 under stated simple terms.
- Status: open; source, consumer and canonical API verification pending.

## OVL-018 — Pension measurement

- Original authority: Canonical pension accounting measurement; Actuarial models; Pensions facts; Accounting recognition.
- Original acceptance: Distinguish zero from absent; exact amounts; equivalent verified calculations.
- Calculations decision: Consolidate duplicate pension roll-forwards in equity_payroll and group_accounting; Common Actuarial models, Accounting measurement semantics.
- Numerical/boundary acceptance: 1000000+80000+50000+20000-60000=1090000; absent movement distinct from zero.
- Status: open; source, consumer and canonical API verification pending.

## OVL-019 — Compliance risk register

- Original authority: Risk owns risk register and methodology; Compliance obligations and assessments.
- Original acceptance: One risk register and versioned scoring policy.
- Calculations decision: Risk owns scoring methodology; Market Risk only numerical composition with supplied parameters.
- Numerical/boundary acceptance: Missing weight errors; no universal scoring thresholds.
- Status: open; source, consumer and canonical API verification pending.

## OVL-020 — Audit and Compliance

- Original authority: Compliance operational assessments; Audit independent assurance.
- Original acceptance: No fabricated compliance from empty assessments; independent evidence retained.
- Calculations decision: No compliance or audit conclusions; preserve specialised sampling pending Statistics equivalence.
- Numerical/boundary acceptance: Empty population must not imply 100% compliance.
- Status: open; source, consumer and canonical API verification pending.

## OVL-021 — Audit and Security evidence

- Original authority: Security owns access decisions; Audit assurance; Ledger Core financial integrity; shared crypto primitives.
- Original acceptance: Typed evidence provenance and independent verification; verify persistence overlap.
- Calculations decision: No access decisions, cryptography or ledger verification; numerical inputs carry supplied evidence references.
- Numerical/boundary acceptance: Arithmetic equality cannot establish evidence authenticity.
- Status: open; source, consumer and canonical API verification pending.

## OVL-022 — Sovereign treasury

- Original authority: Public Finance fiscal position; Treasury liquidity; Liabilities debt; Budgeting appropriations.
- Original acceptance: No competing sovereign debt or fiscal register.
- Calculations decision: Treasury FX gap composition only; no fiscal or sovereign debt register.
- Numerical/boundary acceptance: 100 inflows minus 130 outflows yields -30, not fiscal classification.
- Status: open; source, consumer and canonical API verification pending.

## OVL-023 — Fund accounting

- Original authority: Accounting financial fund authority; NPO donor restrictions; Public Finance statutory restrictions.
- Original acceptance: One recognised fund balance; migrate restrictions and historical transactions.
- Calculations decision: No fund balance authority; allocation delegates Common; restrictions supplied by NPO/Public Finance.
- Numerical/boundary acceptance: 100 allocation at 60:40 conserves 100; no inferred eligibility.
- Status: open; source, consumer and canonical API verification pending.

## OVL-024 — NPO budgets

- Original authority: Budgeting owns budget versions; NPO programme context.
- Original acceptance: One budget authority.
- Calculations decision: Budgeting owns versions; Variance accepts explicit baseline and actual.
- Numerical/boundary acceptance: 110 actual minus 100 baseline gives 10 without favourability label.
- Status: open; source, consumer and canonical API verification pending.

## OVL-025 — NPO assurance

- Original authority: Audit assurance; Compliance control obligations; NPO context.
- Original acceptance: No competing audit or control lifecycle.
- Calculations decision: No assurance lifecycle; generic sampling Statistics, specialist assurance residual protected.
- Numerical/boundary acceptance: Empty sample cannot yield assurance conclusion.
- Status: open; source, consumer and canonical API verification pending.

## OVL-026 — NPO projects

- Original authority: Projects owns project execution; NPO programmes and mission outcomes.
- Original acceptance: Linked programme/project identities and no duplicate project state.
- Calculations decision: No project state; Projects supplies earned-value basis and Cost Accounting settlement inputs.
- Numerical/boundary acceptance: 60+40 settlement equals 100; forecast not actual.
- Status: open; source, consumer and canonical API verification pending.

## OVL-027 — NPO volunteers

- Original authority: HR owns workforce and volunteer administration; NPO programme assignments.
- Original acceptance: Single volunteer identity and service history.
- Calculations decision: No volunteer identity or time register; HR supplies quantities.
- Numerical/boundary acceptance: Missing service hours error rather than zero.
- Status: open; source, consumer and canonical API verification pending.

## OVL-028 — NPO statements and assets

- Original authority: Accounting financial statements; Assets register; NPO mission metrics; Reporting composition.
- Original acceptance: Statements derive from recognised facts and reconcile; no fabricated balances.
- Calculations decision: No statements or asset register; numerical cross-footing residual protected pending owner review.
- Numerical/boundary acceptance: Assets 100 and liabilities 60 imply residual 40, not recognised equity.
- Status: open; source, consumer and canonical API verification pending.

## OVL-029 — Forecasting

- Original authority: Statistics models; Budgeting plans; Analytics interpretation; Finance decisions; Treasury cash forecast; Risk stress.
- Original acceptance: One model implementation per methodology; distinct scenario ownership.
- Calculations decision: Forecasting delegates Common Statistics; no competing budgeting forecast engine.
- Numerical/boundary acceptance: Same series and model version produce same forecast; missing observations explicit.
- Status: open; source, consumer and canonical API verification pending.

## OVL-030 — Automation and Workflow

- Original authority: Automation triggers; Workflow process and compensation; Runtime execution; Application orchestration.
- Original acceptance: Actual execution evidence; no simulated compensation success.
- Calculations decision: No workflow or scheduling; pure operations accept complete inputs and explicit computational budgets.
- Numerical/boundary acceptance: Repeated calls yield same result without triggering any task.
- Status: open; source, consumer and canonical API verification pending.
