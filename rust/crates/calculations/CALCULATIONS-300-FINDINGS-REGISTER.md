## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 7 — controlling evidence update
Financial Mathematics explicitly requires consolidation of existing Capital Valuation and Finance mathematics. TVM, IRR and generic discounting must delegate; no independent implementation is approved. See `reconciliation/FINANCIAL-MATHEMATICS-OWNERSHIP.md` for path-level dispositions, evidence limits and migration gates. OVL-048/049/058/069/116 remain open for implementation verification. Common remains unchanged.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

# Calculations — 300 findings screening register

Source: MASTER-ARCHITECTURAL-RECONCILIATION-26.md. Exact rewrite-key screening only; indirect semantic review remains pending. Original destinations and acceptance criteria retained. No finding is closed. Revision 2 applies the pure-calculation gate to every finding; this is a provisional design disposition, not semantic or implementation certification.

## OVL-001 — Identity duplicate designs

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `identity`, `platform/identity`.
- Original destination: Merge canonical domain identity specification; platform Identity authenticates operators, domain Identity owns economic parties.
- Original acceptance: One canonical domain design preserves unique requirements; no domain identity authentication engine.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-002 — Payroll and HR

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `payroll`, `human_resources`, `accounting`.
- Original destination: HR owns workforce plans and leave quantities; Payroll values remuneration; Accounting recognises.
- Original acceptance: One enrolment and leave authority; monetary payroll consumes verified facts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-003 — Tax obligations

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `taxation`.
- Original destination: Taxation determines statutory obligations; Accounting owns recognised balances.
- Original acceptance: Reconcile statutory and posted balances with effective dates, reversals and provenance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-004 — Procurement and Purchases

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `procurement`, `purchases`, `logistics`, `contracts`, `payables`, `inventory`.
- Original destination: Procurement owns sourcing; Purchases orders and acquisition; Contracts agreements; Payables obligations; Inventory receipt.
- Original acceptance: One order lifecycle and explicit fulfilment contracts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-005 — Transport and Logistics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `transport`, `logistics`, `maintenance`, `assets`.
- Original destination: Transport owns carriage, fleet and trips; Logistics shipments and distribution; Maintenance condition; Assets register.
- Original acceptance: No duplicate trip or consignment authority.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-006 — Assets inventory

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `inventory`, `costing`.
- Original destination: Inventory owns stock; migrate asset inventory functionality to Inventory and canonical costing.
- Original acceptance: Asset register no longer maintains competing stock balances.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-007 — Inventory valuation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `inventory`, `costing`, `accounting`.
- Original destination: Inventory cost layers; Costing allocation; Accounting measurement policy; canonical calculation.
- Original acceptance: Exact quantities and amounts; framework-specific methods; reject invalid stock movements.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-008 — Equity and Ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `equity`, `ownership`, `accounting`.
- Original destination: Ownership legal interests; Equity capital instruments and issuance; Accounting recognition.
- Original acceptance: One ownership register and linked issuance facts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-009 — Partnerships and Ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `partnerships`, `contracts`, `ownership`, `accounting`.
- Original destination: Partnerships lifecycle and allocations; Contracts agreements; Ownership interests; Accounting capital.
- Original acceptance: No competing legal ownership or recognised capital balances.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-010 — Finance investment monitoring

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `finance`, `investment`.
- Original destination: Investment owns holdings and portfolio performance; Finance decision support.
- Original acceptance: Single holdings authority; Finance consumes it.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-011 — Treasury debt

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `treasury`, `liabilities`.
- Original destination: Liabilities owns debt and schedules; Treasury funding and liquidity.
- Original acceptance: Debt balances reconcile to authoritative obligations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-012 — Bank reconciliation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `banking`, `accounting`.
- Original destination: Banking owns reconciliation; Accounting provides posted cash facts and adjustments.
- Original acceptance: One matching authority, explicit tolerances, complete scoped data and historical migration.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-013 — Debentures

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `equity`, `liabilities`, `treasury`, `accounting`.
- Original destination: Liabilities debt; Equity conversion; Treasury funding; Accounting classification.
- Original acceptance: Verify source before migration; no duplicate debt register.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-014 — Equity journal preparation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `equity`, `accounting`, `kernel/ledger-services`.
- Original destination: Equity supplies issuance facts; Accounting prepares recognition; Ledger Services resolves accounts.
- Original acceptance: No hardcoded nominal value or competing posting contract.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-015 — Finance and Treasury

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `finance`, `treasury`.
- Original destination: Finance planning and feasibility; Treasury liquidity, funding and exposure.
- Original acceptance: Distinct planning and operational funding contracts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-016 — Insurance and Pensions

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `insurance`, `pensions`.
- Original destination: Insurance contracts and coverage; Pensions entitlements and retirement administration.
- Original acceptance: Explicit pension insurance integration without duplicate entitlement records.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-017 — Finance insurance claims

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `finance`, `insurance`.
- Original destination: Insurance owns claims and settlement using authoritative policy terms.
- Original acceptance: No competing claim register or unverified settlement terms.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-018 — Pension measurement

- Screening: Direct Calculations rewrite
- Original rewrite keys: `pensions`, `accounting`, `common/actuarial`, `calculations/equity_payroll`, `calculations/group_accounting`.
- Original destination: Canonical pension accounting measurement; Actuarial models; Pensions facts; Accounting recognition.
- Original acceptance: Distinguish zero from absent; exact amounts; equivalent verified calculations.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-019 — Compliance risk register

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `compliance`, `risk`.
- Original destination: Risk owns risk register and methodology; Compliance obligations and assessments.
- Original acceptance: One risk register and versioned scoring policy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-020 — Audit and Compliance

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `audit`, `compliance`.
- Original destination: Compliance operational assessments; Audit independent assurance.
- Original acceptance: No fabricated compliance from empty assessments; independent evidence retained.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-021 — Audit and Security evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `audit`, `security`, `kernel/ledger-core`.
- Original destination: Security owns access decisions; Audit assurance; Ledger Core financial integrity; shared crypto primitives.
- Original acceptance: Typed evidence provenance and independent verification; verify persistence overlap.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-022 — Sovereign treasury

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `treasury`, `public_finance`, `liabilities`, `budgeting`.
- Original destination: Public Finance fiscal position; Treasury liquidity; Liabilities debt; Budgeting appropriations.
- Original acceptance: No competing sovereign debt or fiscal register.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-023 — Fund accounting

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `npo`, `public_finance`.
- Original destination: Accounting financial fund authority; NPO donor restrictions; Public Finance statutory restrictions.
- Original acceptance: One recognised fund balance; migrate restrictions and historical transactions.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-024 — NPO budgets

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `npo`, `budgeting`.
- Original destination: Budgeting owns budget versions; NPO programme context.
- Original acceptance: One budget authority.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-025 — NPO assurance

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `npo`, `audit`, `compliance`.
- Original destination: Audit assurance; Compliance control obligations; NPO context.
- Original acceptance: No competing audit or control lifecycle.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-026 — NPO projects

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `npo`, `projects`.
- Original destination: Projects owns project execution; NPO programmes and mission outcomes.
- Original acceptance: Linked programme/project identities and no duplicate project state.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-027 — NPO volunteers

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `npo`, `human_resources`.
- Original destination: HR owns workforce and volunteer administration; NPO programme assignments.
- Original acceptance: Single volunteer identity and service history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-028 — NPO statements and assets

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `npo`, `assets`, `accounting`, `reporting`.
- Original destination: Accounting financial statements; Assets register; NPO mission metrics; Reporting composition.
- Original acceptance: Statements derive from recognised facts and reconcile; no fabricated balances.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-029 — Forecasting

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `analytics`, `finance`, `budgeting`, `treasury`, `risk`, `common/statistics`.
- Original destination: Statistics models; Budgeting plans; Analytics interpretation; Finance decisions; Treasury cash forecast; Risk stress.
- Original acceptance: One model implementation per methodology; distinct scenario ownership.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-030 — Automation and Workflow

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `automation`, `workflow`, `platform/events`, `runtime`.
- Original destination: Automation triggers; Workflow process and compensation; Runtime execution; Application orchestration.
- Original acceptance: Actual execution evidence; no simulated compensation success.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-031 — Budget profit and loss

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `budgeting`, `accounting`, `analytics`, `taxation`.
- Original destination: Accounting actuals; Budgeting forecasts; Analytics variance; Taxation tax policy.
- Original acceptance: Actuals and forecasts clearly separated; applicable tax assumptions explicit.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-032 — Discounts and pricing

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `catalogue`, `sales`, `invoicing`, `costing`.
- Original destination: Catalogue offers and promotions; Sales negotiated price; Invoicing application; Costing feasibility.
- Original acceptance: One promotion policy with exact invoice application.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-033 — Common and domain Contracts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `contracts`, `common/contracts`.
- Original destination: Common typed contract primitives; domain Contracts lifecycle.
- Original acceptance: No lifecycle persistence in Common.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-034 — Departmental accounting

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `departmental`, `costing`, `accounting`.
- Original destination: Departmental hierarchy; Costing allocation; Accounting recognition.
- Original acceptance: One hierarchy and one allocation authority.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-035 — Department allocation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `departmental`, `costing`, `accounting`, `budgeting`.
- Original destination: Costing canonical allocation; Departmental supplies drivers; Accounting recognises.
- Original acceptance: Conserve totals, validate drivers, prevent duplicate allocation and require commitment evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-036 — Backup placeholder

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `data`, `adapters`, `infrastructure`, `runtime`.
- Original destination: Data policy and catalogue; adapters actual snapshots; infrastructure archive; Runtime execution.
- Original acceptance: Restore verified bytes and financial integrity; no metadata-only success.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-037 — ETL placeholder

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `data`, `automation`, `workflow`, `runtime`.
- Original destination: Data transformation and lineage; Runtime execution; Workflow approvals; Automation triggers.
- Original acceptance: Completion requires actual processed records and execution evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-038 — Benchmark percentile

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `analytics`, `common/statistics`.
- Original destination: Statistics canonical percentile; Analytics interpretation.
- Original acceptance: Bounded valid percentiles and documented ranking semantics.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-039 — Environmental financial boundaries

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `environmental`, `assets`, `liabilities`, `accounting`.
- Original destination: Environmental operational facts; Assets recognised assets; Liabilities obligations; Accounting recognition.
- Original acceptance: No competing recognised balances.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-040 — Bad debts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `receivables`, `accounting`, `kernel/ledger-core`.
- Original destination: Receivables operational writeoff; Accounting recognition; Ledger Core validation.
- Original acceptance: Operation identity not debtor/day; verified writeoff and recovery commitment.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-041 — Doubtful debts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `receivables`, `risk`, `accounting`.
- Original destination: Receivables exposures; Risk assessment; Accounting allowance.
- Original acceptance: Versioned assumptions, explicit grade transitions and reconciled allowance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-042 — Billing and entitlements

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `invoicing`, `catalogue`, `platform/monetization`, `receivables`.
- Original destination: Catalogue customer offerings; Invoicing billing; Monetization platform entitlements.
- Original acceptance: Separate customer subscriptions from platform subscriptions; actual plan terms used.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-043 — POS commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `payments`, `sales`, `inventory`, `receivables`, `taxation`, `accounting`, `application`.
- Original destination: Payments evidence; Application orchestrates Sales, Inventory, Receivables, Taxation, Accounting.
- Original acceptance: No success without verified financial commitment; no custody or direct money transfer.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-044 — Multimodal and Documents

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `multimodal`, `platform/documents`, `data`.
- Original destination: Multimodal recognition candidates; Documents lifecycle; Data migration.
- Original acceptance: One document lifecycle with traceable recognition evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-045 — Multimodal and Intelligence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `multimodal`, `platform/intelligence`, `runtime`.
- Original destination: Multimodal extraction; Intelligence reasoning; Runtime execution.
- Original acceptance: Actual recognition and provenance; no fabricated confidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-046 — Trade boundaries

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `trade`, `sales`, `purchases`, `procurement`, `logistics`, `taxation`.
- Original destination: Trade customs, origin and import/export; existing order authorities retained.
- Original acceptance: No duplicate order or shipment authority.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-047 — Trade finance

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `finance`, `trade`, `risk`.
- Original destination: Finance instruments; Trade commercial evidence; Risk assessment.
- Original acceptance: Versioned terms and risk methodology; no status-only settlement.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-048 — Time value and DCF

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/financial_math`, `common/valuation`, `finance`, `calculations/capital_valuation`.
- Original destination: Financial Math canonical time value; Valuation methods; Finance decisions.
- Original acceptance: Exact monetary boundaries, explicit compounding and terminal value assumptions.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-049 — IRR

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/financial_math`, `finance`, `calculations/capital_valuation`.
- Original destination: Financial Math canonical solver.
- Original acceptance: Multiple roots, no-solution, irregular dates and negative rates correctly represented.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-050 — Option valuation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/valuation`, `common/statistics`, `common/market_data`, `treasury`, `risk`, `calculations/treasury_fx`, `calculations/market_risk`.
- Original destination: Valuation pricing; Statistics probability; Market Data observations; Risk exposure.
- Original acceptance: Canonical pricing and Greeks with verified formulas and units.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-051 — Normal distribution

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/statistics`, `common/valuation`, `calculations/market_risk`.
- Original destination: Statistics owns reusable probability primitives; Valuation pricing consumes.
- Original acceptance: Preserve intentional reuse; no second production normal CDF.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-052 — FX and currency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/currency`, `common/market_data`, `accounting`, `treasury`, `risk`.
- Original destination: Currency identity and conversion; Market Data rates; Accounting IAS 21 policy.
- Original acceptance: Historical and fair-value dates distinguished; provenance retained.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-053 — Calendar

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/calendar`, `accounting`, `runtime`.
- Original destination: Calendar canonical civil and business dates; Runtime clock; Accounting periods.
- Original acceptance: Reject invalid dates; version holidays and recurrence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-054 — Standards and jurisdiction

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/standards`, `common/jurisdiction`, `common/classification`.
- Original destination: Standards editions; Jurisdiction legal authority; Classification schemes.
- Original acceptance: Versioned semantic references without duplicate registries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-055 — Commodities and units

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/commodities`, `common/units`, `catalogue`, `inventory`, `costing`.
- Original destination: Commodities reference identity; Units quantities; Catalogue commercial products.
- Original acceptance: Precise quantities and linked product identities.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-056 — Economic events

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/economic_events`, `platform/events`, `kernel/ledger-core`, `accounting`.
- Original destination: Common occurrence representation; domain lifecycle; Events delivery; Ledger Core financial integrity.
- Original acceptance: Separate event occurrence, delivery and financial commitment.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-057 — Internationalisation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/internationalisation`, `common/currency`, `common/calendar`.
- Original destination: Internationalisation presentation; Currency and Calendar semantic values.
- Original acceptance: Locale changes never alter authoritative values.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-058 — Common and Calculations

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common`, `calculations/*`.
- Original destination: Common reusable primitives; Calculations specialised models; domains operational administration.
- Original acceptance: Inventory functions and consumers; migrate with equivalence and correctness tests; no invented existing crate.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-059 — Consolidation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `ownership`, `reporting`, `calculations/group_accounting`, `calculations/ratios_statements`.
- Original destination: Group Accounting canonical consolidation; Accounting control and recognition; Ownership legal facts.
- Original acceptance: No fabricated parent/subsidiary facts; reconcile elimination and consolidation.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-060 — Partnership calculations

- Screening: Direct Calculations rewrite
- Original rewrite keys: `partnerships`, `accounting`, `calculations/equity_payroll`, `calculations/group_accounting`.
- Original destination: Complementary calculations; Partnerships lifecycle; Accounting recognition.
- Original acceptance: Preserve distinct buyout and profit allocation semantics.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-061 — Group tax

- Screening: Direct Calculations rewrite
- Original rewrite keys: `taxation`, `reporting`, `calculations/tax`, `calculations/tax_reporting`.
- Original destination: Taxation determines group tax; Tax Reporting presents.
- Original acceptance: One tax determination with jurisdiction and effective dates.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-062 — Tax risk

- Screening: Direct Calculations rewrite
- Original rewrite keys: `taxation`, `risk`, `reporting`, `common/statistics`, `calculations/tax`, `calculations/tax_reporting`.
- Original destination: Taxation exposure; Risk assessment; Statistics probability; Reporting presentation.
- Original acceptance: One exposure assessment; explicit mitigation and jurisdiction.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-063 — Labour variance

- Screening: Direct Calculations rewrite
- Original rewrite keys: `costing`, `human_resources`, `payroll`, `manufacturing`, `calculations/cost_accounting`, `calculations/variance`.
- Original destination: Variance canonical calculation; HR time; Payroll remuneration; Manufacturing output.
- Original acceptance: Explicit sign convention and output-scaled standards; reconcile components.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-064 — Target costing

- Screening: Direct Calculations rewrite
- Original rewrite keys: `costing`, `calculations/cost_accounting`.
- Original destination: Cost Accounting canonical target cost; Costing policy.
- Original acceptance: Exact amounts and evidence-based feasibility.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-065 — Foreign operation translation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `treasury`, `calculations/treasury_fx`, `calculations/group_accounting`.
- Original destination: Accounting IAS 21 policy; Group Accounting foreign operation translation; Treasury exposure.
- Original acceptance: Distinguish remeasurement from translation; complete CTA reconciliation.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-066 — Fixed FX table

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/market_data`, `common/currency`, `calculations/performance_measures`.
- Original destination: Market Data versioned observations; Currency conversion.
- Original acceptance: Unavailable rate explicitly reported; no fabricated historical rate.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-067 — Forecast model

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `budgeting`, `common/statistics`.
- Original destination: Statistics model and diagnostics; Budgeting scenarios.
- Original acceptance: Explicit model parameters and uncertainty; reproducible forecast.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-068 — Cash forecast

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`.
- Original destination: Treasury forecast; Calendar recurrence; Financial Math/Statistics.
- Original acceptance: All supported recurrences included; runway reflects net cash flows.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-069 — Legacy compatibility

- Screening: Direct Calculations rewrite
- Original rewrite keys: `calculations/*`, `common`, `accounting`.
- Original destination: Preserve valid contracts, not fabricated data or incorrect math; version corrections.
- Original acceptance: Compatibility fixtures and correction evidence; no silent historical rewrite.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-070 — Lease accounting

- Screening: Direct Calculations rewrite
- Original rewrite keys: `contracts`, `liabilities`, `assets`, `accounting`, `calculations/ifrs`, `common/financial_math`.
- Original destination: Contracts terms; Liabilities schedule; Assets ROU; Accounting IFRS measurement.
- Original acceptance: Actual amortisation and payment reconciliation; no placeholder balances.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-071 — Interim reporting

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `reporting`, `calculations/ifrs`, `calculations/ratios_statements`.
- Original destination: Accounting actual period facts; Reporting composition; IFRS rules.
- Original acceptance: Any period from actual records; no fabricated comparatives or fixed tax assumptions.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-072 — Segment reporting

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `departmental`, `reporting`, `costing`, `calculations/ifrs`, `calculations/ratios_statements`.
- Original destination: Accounting segment determination; Departmental hierarchy; Reporting disclosures.
- Original acceptance: Versioned IFRS thresholds, zero denominator handling and coverage checks.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-073 — Financial ratios

- Screening: Direct Calculations rewrite
- Original rewrite keys: `analytics`, `reporting`, `calculations/ratios_statements`.
- Original destination: Canonical ratio math; Analytics interpretation.
- Original acceptance: Missing, undefined and estimated values distinguished; no fabricated EBIT or market cap.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-074 — XBRL

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/standards`, `reporting`, `accounting`, `taxation`, `calculations/reporting`, `calculations/tax_reporting`.
- Original destination: Standards taxonomy; Reporting composition; Accounting and Taxation facts.
- Original acceptance: Preserve reuse; validate taxonomy, context, duplicates, signs and reconciliation.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-075 — Advisory audit

- Screening: Direct Calculations rewrite
- Original rewrite keys: `audit`, `taxation`, `calculations/advisory`, `calculations/ratios_statements`.
- Original destination: Taxation determination; Audit independent examination; canonical ratios.
- Original acceptance: Correct ratio semantics and materiality evidence.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-076 — Assurance evidence

- Screening: Direct Calculations rewrite
- Original rewrite keys: `audit`, `calculations/assurance`.
- Original destination: Audit engagement; Assurance evidence calculations.
- Original acceptance: Reliability, relevance, completeness and independence explicitly evaluated.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-077 — Credit risk and impairment

- Screening: Direct Calculations rewrite
- Original rewrite keys: `risk`, `receivables`, `accounting`, `calculations/market_risk`, `common/statistics`.
- Original destination: Risk PD/LGD/EAD; Accounting IFRS 9 measurement; Receivables exposures.
- Original acceptance: Versioned scenarios and horizons; distinguish risk from recognised impairment.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-078 — R&D tax credit

- Screening: Direct Calculations rewrite
- Original rewrite keys: `taxation`, `reporting`, `calculations/tax_reporting`.
- Original destination: Taxation statutory eligibility and determination; Tax Reporting presentation.
- Original acceptance: Effective jurisdiction and legislation; not confused with credit risk.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-079 — Inventory costing methods

- Screening: Direct Calculations rewrite
- Original rewrite keys: `inventory`, `assets`, `accounting`, `costing`, `common/units`, `calculations/performance_measures`.
- Original destination: Inventory cost layers; Units quantities; Accounting framework policy; canonical calculation.
- Original acceptance: Fractional quantities, exact money and framework-permitted methods.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-080 — Net realisable value

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/valuation`, `costing`, `accounting`, `inventory`, `calculations/performance_measures`.
- Original destination: Valuation arithmetic; Costing costs; Accounting write-down policy.
- Original acceptance: Reject malformed amounts; exact output and documented measurement.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-081 — Account classification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `accounting`, `common/classification`.
- Original destination: Accounting and Classification define semantics; Ledger Services resolves accounts.
- Original acceptance: Unknown classification rejected; journal suggestions not independent recognition.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-082 — Ledger precision

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `common`.
- Original destination: Exact Money authoritative; legacy conversion only at explicit compatibility boundary.
- Original acceptance: No float or arbitrary precision cap in authoritative validation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-083 — Accounting record authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters`, `application`.
- Original destination: Accounting recognition and journal preparation; one controlled writer; Ledger Core invariants.
- Original acceptance: Balanced statements including period profit; all writers enforce invariants and idempotency.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-084 — Misplaced ledger analytics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `kernel/ledger-services`, `analytics`, `payables`, `receivables`, `reporting`.
- Original destination: Move analytics to domains; Ledger Services inspection; Ledger Core exact validation.
- Original acceptance: No defective analytical validator used for commitment; correct metrics.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-085 — Ageing duplication

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `accounting`, `payables`, `receivables`.
- Original destination: Canonical exclusive ageing rules; configurable reporting bands.
- Original acceptance: No overlapping buckets; reconcile total overdue amounts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-086 — Integrity checks

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `audit`.
- Original destination: Ledger Services verifies authoritative snapshots using Ledger Core; external tolerance separate.
- Original acceptance: Exact financial integrity; provenance and snapshot evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-087 — Financial lifecycle

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `workflow`, `security`, `platform/identity`, `accounting`, `application`.
- Original destination: Workflow approvals; Identity principal; Security delegation; writer commitment proof.
- Original acceptance: Posted status requires actual commitment; authenticated actor and delegation evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-088 — SHA-256 paths

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `kernel/ledger-core`, `security`, `platform/identity`.
- Original destination: Shared reviewed cryptographic primitive; Ledger Core canonical financial hashing.
- Original acceptance: One production primitive policy; independent verification permitted.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-089 — Hash-chain trust

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `kernel/ledger-services`, `security`, `adapters`.
- Original destination: Ledger Core chain rules; database atomic advancement; Security protected checkpoints.
- Original acceptance: Authenticated checkpoints, versioned encoding and recovery evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-090 — Reversal interfaces

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `adapters`.
- Original destination: Exact reversal canonical; database enforces uniqueness.
- Original acceptance: Repeated accounts handled; concurrent duplicate reversal rejected.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-091 — Account resolution

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `accounting`, `adapters`.
- Original destination: Ledger Services indexed scoped resolution; Accounting chart policy.
- Original acceptance: No arbitrary chart truncation; consistent posting eligibility.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-092 — Control reconciliation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `accounting`, `payables`, `receivables`, `payroll`, `taxation`, `inventory`.
- Original destination: Ledger Services generic reconciliation; domains supply subsidiary facts.
- Original acceptance: Extensible control types and authoritative snapshot comparison.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-093 — Balance replay

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `receivables`, `payables`, `kernel/ledger-services`.
- Original destination: Shared typed replay; domain movement semantics.
- Original acceptance: Efficient deterministic accumulation; reject malformed movements.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-094 — Authorisation semantics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/access-control`, `platform/identity`, `platform/tenancy`, `security`, `application`.
- Original destination: Application combines Identity, Tenancy, RBAC, ABAC and Zero Trust into one enforcement outcome.
- Original acceptance: Deny and unmet mandatory obligations block protected operations; authoritative attributes only.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-095 — Tenancy role authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `platform/books`.
- Original destination: Tenancy membership; RBAC roles; Books lifecycle; Offline Sync consumes.
- Original acceptance: Access works independently of synchronisation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-096 — Event and webhook subscriptions

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/events`, `platform/webhooks`, `platform/integrations`.
- Original destination: Events internal publication; Webhooks external HTTP delivery.
- Original acceptance: One external delivery lifecycle; preserve shared signing.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-097 — Durable events

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/events`, `adapters`, `runtime`, `application`.
- Original destination: Events durable publication; database transactional outbox; Runtime retries.
- Original acceptance: Commit and event atomicity; recover delivery after outage; durable acknowledgements.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-098 — Socket scalability

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/events`, `runtime`, `platform/tenancy`.
- Original destination: Events delivery; Runtime resource control; Tenancy trusted scope.
- Original acceptance: Backpressure, reconnect cursors, trusted routing and bounded deduplication semantics.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-099 — Alert rules

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/alerts`, `automation`, `workflow`, `runtime`.
- Original destination: Automation generic conditions; Alerts lifecycle and escalation.
- Original acceptance: Explicit authorised overrides; no competing rule evaluator.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-100 — Notification semantics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/notifications`, `platform/events`, `platform/alerts`, `workflow`, `risk`, `budgeting`.
- Original destination: Notifications communication; Workflow lifecycle; Risk and Budgeting determine conditions.
- Original acceptance: Correct event classification; domain thresholds not transport policy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-101 — Cache consistency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/cache`, `accounting`, `security`, `runtime`.
- Original destination: Cache disposable optimisation; authoritative snapshot and authorisation context.
- Original acceptance: Version-aware invalidation and resource budgets; never authoritative balances.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-102 — Books migration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/offline-sync`, `platform/tenancy`, `platform/identity`, `platform/access-control`.
- Original destination: Books lifecycle; Tenancy membership; Identity device identity; RBAC roles; Offline Sync replication.
- Original acceptance: Preserve IDs, encrypted history and memberships; reconcile Book taxonomy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-103 — Encrypted financial operations

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `kernel/ledger-core`, `security`, `application`.
- Original destination: Offline Sync replication; authorised environment validates decrypted operations with Ledger Core.
- Original acceptance: Sync acceptance not financial commitment; no untrusted server key disclosure.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-104 — Placeholder OCR

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/documents`, `multimodal`, `data`, `security`, `adapters`.
- Original destination: Documents lifecycle; Multimodal recognition; Data validation; storage adapter content.
- Original acceptance: Actual recognition evidence and content validation; no fabricated text or confidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-105 — GraphQL facade

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/integrations`, `application`, `accounting`, `common/market_data`.
- Original destination: Integrations interface; Application commands; domains and database authoritative results.
- Original acceptance: Real queries and persistence; unknown rates refused; no false success.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-106 — Feature availability

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/admin`, `platform/capabilities`, `platform/monetization`, `platform/books`, `platform/access-control`.
- Original destination: Capabilities discovery; Admin rollout; Monetization entitlement; Books applicability; Access Control authorisation.
- Original acceptance: Separate availability, entitlement, permission and actual health.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-107 — Reference Data semantics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Original destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Original acceptance: Preserve appropriate design separation; no competing semantic registry.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-108 — Runtime extraction and composition roots

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `apps/local-runtime`, `apps/api-server`, `apps/sync-server`, `apps/worker`.
- Original destination: Extract reusable execution infrastructure into runtime; keep executable-specific composition and transport in apps. Preserve shared handlers and avoid Runtime depending on API executable. Inject store, security, clock and service interfaces.
- Original acceptance: Workspace registers shared runtime only during implementation; dependency graph acyclic; local, sync and cluster preserve common financial semantics and supported profiles.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-109 — Admission deadline and cancellation semantics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `kernel/ledger-services`.
- Original destination: Runtime owns admission and absolute deadline budget; API maps outcomes to HTTP. Use remaining budget after queue wait, distinguish cancellation from commitment outcome, bound queued work and isolate workloads. Do not assume timeout rolls back a financial write.
- Original acceptance: Queue plus execution respects one deadline; cancellation before commit is distinguishable from committed or uncertain outcomes; test saturation and cancellation at commit boundaries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-110 — Request versus financial idempotency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `apps/api-server`, `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `application`, `adapters/database`.
- Original destination: API owns protocol replay; Application owns operation identity and recovery orchestration; database enforces atomic uniqueness and durable commitment receipt; Ledger Core validates financial invariants. Replace route-specific recovery with typed operation contracts; include all semantically relevant request inputs. Mandatory financial idempotency independent of optional HTTP header.
- Original acceptance: Retries through different transports do not duplicate financial commitments; crash after commit before response recovers receipt; changed semantic input conflicts; verify all financial writer paths and claim atomicity.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-111 — Worker scheduling and distributed run ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `apps/worker`, `automation`, `workflow`, `application/automation-hands`, `adapters/database`.
- Original destination: Automation owns rule intent and run history; Runtime owns scheduling, execution leases, fencing, retry and recovery; Application automation-hands executes authorised actions. Durable run identity alone is not proof of exclusive resumed execution or exactly-once side effects.
- Original acceptance: Concurrent workers and crash recovery cannot duplicate effects; stale owners fenced; committed actions recovered by operation identity; fault-injection tests cover claim, execution and completion.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-112 — Calendar recurrence and execution identity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `apps/worker`, `automation`, `common/calendar`.
- Original destination: Common Calendar owns recurrence and exact instant representation; Automation defines business schedule and missed-run policy; Runtime computes due work through Calendar. Preserve historical run IDs through explicit migration.
- Original acceptance: No collisions between distinct supported instants; explicit precision and timezone; month-end, leap-year, DST and missed-run tests; no silent skipped financial obligations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-113 — Deployment configuration and resource governance

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `apps/worker`, `adapters/database`, `platform/identity`.
- Original destination: Runtime centralises typed execution configuration and resource budgets; database adapter owns backend selection; Identity owns credential lifecycle; executable composition roots inject validated settings. Preserve existing CLI/env compatibility; avoid global mutable configuration as reusable library contract.
- Original acceptance: Consistent configuration validation, resource-aware profiles, safe startup/shutdown, no accidental store or credential divergence; invalid configuration diagnosed.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-114 — Book capability profiles and runtime routing

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `apps/local-runtime`, `apps/sync-server`, `platform/capabilities`, `platform/books`, `platform/admin`, `adapters/gateway`.
- Original destination: Capabilities and Books own capability definitions and applicability; Admin owns rollout; gateway owns transport routing; Runtime applies deployment resource profile without overriding entitlement or authorisation. Preserve narrow sync surface and existing core/full compatibility.
- Original acceptance: New capability or Book type does not require duplicating routing policy; unavailable operations explicitly refused; no profile bypasses security; compatibility tests across deployments.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-115 — Application composition and calculation surface

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `runtime`.
- Original destination: Application owns use-case orchestration, not domain arithmetic, security policy, persistence or runtime execution. Preserve package identity and existing /calc and /calculators contracts until consumer migration is approved.
- Original acceptance: Existing calculator routes remain compatible; cross-domain commands use explicit authoritative contracts without domain-to-domain imports.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-116 — Canonical calculation delegation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `application`, `finance`, `calculations/capital_valuation`, `common/financial_math`, `common/valuation`, `assets`, `liabilities`, `treasury`.
- Original destination: Preserve delegation; reconcile OVL-048/049/011 with Financial Math, Valuation, Assets and Liabilities. Application exposes typed units, rate conventions and provenance; pure calculations need no Book data, but access and resource policy still apply at entry.
- Original acceptance: All interfaces call canonical calculations; equivalent inputs yield equivalent results; no fabricated or lossy authoritative monetary results.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-117 — Automation action binding and enforcement

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `application/automation-hands`, `automation`, `security`, `platform/access-control`, `runtime`, `accounting`, `assets`.
- Original destination: Automation Hands owns action resolution and invocation, Application owns protected business operations, Security and Access Control supply verified decisions, Runtime executes. Replace fixed action catalogue with versioned registration, not arbitrary executable input.
- Original acceptance: Every action has typed input, authenticated execution identity, scoped permission, durable operation identity and structured outcome; unsupported actions fail explicitly. Actual enforcement path remains to verify.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-118 — Depreciation and period-close ordering

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `application/automation-hands`, `accounting`, `assets`, `automation`, `workflow`, `runtime`.
- Original destination: Accounting owns close prerequisites and recognition policy; Automation defines rules, Workflow/Application coordinate dependency, Runtime executes. Required depreciation and other adjustments must complete or be explicitly resolved before closure. Continuous reporting never requires closing.
- Original acceptance: Concurrent and restarted execution cannot close prematurely or duplicate depreciation; late entries follow authorised reopening or adjustment policy; reporting remains continuously available. Actual scheduler ordering unverified.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-119 — Standard rule installation identity and concurrency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application/automation-hands`, `application`, `automation`, `platform/books`, `adapters/database`.
- Original destination: Books owns applicable default profile; Automation owns rule persistence; Automation Hands supplies versioned templates; database enforces atomic scoped installation identity independent of editable display name.
- Original acceptance: Concurrent initialisation creates one rule per template identity; renaming does not recreate defaults; user changes preserved; template upgrades explicit. Underlying uniqueness not yet verified.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-120 — Period policy and time representation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application/automation-hands`, `accounting`, `common/calendar`, `platform/books`, `runtime`, `automation`.
- Original destination: Calendar owns validated dates, recurrence and time zones; Accounting owns fiscal period and close policy; Books provides configuration; Runtime supplies trusted clock; Automation Hands resolves typed period references.
- Original acceptance: Invalid periods rejected; non-calendar fiscal periods and time zones supported; occurrence identity deterministic; no forced monthly closure for every Book type. Preserve existing defaults where applicable and approved.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-121 — Application design authority and historical baseline

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `application/automation-hands`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Original destination: Retain historical baseline as dated evidence, update current inventory and align both designs with master ownership register. Clarify Ledger Core validates store-free invariants, database commits atomically, Application coordinates; no independent posting engine.
- Original acceptance: Both designs agree on package boundaries, commitment evidence and migration sequence; proposed modules distinguished from implemented modules.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-122 — Exact monetary ingress

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `adapters/wire`, `common/currency`, `accounting`.
- Original destination: Common Money owns exact decimal semantics; Wire validates canonical decimal inputs and explicit legacy conversions; Database preserves exact representations without silently substituting zero. Distinguish optional fields from corrupt required facts.
- Original acceptance: Large integers beyond binary64 exact range, fractional decimals, malformed and absent amounts are tested across HTTP, native and storage; no silent precision loss or fabricated zero.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-123 — Book ownership and storage scope

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/books`, `platform/tenancy`, `platform/access-control`, `security`, `application`, `accounting`.
- Original destination: Books and Tenancy own membership and ownership; Application supplies verified scoped authority; Database enforces typed access scopes and separates author attribution from ownership. Reconcile shared financial record visibility with approved Book ownership ADRs.
- Original acceptance: Two authorised members see the same authoritative Book facts where policy permits; revoked and cross-Book callers cannot access them; user-private records remain private. Verify all shared-record callers.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-124 — Journal persistence versus financial validation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`, `accounting`, `application`.
- Original destination: Ledger Core owns financial invariants; Accounting prepares recognised entries; Database atomically enforces persistence constraints, predecessor uniqueness and receipt. Restrict raw record mutation of protected financial families to validated posting contracts. Synthetic test fixtures are not proof of a production bypass.
- Original acceptance: Prove every reachable financial writer validates exact balanced lines, authorised accounts and canonical hash before commit; concurrent append and failure injection demonstrate no partial writes or forks.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-125 — Backend selection and legacy file safety

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `apps/worker`, `apps/local-runtime`, `apps/sync-server`, `apps/api-server`.
- Original destination: Database owns one backend selection contract for each deployment profile; Runtime and executables consume it. SQLite is device authority under ADR-007; explicitly classify legacy file support and migration. Do not assume instance-local locking protects separate processes.
- Original acceptance: All cooperating processes open the same intended backend; test separate processes, crash durability, failed writes, migration and recovery. Confirm actual local engine selection before removing legacy support.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-126 — Schema migration and recovery authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `data`, `platform/books`.
- Original destination: Database owns physical schema and migration execution; Data owns migration governance and verification; infrastructure supplies backup facilities. Preserve numbered migration history and require explicit recovery plan for destructive rollback.
- Original acceptance: Test upgrade, interruption, unsupported schema, backup restoration and data-preserving recovery; rollback must not silently destroy financial history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-127 — Portable dump and record registry

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `data`, `platform/books`.
- Original destination: Database owns faithful streaming export/import; domains own record semantics; Data and Books own portability policy and verification. Establish a versioned record registry with complete coverage and authenticated manifests; do not rederive historical relationships.
- Original acceptance: Round-trip all supported kinds and edges, including unknown-version handling, exact money, protected journal history and encrypted content; prove completeness and atomic restoration.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-128 — Gateway authentication parity and route exemptions

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/gateway`, `platform/identity`, `platform/tenancy`, `platform/access-control`, `security`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`.
- Original destination: Identity owns token verification; Tenancy and Access Control own authorisation; Gateway owns transport enforcement and validated route manifest. Use explicit method/path exemption contracts and fail closed on invalid manifests; verify trusted identity header handling and parity across deployments.
- Original acceptance: Test protected routes with lookalike prefixes, malformed manifests, forged headers, revoked membership and equivalent local/cluster decisions. No bypass is asserted without route reachability evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-129 — Wire canonical calculation and error contracts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/wire`, `application`, `accounting`, `taxation`, `pensions`, `risk`, `common/currency`.
- Original destination: Wire owns transport representation only; Application routes to reconciled canonical calculation owners. Common owns exact value types; retain native and HTTP compatibility through explicit versioned adapters. Separate pure calculation errors from storage errors.
- Original acceptance: Native and HTTP paths return equivalent typed results and errors for identical inputs; canonical calculator changes propagate to all consumers without duplicate arithmetic or silent defaults.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-130 — Stored response evidence versus request echo

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `application`, `adapters/wire`, `kernel/ledger-services`.
- Original destination: Database returns authoritative persisted facts and receipts; Application/Wire may separately label request echoes but never use them as proof of storage or financial commitment.
- Original acceptance: Simulate omitted persisted fields and failed/partial writes; response cannot claim a field was stored or a financial operation committed without authoritative evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-131 — Compose deployment store drift

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/compose`, `infrastructure/kubernetes`, `adapters/database`, `apps/worker`, `apps/sync-server`, `apps/api-server`.
- Original destination: Database owns backend selection; Compose must use the approved PostgreSQL deployment contract, with legacy Neo4j only in explicitly isolated migration profiles. Align engine, worker and sync store identity.
- Original acceptance: All supported deployment profiles share the intended store; no silent fallback or split Books; integration startup and posting/recovery tests pass.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-132 — Network policy flow completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/security`, `infrastructure/kubernetes`, `adapters/gateway`, `security`.
- Original destination: Infrastructure Security owns network policy requirements; Kubernetes renders least-privilege bidirectional flow rules for actual gateway, engine, sync, database, broker and telemetry dependencies. Do not substitute network trust for application authorisation.
- Original acceptance: Rendered policies permit required flows and deny unrelated flows in a policy-enforcing cluster; external policies and CNI behaviour must be verified before declaring an outage.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-133 — Operational telemetry target drift

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/monitoring`, `infrastructure/compose`, `infrastructure/kubernetes`, `runtime`, `platform/admin`.
- Original destination: Monitoring owns telemetry discovery and operational health; deployment manifests supply actual targets and environment identity. Runtime and applications emit measured health, not fabricated Admin status.
- Original acceptance: Every required deployed process is observed; absent metrics are distinguishable from healthy zero values; no retired service targets or false environment labels.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-134 — Dashboard and metric contract reconciliation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/monitoring`, `runtime`, `infrastructure/compose`.
- Original destination: Monitoring owns versioned metric catalogue and dashboard provisioning; retain distinct dashboards only for distinct audiences, with canonical metric units and labels.
- Original acceptance: Dashboards and alerts query emitted metrics with tested units, labels and missing-data semantics; provisioning verifies unique identities.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-135 — Memory utilisation alert arithmetic

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/monitoring`, `runtime`.
- Original destination: Monitoring owns operational alert expressions; use measured usage divided by applicable capacity or resource limit; define missing or unlimited capacity explicitly.
- Original acceptance: Rule tests demonstrate 50% does not trigger a 90% threshold, 95% does after duration, and missing capacity is not reported as healthy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-136 — Immutable release and supply-chain authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/docker`, `infrastructure/kubernetes`, `infrastructure/compose`, `infrastructure/security`.
- Original destination: Docker owns reproducible image construction; Kubernetes and Compose consume approved immutable release identities; Infrastructure Security owns provenance and vulnerability policy. Preserve locked Cargo build.
- Original acceptance: Release manifests identify immutable digests and provenance; rollback restores verified release; no mutable production tags; dependency and image verification evidence retained.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-137 — Worker liveness and distributed execution

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/worker`, `runtime`, `application/automation-hands`.
- Original destination: Runtime owns durable execution leases and fencing; Worker reports real progress and graceful drain; Kubernetes owns placement/restarts. Single replica is not proof of exactly-once effects.
- Original acceptance: Stalled worker detected; restart and overlapping workers cannot duplicate financial effects; missed occurrences recover under explicit policy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-138 — Health and readiness contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/docker`, `infrastructure/compose`, `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/sync-server`, `apps/api-server`.
- Original destination: Applications expose distinct liveness/readiness and dependency state; Docker and deployment profiles bind probes to actual configured ports; Monitoring consumes truthful status.
- Original acceptance: Rendered probes match listening ports; missing required store prevents readiness but not necessarily liveness; worker has appropriate non-HTTP health evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-139 — Secret and infrastructure security contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/security`, `infrastructure/compose`, `infrastructure/kubernetes`, `platform/identity`, `adapters/database`.
- Original destination: Infrastructure Security owns secret provisioning, rotation and deployment trust boundaries; Identity owns signing policy; Database owns connection configuration. Explicitly isolate development defaults from production; verify credential names and actual consumers.
- Original acceptance: Production fails closed on missing or development credentials; rotation and least privilege verified; documentation matches actual secret consumers; no claim of encryption merely from named key.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-140 — Canonical MFA verification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `security`, `platform/access-control`, `application`, `adapters/gateway`.
- Original destination: Platform Identity owns enrolment, proof verification and replay protection. Consolidate all MFA paths on genuine factor verification; retire legacy acceptance, invalidate untrusted historical factor evidence and provide secure re-enrolment. Security consumes verified factor evidence, not caller assertions.
- Original acceptance: Every protected operation requiring MFA rejects invalid, expired or replayed proofs; atomic challenge consumption across concurrent requests; recovery and offline enrolment tested.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-141 — Permission vocabulary and token freshness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `platform/access-control`, `platform/capabilities`, `security`, `application`.
- Original destination: RBAC owns permission grants; Capabilities owns capability identifiers and availability, Identity authenticates and issues scoped claims. Security and Application enforce current policy with explicit revocation and offline freshness rules.
- Original acceptance: Role removal and account suspension invalidate or constrain previously issued authorisation within documented bounds; no token grants an unassigned capability.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-142 — Session lifecycle and concurrency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `runtime`, `adapters/database`, `adapters/gateway`, `security`.
- Original destination: Identity owns session lifecycle and evidence. Runtime and Database provide concurrency and atomic persistence; Gateway consumes session validity. Define rotation races, revocation, trusted time and response minimisation.
- Original acceptance: Concurrent validation and rotation cannot resurrect revoked sessions or cause uncontrolled lockouts; expiry and response disclosure match documented policy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-143 — Role assignment identity and audit history

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/access-control`, `platform/tenancy`, `platform/identity`, `security`, `audit`, `adapters/database`.
- Original destination: RBAC owns immutable assignment identity and grant/revoke lifecycle; Tenancy supplies scope, Identity supplies actor, Security authorises elevation and Audit independently verifies history. Database enforces uniqueness and atomicity.
- Original acceptance: Identifier collision cannot overwrite another grant; concurrent grants are deterministic; revocation preserves evidence and expiry is validated.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-144 — Typed exact ABAC comparisons

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/access-control`, `security`, `common`, `adapters/wire`.
- Original destination: ABAC owns typed predicates; Common Money and Units supply exact comparisons. Security combines outcomes, treating missing or invalid mandatory evidence as indeterminate rather than permission.
- Original acceptance: Large and fractional monetary thresholds compare exactly with currency and unit checks; missing/type mismatch cannot bypass mandatory restrictions.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-145 — Cryptographic primitives and canonical encodings

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `common`, `security`, `infrastructure/security`, `kernel/ledger-core`.
- Original destination: Identity owns protocol semantics, Common owns shared vetted primitives where appropriate; Infrastructure Security owns deployment key protection. Preserve protocol-specific encodings and independent verification; avoid unnecessary custom crypto.
- Original acceptance: Strict protocol parsing, known-answer vectors, malformed input rejection, secure entropy failures and versioned compatibility tested; no claim that existing JWT signature verification is broken without inspection.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-146 — Credential policy and algorithm migration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `security`, `runtime`, `infrastructure/security`.
- Original destination: Identity owns versioned password and recovery policy; Security supplies assurance requirements, Runtime resource budgets, Infrastructure Security secret protection. Review applicable standards and support safe algorithm upgrades without truncation.
- Original acceptance: Legacy hashes migrate safely on verified authentication; Unicode and length behaviour explicit; resource exhaustion controlled; recovery cannot bypass required assurance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-147 — Unified policy evaluation and evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`, `adapters/database`, `audit`.
- Original destination: Security owns final business enforcement outcome, ABAC predicates, RBAC grants, Identity verified authentication and Tenancy scope. Application binds decision and obligations to exact operation and policy version before mutation.
- Original acceptance: Conflicting deny wins; unknown clearance and missing mandatory evidence cannot grant access; approval and step-up are bound to operation and checked before commitment; decision evidence independently verifiable.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-148 — Goodwill and CGU impairment

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `assets`, `common/valuation`, `calculations/group_accounting`.
- Original destination: Accounting owns IAS 36 recognition and CGU policy; Assets supplies carrying amounts; Valuation supplies evidenced fair value less disposal costs and value in use; Group Accounting owns consolidation-specific goodwill allocation.
- Original acceptance: Reject missing valuation evidence and invalid carrying amounts; allocate losses subject to asset floors, distinguish permitted reversals from prohibited goodwill reversals, reconcile exact totals.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-149 — Financial instrument classification

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `contracts`, `investment`, `common/standards`, `calculations/ifrs`.
- Original destination: Accounting owns framework-specific classification; Contracts and Investment supply instrument terms and actual business model evidence; IFRS calculation implements versioned tests.
- Original acceptance: Test debt, equity and derivatives separately; evaluate contractual cash flows and business model independently; reject unsupported classification; preserve evidence and permitted elections.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-150 — Expected credit loss measurement

- Screening: Direct Calculations rewrite
- Original rewrite keys: `risk`, `receivables`, `accounting`, `common/statistics`, `common/financial_math`, `calculations/ifrs`.
- Original destination: Risk owns evidenced credit models; Accounting owns applicable impairment methodology and stage determination; IFRS calculation consumes versioned scenarios, exposure and discount inputs.
- Original acceptance: Validate probability bounds, stage-specific horizons, discounted cash shortfalls and scenario weights; distinguish missing from zero; no arbitrary multipliers or maximum across incompatible stages.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-151 — Financial instrument fair value and interest

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `investment`, `common/valuation`, `common/market_data`, `common/financial_math`, `calculations/ifrs`.
- Original destination: Valuation owns measurement methods, Market Data observations, Financial Math effective-interest schedules, Accounting classification and recognition; Investment supplies holdings.
- Original acceptance: No fabricated price changes; use dated valuation evidence and effective-interest schedule with applicable day count; reconcile amortised cost, OCI and profit or loss movements.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-152 — Provision recognition evidence

- Screening: Direct Calculations rewrite
- Original rewrite keys: `liabilities`, `contracts`, `risk`, `accounting`, `taxation`, `calculations/ifrs`.
- Original destination: Liabilities owns obligation facts; Contracts supplies contractual evidence; Risk supplies uncertainty; Accounting owns IAS 37 recognition and measurement; Taxation owns uncertain tax facts under applicable tax rules.
- Original acceptance: Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-153 — Revenue recognition evidence and allocation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `contracts`, `sales`, `projects`, `invoicing`, `receivables`, `calculations/ifrs`.
- Original destination: Accounting owns recognition; Contracts owns enforceable agreements; Sales and Projects supply fulfilment evidence; Invoicing bills; Receivables owns collection obligations; IFRS calculation performs framework-specific allocation.
- Original acceptance: Preserve exact allocation; validate progress and denominators; reconcile residual allocation and cumulative versus incremental recognition; verify contract modifications, satisfaction evidence and independent billing dates before posting.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-154 — Current and deferred tax authority

- Screening: Direct Calculations rewrite
- Original rewrite keys: `taxation`, `accounting`, `reporting`, `common/jurisdiction`, `common/standards`, `calculations/tax_reporting`.
- Original destination: Taxation determines statutory tax and tax bases; Accounting owns current/deferred recognition and opening-to-closing reconciliation; Tax Reporting consumes canonical results; Jurisdiction and Standards supply effective rules.
- Original acceptance: Require applicable enacted or substantively enacted rates as appropriate; distinguish balances from period movements, validate recoverability and loss utilisation, reconcile opening balances and OCI/equity allocations; exact money.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-155 — Runtime and nested Common family classification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `common`, `xtask`.
- Original destination: Extend existing classifier and approved dependency rules before introducing Runtime and specialist Common packages. Specify acyclic shared vocabulary dependencies; do not allow arbitrary Common coupling.
- Original acceptance: New families and nested packages are classified; permitted and forbidden edge fixtures pass; existing rules remain enforced.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-156 — Ledger Services dependency exception

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `ledger-services`, `ledger-core`, `adapters/database`, `xtask`.
- Original destination: Preserve the documented read-side exception, subject to ADR review; Ledger Core stays store-free. Do not broaden the exception to financial posting or other kernel packages.
- Original acceptance: Exact exception is documented and tested; stale exceptions fail; Core has no storage dependency.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-157 — Dependency graph completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`.
- Original destination: Extend existing graph checker with complete resolved Cargo metadata verification, including aliases, workspace inheritance, target conditions, features and build dependencies. Preserve offline bootstrap scanner and compare results when metadata is available.
- Original acceptance: Every manifest and resolved edge is accounted for; cycles and forbidden edges rejected; incomplete scans cannot pass. Full graph not yet computed.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-158 — Adapter direction and financial authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `application`, `adapters/database`, `adapters/wire`, `adapters/gateway`.
- Original destination: Retain store purity and distinguish persistence adapters from wire/gateway composition. Specify allowed package-level interfaces and financial mutation ownership; family permissions alone do not confer authority.
- Original acceptance: Negative fixtures reject bypass writers and prohibited package edges; authorised Application paths remain functional.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-159 — Endpoint ownership versus normative authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `application`, `adapters/gateway`.
- Original destination: Keep discovered ownership as evidence, compare against approved capability and operation authority register; mixed prefixes must have operation-level owners, not majority-derived normative ownership.
- Original acceptance: Every operation has explicit owner; discrepancies and unattributed operations fail the appropriate gate.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-160 — Reachability versus executable correctness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `application`, `apps/api-server`, `adapters/wire`.
- Original destination: Expand existing reachability tooling to distinguish public exports, route registration, authenticated invocation and committed effects. Do not infer current reachability from historical comments.
- Original acceptance: Route-to-handler-to-authority evidence and executable positive/negative tests; no success claim from imports alone.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-161 — Workspace membership and design maturity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `runtime`.
- Original destination: Preserve membership checks; separately track design-only, implemented, wired and verified maturity. Register new packages only during authorised implementation.
- Original acceptance: Design-only components cannot be reported implemented; every actual package built or explicitly excluded with independent verification.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-162 — CI and reproducible verification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `workflows`, `adapters/database`.
- Original destination: Extend existing CI rather than duplicate it; enforce locked dependency resolution, explicit test execution evidence, backend conformance and architecture gates.
- Original acceptance: Locked builds, no silent mandatory test skips, recorded backend results and negative architectural fixtures; no CI pass claimed without execution.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-163 — Universal financial operation identity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `application`, `adapters/database`, `apps/api-server`.
- Original destination: Application owns stable operation identity; Accounting defines recognition intent; Database enforces durable uniqueness and returns the original receipt on identical retry. Remove module allowlist as the authority; distinguish conflicting payloads from identical retries.
- Original acceptance: Exercise every financial source, concurrent duplicates, changed payloads and restart after commit; no duplicate economic effect.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-164 — Journal writer capability boundary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`, `accounting`, `application`, `xtask`.
- Original destination: Keep low-level storage tests, but restrict production journal writes to a validated commit contract carrying Ledger Core evidence and authoritative scope. Generic record CRUD must not be an alternative financial writer.
- Original acceptance: Enumerate all mutation call sites; negative tests reject unvalidated append, update, delete and import paths across backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-165 — Concurrent chain commitment and retry

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `application`, `runtime`.
- Original destination: Preserve atomic predecessor compare-and-append; Application retries only after rereading and revalidating state, Runtime bounds retry work, Database serialises commitment within Book scope.
- Original acceptance: Run on SQLite and PostgreSQL with separate connections, many writers, process restart and independent Books; prove no forks or lost acknowledged writes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-166 — Period state and commit isolation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `security`.
- Original destination: Accounting owns period policy; Database must atomically check period version with append; Application enforces authorised close/reopen and dependency completion.
- Original acceptance: Race closing, reopening and posting, including backdated entries; every outcome corresponds to an authorised serial order.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-167 — Atomic business operation and durable receipt

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `adapters/database`, `platform/events`, `runtime`, `accounting`.
- Original destination: Application defines operation transaction boundary; Database atomically persists journal, required business state, operation receipt and durable event intent, or uses explicit recoverable workflow for external effects.
- Original acceptance: Inject failures before and after each durable boundary; recover without partial recognised transactions or duplicate events; reconcile unknown commit outcomes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-168 — Precision and independent verification coverage

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `accounting`, `adapters/database`, `xtask`, `workflows`.
- Original destination: Preserve these regression tests; reconcile generic numeric ingress with journal-specific parsing. Independent suite must verify all mandatory backend and transport paths, not only MemoryGraph.
- Original acceptance: Execute exact arithmetic, wire round-trip, tamper, reversal and backend parity tests with recorded evidence; no silent skips.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-169 — Durability and recovery evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `application`, `audit`, `kernel/ledger-services`.
- Original destination: Database owns durable commit and recovery configuration; Runtime owns restart orchestration; Application resolves uncertain outcomes by operation receipt. Audit verifies recovered chain and business state.
- Original acceptance: Crash injection, restart, backup restoration and recovery on supported backends; distinguish acknowledged commits from uncertain outcomes; verify no acknowledged loss.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-170 — Runtime composition dependency extraction

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `application`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `xtask`.
- Original destination: Extend OVL-108: extract reusable governed transport assembly into an appropriate shared library; Runtime owns execution, Application owns use cases, app roots select profiles. Preserve existing route compatibility.
- Original acceptance: Build each profile independently; verify no runtime library depends on an app package and shared routes retain identical enforcement.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-171 — Access-control exact value dependency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `platform/access-control`, `xtask`.
- Original destination: Common supplies exact typed values and identifiers; ABAC owns comparison semantics, RBAC role grants. Introduce only necessary lower-level dependencies; do not duplicate Money or import Accounting.
- Original acceptance: Test exact threshold comparisons above 2^53, missing attributes, currency mismatches and deny semantics across transports.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-172 — Book membership dependency migration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `npo`, `application`.
- Original destination: Move authoritative Book and membership contracts to Books/Tenancy, preserving NPO-specific governance and Offline Sync replication. Use Application for cross-domain operations.
- Original acceptance: Inventory imported symbols before migration; preserve offline membership and revocation semantics; reject new membership ownership in sync.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-173 — Wire and API calculation delegation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/wire`, `application`, `apps/api-server`, `xtask`.
- Original destination: Extend OVL-115/129/158: canonical Application use-case dispatch; Wire handles transport encoding. Pure calculations may remain exposed through explicitly governed stateless contracts. Update dependency rules before introducing any new edge.
- Original acceptance: Compare native and HTTP results, errors, policy versions and authorisation; no competing financial recognition path.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-174 — Manifest graph versus resolved graph verification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `common`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Original destination: Extend OVL-157/161: xtask must reconcile actual package inventory, normal/build/dev/target/optional edges and aliases with Cargo metadata and locked resolution. Maintain independent suite dependencies without treating dev-only edges as runtime violations.
- Original acceptance: Generate machine-readable resolved graph per supported profile; check strongly connected components, forbidden directions, exception scope and missing members. Do not certify cycle freedom from this manual manifest review.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-175 — Canonical Domain Identity specification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `identity`, `platform/identity`, `xtask`.
- Original destination: Consolidate valid requirements into IDENTITY-DESIGN.md after approval; retain historical provenance and mark the other document superseded or archive it under approved governance. Do not delete either now.
- Original acceptance: Compare both complete documents, preserve requirement traceability, and ensure one normative owner.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-176 — Platform Identity document target mismatch

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `xtask`.
- Original destination: Retain verified PLATFORM-IDENTITY-DESIGN.md as canonical unless an approved rename is required; update internal target and references.
- Original acceptance: Validate canonical paths and references without creating a second specification.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-177 — Authentication versus financial security ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `platform/identity`, `security`, `application`.
- Original destination: Clarify Accounting consumes verified evidence; Platform Identity authenticates, access-control evaluates permissions, domain Security evaluates final policy and obligations, Application enforces; shared cryptographic primitives remain separately governed.
- Original acceptance: Cross-document ownership matrix and operation evidence contracts agree; no second authentication engine.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-178 — Ledger lifecycle versus workflow authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `accounting`, `workflow`, `application`.
- Original destination: Ledger Services may expose ledger-facing lifecycle views and validation; Accounting owns financial recognition and correction policy, Workflow owns approval processes, Application coordinates, Database commits.
- Original acceptance: Each transition has one authority and durable evidence; no generic state transition can bypass posting invariants.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-179 — Design provenance and readiness consistency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `identity`, `platform/identity`, `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `security`, `xtask`.
- Original destination: Separate historical evidence, pinned current baseline, proposed target and verified readiness; explicitly track unavailable local contracts without assuming implementation or absence. Remove conversational process residue in approved rewrites.
- Original acceptance: Every rewritten design has canonical path, baseline commit, evidence scope, requirement traceability and explicit unverified dependencies.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-180 — Security decision composition and evidence completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`.
- Original destination: RBAC and ABAC resolve permission evidence; Security composes protective obligations with authoritative identity and tenancy evidence; Application enforces before commitment. Incomplete policy enumeration or unavailable mandatory evidence must not grant access. Refines OVL-094/147.
- Original acceptance: Test deny precedence, missing evidence, policy pagination and revision changes at commitment across all transports.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-181 — Local security contract evidence boundary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `security`, `platform/access-control`, `platform/tenancy`, `application`.
- Original destination: Preserve the stated reuse requirement; obtain actual contract and source before defining integration APIs. Do not infer absence locally or invent interfaces. Security owns protective policy; Application composes it.
- Original acceptance: Reconcile contract version, source paths, public interfaces and tests against the approved baseline before design approval.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-182 — Book association and membership migration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `application`.
- Original destination: Tenancy owns association and membership authority; Books owns lifecycle; RBAC owns grants; Offline Sync transports authorised changes and preserves compatibility during migration. Preserve no-detachment rule subject to ADR verification. Refines OVL-095/102/172.
- Original acceptance: Verify one authoritative membership revision, revoked access, atomic owner creation, no detachment, migration and offline conflict tests.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-183 — Book container versus physical backup and key custody

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/offline-sync`, `platform/identity`, `security`, `data`, `adapters/database`, `audit`.
- Original destination: Books owns portable container manifest and lifecycle; Data owns retention and backup governance; Database owns physical snapshot and restoration; Security owns protection policy and Identity owns authenticated device evidence; Offline Sync transfers authorised encrypted material. No duplicate snapshot engine.
- Original acceptance: Verify authenticated manifests, scoped key access, consistent revision, restoration integrity and independent ledger verification.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-184 — Exact monetary scale and transport contract alignment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `accounting`, `kernel/ledger-core`, `adapters/database`, `adapters/wire`.
- Original destination: Common owns exact representation; Accounting owns recognition and rounding policy; Ledger Core validates exact invariants; Wire owns serialization contract; Database preserves exact values. Separate internal precision from current journal boundary. No silent coercion or rounding. MONEY.md is governing contract, not an automatically authorised rewrite. Refines OVL-082/122/168.
- Original acceptance: Test huge amounts, excess scale refusal, trailing zeros, allocation, exact round trips and authoritative ratio use; reconcile legacy parity without preserving known monetary loss.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-185 — Book design baseline and capability activation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/capabilities`, `platform/monetization`, `platform/access-control`, `security`.
- Original destination: Refresh evidence without claiming implementation; Books owns type applicability, Capabilities owns catalogue, Monetization owns entitlement, Access Control owns permission and Security owns protective conditions. Verify ADR-014 before normative rewrite.
- Original acceptance: Test new Book type registration without global entitlement rewrite; distinguish design-only from implemented and verified capability.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-186 — Accepted posting authority and enforcement contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`, `application`.
- Original destination: Preserve ADR-002 as normative; Accounting prepares authorised intent, Core validates, Database atomically enforces validated commitment, Application coordinates operation receipt. No independent balance or posting rules. Refines OVL-083/086/164.
- Original acceptance: Prove all writer paths invoke canonical validation; reject unchained, unbalanced or duplicate reversal commits across supported backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-187 — Accounting principles versus shared measurement algorithms

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `common/valuation`, `common/financial_math`, `common/standards`.
- Original destination: Accounting owns applicability, recognition, measurement basis and evidence; delegate numerical algorithms to Common valuation/financial math or appropriate calculation library; standards registry supplies versioned references.
- Original acceptance: One canonical algorithm per method; policy selection and exact numerical conformance tested independently.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-188 — Account authority and ledger-facing resolution

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Original destination: Accounting owns account lifecycle and classification; Ledger Services resolves and reads accounts through canonical contracts, Core validates structural invariants. Database enforces identity and uniqueness. Refines OVL-091.
- Original acceptance: No competing chart mutation; resolve account identity and classification at the committed revision.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-189 — Accepted tenancy association and access rule

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `platform/books`, `platform/offline-sync`, `adapters/gateway`, `apps/api-server`, `adapters/database`.
- Original destination: Preserve ADR-010; Books owns lifecycle, Tenancy association and access; Offline Sync replicates authoritative state without granting rights; gateway and direct API reuse same rule. Refines OVL-095/182; actual detachment reachability not verified.
- Original acceptance: Test last-owner protection, both-rights association, no detachment, direct/gateway parity and no stale membership widening.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-190 — Logical isolation versus physical deployment isolation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `adapters/database`, `application`, `adapters/gateway`, `security`.
- Original destination: Tenancy defines logical scope; Database enforces scoped persistence; Application and gateway bind verified scope; infrastructure deployment provides physical separation where required. Do not claim existing storage-layer tenant isolation or invent a competing membership engine.
- Original acceptance: Cross-tenant negative tests for all storage doors, direct and gateway calls; verify separate deployment credentials and restore isolation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-191 — Canonical accounting specification and continuous report contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `reporting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Original destination: Retain existing ACCOUNTING-DESIGN.md as canonical; no second normative design. Accounting owns statement semantics, Reporting renders canonical snapshot, Database supplies consistent revision, Application publishes committed receipt. Period closure not prerequisite.
- Original acceptance: Report arbitrary as-of dates from one committed revision; pending operations excluded or explicitly labelled; no duplicate normative design.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-192 — Ledger Services exception and persisted findings

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `adapters/database`, `xtask`.
- Original destination: Preserve the scoped exception; distinguish verification findings from journal mutations. No new read port merely for layering; evaluate with data-layer split.
- Original acceptance: Gate permits only the documented exception; no posting authority or independent balance comparison in Ledger Services.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-193 — Business-specific configuration versus immutable invariants

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `accounting`, `kernel/ledger-core`, `xtask`, `common/classification`.
- Original destination: Books and Accounting own versioned configuration; Ledger Core retains immutable financial invariants; xtask guards business vocabulary.
- Original acceptance: Rename accounts, change currency and fiscal calendar without changing engine code or weakening invariants.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-194 — Prohibited industry profiles and measure threshold nudges

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/intelligence`, `analytics`, `platform/alerts`, `reporting`, `automation`, `platform/books`, `platform/events`, `platform/notifications`.
- Original destination: Remove conflicting proposed requirements after document verification; distinguish operational security/health alarms from prohibited financial measure nudges; no exception without approved ADR.
- Original acceptance: No industry-selected measure dashboard or financial measure threshold notification; operational alerts separately justified.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-195 — Atomic provisional account creation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-services`, `kernel/ledger-core`, `adapters/database`, `application`.
- Original destination: Accounting owns account eligibility and classification; Ledger Services resolves purposes; Database atomically commits eligible provisional account and journal; Ledger Core validates posting.
- Original acceptance: Concurrent account creation avoids duplicates; failed posting leaves no provisional account; reclassification is a transfer entry.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-196 — Control account creation prohibition

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `platform/books`, `kernel/ledger-services`, `adapters/database`.
- Original destination: Accounting and Books coordinate opening chart; missing control account yields explicit policy refusal; Ledger Services resolves configured account.
- Original acceptance: Missing control account never produces an invented account or partial journal; setup and posting remain distinct.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-197 — Purpose-based account resolution and legacy compatibility

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-services`, `adapters/database`, `xtask`, `common/classification`.
- Original destination: Accounting owns purpose catalogue and chart; Ledger Services provides shared resolution; Database enforces uniqueness; xtask guards new name-based lookups. Reconcile OVL-081 and OVL-091 without inventing business-specific roles.
- Original acceptance: Renaming/localising chart preserves posting; duplicate purposes refused; legacy fallback isolated; explicit missing purpose refusal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-198 — Supported storage profiles and capability refusal

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `infrastructure/compose`, `infrastructure/kubernetes`.
- Original destination: Database owns semantic operations and capability declaration; Runtime selects supported profiles; infrastructure configures deployment. Preserve the migration tool and do not promise multi-store routing as implemented. Extends OVL-125/131.
- Original acceptance: Unsupported capabilities refuse without silent degradation; backend conformance and migration preserve exact records and edges.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-199 — Schema evolution versus financial recovery

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `data`, `infrastructure/security`.
- Original destination: Database owns schema steps; Data and infrastructure govern recovery. Distinguish reversible schema tests from permission to erase production financial history. Extends OVL-126.
- Original acceptance: Both backends share step order; interrupted migration preserves version consistency; newer schema refuses; restoration preserves committed history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-200 — Exchange rate authority and market observations

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `banking`, `accounting`, `common/currency`, `common/market_data`, `treasury`, `reporting`.
- Original destination: Preserve Banking rate authority under current ADR; Common Market Data supplies observations, Currency supplies exact primitives, Accounting selects policy and recognises differences. Any relocation requires an approved ADR amendment. Extends OVL-052/065/066.
- Original acceptance: Historical rate revisions remain traceable; no silent fallback; settlement, revaluation and translation reconcile independently.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-201 — Autonomous reporting and pending financial effects

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `reporting`, `application`, `runtime`, `automation`.
- Original destination: Accounting owns recognised financial views and pending status; Application orchestrates fact-to-posting; Reporting renders consistent revisions. Runtime executes due work without requiring a user to start it. Extends OVL-118/191.
- Original acceptance: Reports before close are correct at a stated revision; missing policy refuses posting; provisional figures disclose pending effects.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-202 — Executable automation and default rule ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `automation`, `application/automation-hands`, `runtime`, `apps/worker`, `accounting`, `platform/books`.
- Original destination: Automation owns rules; Application automation-hands binds approved actions; Runtime and worker execute durable claims; Accounting owns financial policy; Books coordinates initialisation. Verify exact default activation policy before rewrite. Extends OVL-111/117/118/119.
- Original acceptance: Initialisation is idempotent; due actions are authorised and traceable; no duplicate posting; closing cannot precede required work.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-203 — Book-owned measure definitions and source vocabulary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `platform/books`, `reporting`, `analytics`, `platform/intelligence`.
- Original destination: Accounting owns canonical financial measure evaluation; Books owns configuration lifecycle; Reporting and Analytics consume results; Intelligence cannot substitute guessed values or prohibited threshold nudges. Any vocabulary extension requires decision reconciliation.
- Original acceptance: Editable measures use canonical sources, explicit windows and visible errors; no hidden hardcoded industry branch or silent zero.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-204 — Language policy and stale Python parity requirements

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common`, `calculations/*`, `adapters/wire`, `xtask`, `workflows`.
- Original destination: Preserve exact monetary contracts; replace obsolete Python-oracle requirements with independently specified Rust verification vectors and supported client contract tests. Record dependency unsafe-code review separately from crate-root prohibition.
- Original acceptance: No new Python repository artifacts; exact arithmetic verified independently; dependency safety decisions documented.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-205 — Modular crate boundaries and Common ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `application`, `xtask`, `runtime`.
- Original destination: Retain canonical Common types; add modules or independently justified packages only with an approved dependency direction and migration. Preserve one business domain per crate.
- Original acceptance: No competing Money or identifier types; every proposed split has a documented coupling benefit and approved dependency graph.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-206 — Deployment and service catalogue authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `infrastructure/kubernetes`, `infrastructure/compose`, `platform/capabilities`, `platform/admin`, `xtask`.
- Original destination: Runtime and infrastructure define deployment profiles, not one service per domain. Keep generated route catalogue authoritative; capability metadata must reference it without duplicating routes.
- Original acceptance: Catalogue regeneration matches published routes; deployment manifests contain only justified independently deployed processes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-207 — Published API contract and versioned compatibility

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `apps/api-server`, `adapters/gateway`, `adapters/wire`, `adapters/database`, `platform/tenancy`, `xtask`.
- Original destination: Root contracts/ owns published schemas; Application owns operation identity, adapters own transport mapping. Replace capped financial reads with complete cursor-backed queries; preserve old clients via versioned migration without weakening mandatory security.
- Original acceptance: Bidirectional route/schema tests, exact money round trips, complete pagination and retry tests; approved migration for incompatible changes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-208 — External payment records and POS scope

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `payments`, `accounting`, `platform/integrations`, `platform/monetization`.
- Original destination: Payments records external financial facts and till operations; Accounting recognises effects; do not expand into custody or execution. Preserve the accepted scope unless formally revised.
- Original acceptance: No custody or settlement execution introduced; external payment evidence and accounting receipts remain traceable.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-209 — Deferred developer platform and existing integration boundaries

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/integrations`, `platform/identity`, `platform/capabilities`, `adapters/gateway`, `application`.
- Original destination: Keep internal integration contracts and identity infrastructure distinct from deferred public developer products. Do not interpret a proposed directory as authorisation to implement deferred features.
- Original acceptance: No deferred product scope enters implementation without documented trigger and approval.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-210 — Canonical calculation paths and reconciliation index aliases

- Screening: Direct Calculations rewrite
- Original rewrite keys: `calculations/*`, `xtask`.
- Original destination: Normalise master keys to calculations/ without renaming repository paths; merge duplicate index rows, preserve all finding IDs, verify actual design filenames before rewriting.
- Original acceptance: One canonical index key per calculation package; existing package names and paths preserved.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-211 — Posting status derived from operation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `application`.
- Original destination: Accounting derives canonical lifecycle state from typed command; Ledger Core validates commitment state; Database refuses invalid transitions.
- Original acceptance: Test arbitrary status, receipt path, draft promotion and reversal; only valid posted commitments enter journal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-212 — Canonical commitment payload ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `audit`, `adapters/database`.
- Original destination: Ledger Core owns versioned canonical commitment schema; Accounting supplies typed financial facts; distinguish mutable annotations from committed facts and preserve historical verification.
- Original acceptance: Golden vectors across backends; mutation tests for committed fields; explicit annotation integrity policy; old hashes remain verifiable.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-213 — Legacy hash reconstruction isolation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `audit`, `common`.
- Original destination: Isolate versioned historical verifier from exact posting and reporting; classify malformed historical evidence explicitly; no silent repair or new legacy commitments.
- Original acceptance: Verify historical fixtures, malformed amounts and precision loss; report legacy assurance limits without changing stored history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-214 — Account and period precondition commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Original destination: Accounting defines account and period policy; Database checks versioned preconditions atomically with journal commitment; Application handles conflicts and retries.
- Original acceptance: Race account changes and period close against posting; no stale-policy commitment; retry revalidates.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-215 — Receipt-bearing posting path equivalence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Original destination: Application defines operation identity; Accounting uses same typed posting validation for all entry doors; Database binds receipt to committed operation and result.
- Original acceptance: Trace all callers; compare draft, direct, reversal and receipt paths; verify atomic receipt, replay and changed-payload refusal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-216 — Draft lookup completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`.
- Original destination: Database provides scoped indexed lookup by immutable draft ID; Accounting uses it for promotion/edit/delete; Application distinguishes absence from failure.
- Original acceptance: Exercise more than 4000 drafts and direct lookup, including tenant isolation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-217 — Draft snapshot concurrency and replay

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`.
- Original destination: Accounting defines draft revision and lifecycle; Database atomically compares revision, consumes draft and commits posting/receipt; Application recovers original outcome.
- Original acceptance: Race edit/delete/promotion and duplicate promotion; only one committed effect and deterministic receipt.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-218 — Storage error classification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`.
- Original destination: Database exposes typed absence, unavailable, forbidden and corruption outcomes; Accounting falls back only on confirmed absence; Application maps errors consistently.
- Original acceptance: Inject backend failures and verify no misleading not-found or alternate mutation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-219 — Reversal authority and immutable lifecycle

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `audit`.
- Original destination: Ledger Core owns mirror validation and immutable commitment semantics; Accounting supplies original and correction intent; Database enforces unique reversal and prohibits deletion of committed rows regardless of display status.
- Original acceptance: Verify exact mirror, duplicate-line multiplicity, concurrent reversal, invalid status and generic deletion refusal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-220 — Receipt dispatch parity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Original destination: Database unifies atomic commitment invariants across all seven receipt variants and ordinary posting; Accounting supplies typed business effects; Application owns replay and recovery.
- Original acceptance: Compare all receipt doors for chain, period, account, reversal and uniqueness enforcement; inject crash and retry.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-221 — Transactional predecessor and period enforcement

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`, `runtime`.
- Original destination: Preserve Database coordination and Ledger Core preconditions; Accounting supplies period policy; Runtime handles bounded conflict retry without duplicate effects.
- Original acceptance: Concurrent close versus append, separate connections, independent Books and stale predecessor tests; verify all period mutations share coordination.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-222 — Reversal validation at durable boundary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`, `audit`.
- Original destination: Preserve atomic reversal uniqueness in Database; Ledger Core owns exact mirror semantics, Accounting correction intent.
- Original acceptance: Inspect shared helper; test mismatched mirrors, duplicate reversals across connections and rollback.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-223 — Semantic journal family versus generic family writes

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`, `application`.
- Original destination: Database must expose a single validated commitment boundary; generic CRUD cannot substitute for it. Application and Accounting use typed intent; Ledger Core defines invariants.
- Original acceptance: Trace all public and trait doors, verify missing predecessor and generic journal mutation refusal; preserve legitimate draft and migration operations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-224 — Draft snapshot and receipt transaction parity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `application`.
- Original destination: Database owns snapshot consumption and receipt atomicity; Application owns replay; Accounting owns lifecycle. Refines OVL-217 and OVL-220 rather than claiming absent mechanisms.
- Original acceptance: Verify all seven receipt variants, rollback after draft consumption, simultaneous edits and replay after uncertain commit.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-225 — Generic update scope and immutability guards

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `application`, `platform/tenancy`, `kernel/ledger-core`.
- Original destination: Database enforces immutable ownership and committed journal protection at every reachable mutation boundary; Tenancy provides authoritative scope and Application supplies authorised commands.
- Original acceptance: Attempt forbidden scope changes and journal mutations through all public doors; verify typed refusal and unchanged records.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-226 — Mandatory typed journal commitment guards

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `application`.
- Original destination: Database must select protected write semantics by authoritative record kind and typed operation, never optional payload fields. Ledger Core validates commitment; Application supplies authorised operation. Refines OVL-223.
- Original acceptance: Missing or malformed predecessor, generic creation and unsupported status must refuse without mutation; preserve genesis and migration semantics.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-227 — Exact reversal delegation preservation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`.
- Original destination: Preserve existing Core authority; Database owns scoped original retrieval and atomic uniqueness, Accounting correction policy. Refines OVL-222; no competing reversal algorithm.
- Original acceptance: Concurrent reversals, repeated accounts, large exact amounts, wrong Book and mismatched lines; exactly one committed correction.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-228 — Mandatory validated accounting date

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/calendar`, `accounting`, `adapters/database`.
- Original destination: Common Calendar owns date parsing; Accounting determines effective period; Database requires validated period identity for every financial commit. Refines OVL-214 and OVL-221.
- Original acceptance: Missing, invalid and boundary dates cannot bypass closed-period enforcement; concurrent closure tests.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-229 — Immutable scope and protected generic mutations

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/tenancy`, `application`, `kernel/ledger-core`.
- Original destination: Database must enforce immutable identity/scope, protected financial record kinds and versioned conditional updates; Tenancy and Application provide verified authority. Refines OVL-225.
- Original acceptance: Direct and wrapped mutation tests reject ownership changes, journal edits/deletes and stale updates; verify cross-Book isolation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-230 — Receipt transaction parity and authoritative evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `application`.
- Original destination: Preserve existing transactional receipt architecture; Database owns durable atomic effect and receipt, Accounting recognition, Application replay. Refines OVL-220 and OVL-224.
- Original acceptance: All seven variants tested for rollback, duplicate operations, uncertain outcomes, and receipt equality across backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-231 — Typed retryable commitment conflicts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `application`.
- Original destination: Database owns typed conflict categories; Runtime retry budgets and Application revalidation/replay. Preserve per-Book coordination; do not assume isolation level alone guarantees correctness.
- Original acceptance: Stable error categories across wording changes; retry only safe conflicts, reread and revalidate, distinguish uncertain commit from rejection.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-232 — Atomic account relationship integrity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`.
- Original destination: Database must enforce account existence and stable identity at commit; Ledger Core defines financial invariants and Accounting owns chart policy. Refines OVL-214.
- Original acceptance: Concurrent account deletion or change cannot produce an orphan posting; exact line/account relationship parity.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-233 — Period reopening semantic transition

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `security`, `audit`.
- Original destination: Preserve coordinated close/append; Accounting owns period policy, Database atomic versioned close/reopen transition, Application and Security bind authorised actor and evidence.
- Original acceptance: Concurrent close/reopen/append tests, stale reopen refusal and durable actor/reason evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-234 — Complete period history and valid effective dates

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `common/calendar`.
- Original destination: Use indexed complete period queries and validated Calendar dates; Accounting explicitly defines permitted early closure policy, Database enforces committed period state. Refines OVL-228.
- Original acceptance: Invalid dates refused before posting; more than 4000 historical records cannot hide a closure; policy tests for same-month closure.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-235 — Cash projection versus journal authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `banking`, `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`.
- Original destination: Preserve atomic receipt effects; Accounting and Banking define cash register semantics, Ledger Core remains sole financial authority; Database maintains reconcilable projections, Ledger Services reads and verifies.
- Original acceptance: Exact cash-to-journal reconciliation, concurrent updates, rollback and rebuild from authoritative history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-236 — Semantic wrapper protection and direct mutation boundary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `application`, `kernel/ledger-core`, `accounting`.
- Original destination: Preserve wrapper sanitisation and existing atomic receipt architecture. Narrow direct Graph mutation authority and protect journal kinds at all entry points; do not claim wrapper scope protection absent. Refines OVL-223/226/229/230.
- Original acceptance: Negative tests for generic journal writes/deletes and direct scope changes; all seven receipts rollback and replay consistently.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-237 — Opening balance lifecycle and durable uniqueness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `kernel/ledger-core`, `audit`.
- Original destination: Accounting owns opening recognition and correction policy; Database preserves transactional uniqueness and immutable provenance. Distinguish initial migration from later adjustments.
- Original acceptance: Concurrent opening attempts yield one effect; retry returns original receipt; corrections use authorised journal entries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-238 — Depreciation register transition and replay

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `accounting`, `adapters/database`, `application`.
- Original destination: Assets owns asset facts; Accounting owns recognition; Database owns atomic register transition and durable operation identity. Preserve existing checks; explicitly prevent re-posting an already linked register.
- Original acceptance: Concurrent and repeated depreciation requests produce one effect per authorised recognition identity; changed snapshot refuses.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-239 — Accrual reversal register linkage

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `audit`.
- Original destination: Accounting owns accrual lifecycle; Ledger Core validates reversal; Database atomically binds the original accrual and reversal with explicit allowed-state preconditions.
- Original acceptance: Repeated reversal and competing changes cannot replace the original reversal linkage; original entry remains immutable.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-240 — Prepayment release policy versus persistence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`.
- Original destination: Accounting owns schedule and release eligibility; Database applies validated transition atomically with journal and receipt. Preserve shared implementation until ownership migration is verified.
- Original acceptance: Exact scheduled release, duplicate refusal, changed policy and concurrent release parity across both backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-241 — Evidence-based prepayment register restoration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `audit`, `application`.
- Original destination: Accounting owns repair eligibility; Database owns atomic evidence recheck and register-only restoration; Audit independently verifies original journal and repair provenance. Replace reference-prefix inference with explicit links when compatible migration approved.
- Original acceptance: Restoration never adds or rewrites journal entries; conflicting evidence refuses; repeated request returns durable outcome; both backends prove equivalent behaviour.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-242 — Accounting-specific receipt validation ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `kernel/ledger-core`, `application`.
- Original destination: Accounting owns recognition and receipt policy; Ledger Core owns universal movement invariants; Database consumes validated policy evidence and rechecks persisted preconditions without a domain dependency. Application orchestrates. Preserve existing checks until equivalent contracts are proven.
- Original acceptance: Reject inconsistent accounts, amounts, references and source evidence on both backends; demonstrate no weaker alternative writer.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-243 — Prepayment schedule and release semantics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `common/calendar`, `adapters/database`, `application`.
- Original destination: Accounting owns schedule, allocation, release timing and history semantics; Common Calendar owns dates; Database atomically applies validated transition and enforces unique release identity. Do not infer that month-end-only policy supports all reporting requirements.
- Original acceptance: Exact allocation conservation, valid periods, partial reporting without forced close, concurrent release uniqueness, replay and historical policy version tests.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-244 — Restoration evidence identity and legacy recognition

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `audit`, `application`.
- Original destination: Accounting owns repair eligibility and explicit evidence identity; Database owns atomic snapshot checks and register-only persistence; Audit verifies provenance. Legacy description recognition is migration evidence, not a universal business identity. Preserve conservative refusal for ambiguous history.
- Original acceptance: Restore without new journal or cash movement; refuse conflicting or changed evidence; durable replay receipt; explicit historical linkage and independent verification.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-245 — Exact cash projection and account mapping parity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `banking`, `accounting`, `adapters/database`, `kernel/ledger-core`, `common`.
- Original destination: Banking owns cash account facts and projection; Accounting owns posting mapping; Database enforces atomic projection update and validated mapping; Ledger Core remains journal authority. Preserve exact arithmetic and distinguish wire boundary from internal precision.
- Original acceptance: Expense and prepayment mapping parity, exact balances and independent journal reconciliation; invalid amount and stale projection refuse.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-246 — Fail-closed financial backend capability contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `application`, `kernel/ledger-core`.
- Original destination: Database owns mandatory semantic capability contract; unsupported production backends refuse financial writes and draft promotion rather than silently degrade. Keep legacy/test compatibility isolated; Runtime selects approved profile; Application enforces capability and operation identity.
- Original acceptance: Unsupported backend refuses before mutation; test doubles cannot masquerade as production; conformance proves atomic draft consumption, uniqueness and receipt parity.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-247 — Journal tip integrity versus full chain verification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `audit`, `application`.
- Original destination: Preserve Database transactional tip check; Ledger Core owns chain verification, Audit independently verifies full history and checkpoints. Define recovery quarantine and distinguish empty Book from damaged history.
- Original acceptance: Detect disconnected or damaged history independently of tip count; no silent repair or genesis reset; preserve valid chain extension.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-248 — HTTP financial operation composition

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `application`, `accounting`, `kernel/ledger-core`, `adapters/database`.
- Original destination: Preserve delegation and stable routes; Application owns shared authorised operation envelope, Accounting owns recognition, Ledger Core invariants, Database commitment.
- Original acceptance: HTTP and local execution produce equivalent receipts and refuse unauthorised operations; verify middleware and route coverage.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-249 — Encrypted replication is not journal commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `application`, `accounting`, `kernel/ledger-core`, `adapters/database`.
- Original destination: Offline Sync owns encrypted replication and transport acknowledgements; Application owns authorised financial command replay; Accounting and Ledger Core validate before Database commitment. Do not equate sync acknowledgement with posting.
- Original acceptance: Test replay, changed payload under same identity, revoked device, conflicting financial operations and distinct sync versus posting receipts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-250 — Automation depreciation completion evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application/automation-hands`, `application`, `assets`, `accounting`, `automation`, `adapters/database`.
- Original destination: Assets supplies register facts and calculations; Application orchestrates Accounting posting and requires durable receipt before declaring financial completion. Preserve independent per-asset progress.
- Original acceptance: Trace downstream calls; demonstrate each completed asset-period has exactly one committed journal effect, including interruption and resume.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-251 — Typed automation replay and partial progress

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application/automation-hands`, `automation`, `application`, `runtime`, `adapters/database`.
- Original destination: Automation owns run and per-item state; Application resolves durable operation identity and typed outcomes; Runtime resumes outstanding work; Database preserves receipts.
- Original acceptance: Crash after each asset; resume without duplicate effects; distinguish already committed, register-only, refused and uncertain outcomes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-252 — Automation register enumeration completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application/automation-hands`, `assets`, `automation`, `application`.
- Original destination: Assets provides complete paginated eligible snapshot; Application refuses malformed responses and tracks coverage; Automation reports incomplete runs explicitly.
- Original acceptance: Large registers, malformed responses and concurrent changes cannot silently produce a successful incomplete run.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-253 — Atomic depreciation lifecycle

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `accounting`, `application`, `application/automation-hands`, `adapters/database`, `kernel/ledger-core`.
- Original destination: Assets owns asset facts; Accounting recognises charges; Application coordinates register and journal; Database atomically commits or supports explicit recoverable pending state.
- Original acceptance: Inject failure between writes; no double charge or false completion; receipt links journal and register.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-254 — Depreciation uniqueness and complete enumeration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `adapters/database`, `automation`, `application/automation-hands`.
- Original destination: Database indexed asset-period uniqueness and scoped cursor queries; Assets enumerates complete eligible population; automation checkpoints each operation.
- Original acceptance: Test more than 1000 assets and charges, concurrent duplicate attempts and restart.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-255 — Asset lifecycle versus carrying value

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `accounting`, `common`.
- Original destination: Assets separates physical disposal from depreciation exhaustion; Accounting owns recognition policy; Common exact Money comparisons; no silent invalid rate fallback.
- Original acceptance: Test fully depreciated active asset, explicit disposal, invalid rate and exact boundary amounts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-256 — Offline replay payload identity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `application`, `security`.
- Original destination: Offline Sync binds immutable envelope digest and claim to scoped operation ID; Database enforces durable uniqueness; Application distinguishes transport acceptance from financial commitment.
- Original acceptance: Same ID same content returns original receipt; changed content conflicts, including concurrent submissions.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-257 — Empty sync request authorisation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `platform/tenancy`, `application`, `security`.
- Original destination: Tenancy owns membership authority; Offline Sync checks it before every Book read including empty requests; Application enforces trusted scope.
- Original acceptance: Unauthorised empty and nonempty pushes disclose no Book sequence; verify every transport.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-258 — Metadata ordering and protected namespaces

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `platform/identity`, `security`, `adapters/database`.
- Original destination: Offline Sync defines versioned deterministic metadata merge for nonfinancial data; Identity/Security own protected key evidence; Database conditional update; financial records never LWW.
- Original acceptance: Out-of-order and equal-time concurrent writes converge; protected namespaces cannot be changed by generic metadata operations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-259 — Book deletion lifecycle and audit retention

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `audit`, `adapters/database`, `kernel/ledger-core`.
- Original destination: Books owns deletion lifecycle; Tenancy authorises; Database atomic exclusion of concurrent posting and deletion; Audit retention and evidence policy preserved; Sync removes only eligible replication data.
- Original acceptance: Race deletion against posting and membership changes; interruption cannot leave partially deleted Book; retain required evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-260 — Atomic offline batch commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `application`, `audit`.
- Original destination: Offline Sync owns batch semantics; Database provides a single atomic commit or an explicitly journalled recoverable protocol; Application distinguishes replication from financial commitment.
- Original acceptance: Inject failure at every write boundary; retry yields original durable outcome and no stranded versions, entries or audit evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-261 — Concurrent sequence allocation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`.
- Original destination: Database owns atomic per-Book sequence allocation and uniqueness; Offline Sync owns cursor semantics and device acknowledgement; Runtime coordinates bounded retries.
- Original acceptance: Concurrent devices produce unique ordered sequences and monotonic acknowledged cursors; crash and replay cannot lose accepted entries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-262 — Conflict plan compare-and-commit

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`.
- Original destination: Offline Sync owns conflict decisions; Database validates expected versions and commits entries and version changes together.
- Original acceptance: Two competing protected claims cannot both commit from the same version; stale plans fail without side effects.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-263 — Latest version within a batch

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`.
- Original destination: Offline Sync replaces running picture with keyed latest state; preserve deterministic input ordering and explicit conflicts.
- Original acceptance: Test three or more consecutive changes to one key, interleaved keys, stale claims and replay; versions strictly advance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-264 — Authoritative conflict classification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `security`, `application`, `kernel/ledger-core`.
- Original destination: Offline Sync owns authenticated envelope and conflict policy; Security verifies declaration provenance; Application and Ledger Core validate financial effects at authorised plaintext execution boundary. Do not require server decryption of private Books.
- Original acceptance: Mismatched or missing declarations cannot authorise financial mutation; encrypted replication acknowledgement never substitutes for financial commitment.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-265 — Exact version and sequence representation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `platform/offline-sync`, `adapters/database`.
- Original destination: Common supplies strict integer/version primitives as appropriate; Offline Sync owns protocol representation and Database exact storage; checked overflow and malformed input refusal.
- Original acceptance: Reject fractional, missing, out-of-range and malformed versions; verify boundary and overflow behaviour without silent coercion.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-266 — Governed lossy conflict policy

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `platform/books`, `security`.
- Original destination: Offline Sync owns versioned conflict policy; Books and Security define protected settings; financial drafts require explicit revision semantics; no last-write-wins for financial commitments or security policy.
- Original acceptance: Reject future versions; verify protected settings and financial drafts cannot silently lose updates; record policy version and conflict outcome.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-267 — Shared persistence verified scope

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/tenancy`, `platform/access-control`, `application`, `security`, `platform/offline-sync`.
- Original destination: Tenancy and Access Control establish authoritative scope; Application supplies operation-bound evidence; Database requires verified scope for protected records, with narrowly defined bootstrap and internal capabilities. Preserve Book ownership separate from authorship.
- Original acceptance: Cross-Book denial, revoked membership and direct writer tests; preserve legitimate shared access.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-268 — Cross-Book discovery capability

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/tenancy`, `application`, `security`, `audit`.
- Original destination: Tenancy owns membership discovery; Database exposes purpose-limited cross-Book query capability; Application authorises subject and purpose, Audit records privileged discovery.
- Original acceptance: Reject unrelated subject/property access; demonstrate authorised membership discovery without unrestricted cross-Book enumeration.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-269 — Shared record immutable identity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/offline-sync`, `security`.
- Original destination: Database owns immutable record identity and protected-kind field constraints; Offline Sync owns permitted semantic transitions. Reject identity changes at every write door.
- Original acceptance: Test id mutation, ownership mutation and protected record transitions across both backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-270 — Explicit tenancy route exemptions

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`.
- Original destination: Application declares operation scope; API and Gateway apply exact method/route policies derived from the same contract; Tenancy retains allows as canonical membership authority.
- Original acceptance: Inventory every mounted route including version aliases; test prefix collisions and protected WebSocket/Book operations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-271 — Mandatory scope and trusted actor context

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`, `runtime`.
- Original destination: Identity establishes actor evidence; Application requires declared operation scope; API/Gateway/Runtime enforce trusted ingress and local actor binding, not arbitrary client headers.
- Original acceptance: Test missing/blank/forged context in gateway, direct engine and local runtime profiles; explicitly authorise Book-less operations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-272 — Missing Book versus authorised bootstrap

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `application`, `platform/tenancy`, `platform/books`, `adapters/database`, `security`.
- Original destination: Tenancy owns existence and membership decision; Books lifecycle bootstrap uses explicit operation capability; Application rejects missing Book for ordinary financial mutations, preserving legitimate creation.
- Original acceptance: Missing Book cannot acquire financial rows through ordinary mutation; authorised creation remains functional; distinguish unavailable store from absence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-273 — Shared backend immutable identity and scope

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/tenancy`, `application`.
- Original destination: Database must enforce immutable identity and scope at every native mutation door; Tenancy supplies verified scope and Application restricts mutation capability.
- Original acceptance: Reject ownership or identity changes even through direct backend calls; assert JSON and indexed identity parity and Book-scoped affected-row checks.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-274 — Shared optimistic concurrency and lost updates

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/offline-sync`, `application`.
- Original destination: Database owns atomic compare-and-update; Offline Sync owns expected-version protocol; Application handles typed conflicts.
- Original acceptance: Concurrent writers using independent connections cannot silently overwrite each other; test stale revisions and retries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-275 — Scoped edge identity and deletion

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`.
- Original destination: Database owns unambiguous edge endpoint identity and referential integrity; Ledger Core defines immutable financial relationships; Ledger Services reads verified relationships.
- Original acceptance: Test same-ID records across kinds and Books; deletion and traversal must never affect unrelated edges. Preserve transactional deletion for eligible records only.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-276 — Bounded shared query execution

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/offline-sync`, `application`.
- Original destination: Database owns indexed seek and bounded streaming; Offline Sync consumes resumable pages; Application distinguishes complete processing from partial results.
- Original acceptance: Large Book and cross-Book discovery tests demonstrate bounded memory, complete traversal and stable continuation; no silent truncation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-277 — Canonical record identity in cursor traversal

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-services`.
- Original destination: Database owns canonical identity and stable cursor semantics; Ledger Services consumes complete verified read windows.
- Original acceptance: Reject mismatched IDs, test migration detection and cursor completeness with concurrent writes under a documented snapshot contract.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-278 — Account lookup ambiguity at commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`.
- Original destination: Accounting owns account numbering policy; Database enforces scoped uniqueness and refuses ambiguous account resolution; Ledger Core validates authoritative account references.
- Original acceptance: Prove unique account number per Book or explicit versioned mapping; ambiguous or absent account must refuse posting atomically.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-279 — Journal durable uniqueness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`.
- Original destination: Database owns durable constraints and atomic commitment; Ledger Core defines predecessor and reversal invariants; Accounting defines applicable reference policy. Preserve legitimate reference reuse and migrate existing conflicts without rewriting history.
- Original acceptance: Concurrent and alternative writer tests prove one successor and one permitted reversal; operation identity uniqueness is scoped and policy-aware.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-280 — Account number uniqueness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `audit`.
- Original destination: Accounting owns chart identity policy; Database enforces unique canonical account identity and rejects ambiguous historical records; Audit verifies migration.
- Original acceptance: Duplicate account numbers are refused or quarantined; historical postings remain intact.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-281 — Edge referential integrity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `audit`.
- Original destination: Database owns typed scoped endpoints and referential integrity; Ledger Core owns financial relationship invariants. Choose global identity or composite endpoint identity through approved design.
- Original acceptance: Orphan and cross-scope edges refused; deletion cannot remove unrelated edges; migration detects ambiguity.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-282 — Canonical stored identity consistency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `security`.
- Original destination: Database enforces kind-specific scope and canonical identity consistency; preserve valid global records; Security supplies verified scope, not a second identity store.
- Original acceptance: Mismatch between stored ID, scope and JSON refused; global and Book-owned kinds retain distinct rules.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-283 — Atomic SQLite rollback version

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `audit`.
- Original destination: Database migration machinery must atomically update schema and version in both directions; Runtime coordinates maintenance; Audit preserves recovery evidence. Append migration steps, do not edit shipped history.
- Original acceptance: Crash injection at every rollback boundary leaves old or new schema/version pair, never mixed; refuse unsupported versions.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-284 — PostgreSQL active connection admission

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`.
- Original destination: Database owns bounded active connection acquisition and typed timeout; Runtime owns admission/deadline and blocking execution budgets. No duplicate pools.
- Original acceptance: Concurrent load respects configured active limit, deadlines and cancellation; no unbounded thread growth.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-285 — Monotonic database ordering

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/offline-sync`, `runtime`.
- Original destination: Database owns stable ordering with unique tie-breaker or transactional sequence; Offline Sync owns protocol sequence; Runtime/Common supply clock evidence without treating wall time as causality.
- Original acceptance: Equal timestamps and clock regression do not skip or duplicate cursor results; sync sequence independently verified.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-286 — Protected PostgreSQL transport

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `infrastructure/security`, `security`.
- Original destination: Infrastructure Security owns deployment transport requirements; Database implements verified secure connection profiles; explicit approved local exception only, no silent downgrade.
- Original acceptance: Remote deployment rejects unprotected or unverified transport; certificate rotation and failure tested; local exception documented.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-287 — Sequence retrieval must preserve failure

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`.
- Original destination: Offline Sync owns sequence semantics; Database supplies typed durable sequence retrieval; Runtime handles transient failures.
- Original acceptance: Only explicitly initialised Books return zero; inject missing, forbidden, malformed and unavailable states and refuse advancement.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-288 — Atomic Book bootstrap

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `audit`, `platform/offline-sync`.
- Original destination: Books owns lifecycle, Tenancy initial ownership, Identity/Security key policy, Application orchestrates, Database commits bootstrap atomically or uses recoverable intent.
- Original acceptance: Failure at each step leaves no usable partial Book; retry returns original outcome; encrypted profile requires valid key evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-289 — Owner promotion and membership transition authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `security`, `application`, `platform/offline-sync`, `adapters/database`, `audit`.
- Original destination: Tenancy owns owner transitions and ADR-010 last-owner rule; Security and Application enforce authorised transition; Offline Sync replicates it, Database compares membership revision.
- Original acceptance: Test admin promotion, concurrent revocation, owner transfer and duplicate memberships against approved policy; no implicit privilege escalation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-290 — Invitation acceptance and key availability

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `platform/offline-sync`, `audit`.
- Original destination: Tenancy owns invitation state; Identity/Security own recipient-bound key evidence; Application coordinates activation and Database atomic transition; Offline Sync delivers encrypted material.
- Original acceptance: Missing or invalid key does not activate an encrypted membership; retries recover receipt; concurrent acceptance/revocation has defined outcome.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-291 — Device enrolment and revocation evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `platform/tenancy`, `security`, `platform/offline-sync`, `application`, `adapters/database`, `audit`.
- Original destination: Identity owns device credential evidence; Tenancy membership; Security enrolment policy; Offline Sync replication cursor; Database and Application coordinate durable registration.
- Original acceptance: Bind device to authenticated principal and Book, prove credential and revocation checks, atomic enrolment receipt; no duplicate enrolment on retry.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-292 — Membership departure and audit atomicity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `security`, `adapters/database`, `platform/offline-sync`, `audit`, `application`.
- Original destination: Tenancy owns revocation and last-owner policy; Security invalidates access evidence; Database commits transition and audit intent; Offline Sync handles revocation propagation.
- Original acceptance: Crash between transition and evidence cannot lose audit; stale device cannot commit after revocation under defined offline policy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-293 — Strict sync pagination contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`, `application`.
- Original destination: Offline Sync owns cursor semantics; Database indexed seek; Runtime configurable resource budgets; Application validates request contract. Preserve compatible defaults under ADR-004.
- Original acceptance: Reject malformed/fractional limits under versioned contract; stable cursor and no skipped or repeated entries during concurrent writes; bounded memory.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-294 — Verified request actor context

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `platform/identity`, `application`, `security`.
- Original destination: Platform Identity verifies credentials; Application accepts authenticated actor context; API translates trusted ingress evidence, never raw client assertions. Preserve missing-header refusals.
- Original acceptance: Test direct, gateway and local ingress with spoofed, absent, expired and valid identity evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-295 — Path-target Book authorisation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `platform/tenancy`, `application`, `security`.
- Original destination: Tenancy owns target membership policy; Application enforces operation-specific invitation/bootstrap exceptions; API resolves target before enforcement.
- Original acceptance: Test conflicting header/path Books, invited and revoked actors, and legitimate invitation acceptance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-296 — Internal pagination cursor provenance

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/database`, `security`.
- Original destination: API pagination owns cursor validation and binding to actor, Book, query and snapshot; Database performs indexed seek. Preserve published pagination contract.
- Original acceptance: Reject forged, cross-Book and incompatible cursors; verify stable complete traversal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-297 — Public errors and protected diagnostics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `runtime`, `security`, `adapters/database`.
- Original destination: API maps typed errors to stable public envelope; Runtime and Security govern redacted protected diagnostics and correlation IDs.
- Original acceptance: Inject backend faults; verify no credentials, private records or internal connection details in public responses.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-298 — Explicit backend capability selection

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `runtime`, `adapters/database`, `application`.
- Original destination: Runtime owns explicit deployment profile and readiness; Database exposes capabilities; API composition refuses unsupported financial writes. Preserve legacy read/migration access.
- Original acceptance: Test wrong extension, unavailable backend, legacy file and required atomic-write capability; no silent downgrade.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-299 — Complete legacy migration enumeration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/database`, `runtime`, `audit`.
- Original destination: Database owns complete snapshot export/import and manifest verification; Runtime coordinates resumable migration; Audit verifies counts and commitments.
- Original acceptance: Migrate datasets exceeding 100000 records; verify all records, edges and financial commitments or explicitly refuse incomplete export.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

## OVL-300 — Migration readiness and source retention

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/database`, `runtime`, `audit`, `application`.
- Original destination: Database owns durable migration state and verified restoration; Runtime gates readiness and recovery; API exposes explicit migration status. Never declare an unverified destination authoritative.
- Original acceptance: Inject failures at export, restore, verification and rename; retry safely, preserve source, prevent partial destination writes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.


## Revision 3 — controlling admission rules
All prior proposed trees are inventories, not implementation approvals. Where earlier text conflicts, this revision controls. No generic algorithm may be implemented locally merely because the Common target API is not yet available. Record a dependency gap and wait for the canonical owner; do not create a fallback. All new specialist models require source-level semantic comparison and consumer verification.

See `specifications/`, `verification/` and `reconciliation/` at the calculations root.

## Revision 4 — mandatory semantic admission gate

All existing and proposed paths are inventory, not implementation authorization. Before implementing any model, compare normalized equations, types, algorithms, validation, conversions and error contracts against existing **and planned** Common capabilities and all domain owners. Delegate equivalent functionality; register absent canonical APIs as dependency gaps, never local fallbacks. Relocate business policy and state operations with consumer compatibility. Only distinct pure specialist compositions may be retained, and only after evidence-backed approval. No candidate below is certified non-duplicative. Generic solvers, statistics, units, time-series, interval arithmetic and valuation remain with their canonical owners. See `reconciliation/SPECIALIST-MODEL-ADMISSION.md` and `reconciliation/SEMANTIC-DUPLICATION-AUDIT.md` relative to the calculations root. All prior finding obligations remain open unless individually evidenced.


## Revision 5 — controlling mathematical admission
No new generic algorithm, shared type, solver, conversion, or fallback is authorised here. Compare existing and planned Common capabilities before admission; unresolved ownership or missing canonical API blocks implementation. Accounting and domains supply policy and interpret results; no state access or posting. All 300 finding obligations remain open unless individually evidenced. See the Revision 5 specification index in README.md.


## Revision 9 controlling valuation boundary

Common Valuation owns economic measurement and valuation-specific model semantics, including specialist valuation, calibration, scenarios, sensitivity and uncertainty. Delegate these capabilities; do not introduce competing models. Risk assumptions and accounting treatment remain with their authoritative owners. Earlier proposed paths are inventories only, not implementation authorisation. See `reconciliation/VALUATION-DESIGN-COMPARISON.md` (relative to Calculations root). Preserve interfaces and record missing Common APIs as blockers.


## Revision 10 controlling Statistics boundary

Common Statistics owns generic forecasting, regression, probability, simulation, sampling, optimisation, linear algebra and statistical validation. Delegate these capabilities; no competing implementation or fallback. Domain-specific formulations require distinct ownership evidence. Earlier proposed paths are migration inventories, not approved implementation targets. See `reconciliation/STATISTICS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 11 controlling actuarial boundary

Common Actuarial owns specialist actuarial models, including insurance, pensions, employee benefits, mortality, reserving, calibration and life-contingent mathematics. Common Statistics owns general probability and survival statistics; Financial Mathematics owns reusable discounting. No independent actuarial implementation or fallback is authorised. Any actuarial capability in this document is a migration candidate only; delegate to the canonical owner. Missing canonical APIs block migration; preserve consumers and feature coverage. Earlier proposed paths are inventories, not implementation approval. See `reconciliation/ACTUARIAL-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 13 controlling classification boundary

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only.  See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Apply this boundary wherever instrument-related inputs or algorithms appear; preserve earlier paths as migration inventory only.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Apply the boundary to any market-dependent proposed function; otherwise no new market-data dependency is required.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 96 - individual findings
OVL-001 through OVL-030 have individual design dispositions and acceptance vectors in `reconciliation/FINDINGS-001-030.md`. All remain open. No external crate changes authorised.


## Revision 97 — Findings 031–060
See `reconciliation/FINDINGS-031-060.md` for individual original requirements, ownership, numerical tests and migration gates. Cumulative design review: 60/300; formally closed: 0. Common and Domains remain frozen.


### Revision 98 — OVL-061–090
See `reconciliation/FINDINGS-061-090.md` for individual decisions and acceptance gates. Protect target costing, inventory costing, assurance sampling and R&D credit arithmetic pending canonical equivalence. No ledger authority, independent FX table or statutory policy. 90 findings individually reviewed; none closed.


## Revision 99 — OVL-091–120
120/300 findings individually reviewed at design level; zero closed. See `reconciliation/FINDINGS-091-120.md`. OVL-116 requires canonical delegation across all consumers; missing APIs block migration. Runtime, Application, Ledger Services and platform authority remain external. No source changes authorised.


## Revision 100 reconciliation
OVL-121 through OVL-150 individually reviewed in reconciliation/FINDINGS-121-150.md. Exact Money and wire parity required; no infrastructure or security authority. Goodwill allocation and contractual cash-flow tests protected pending migration; scenario-weighted ECL composition candidate in Market Risk. All findings remain open.


## Revision 101 — findings 151–180
See `reconciliation/FINDINGS-151-180.md` for individual original requirements, decisions and acceptance gates. 180/300 design reviews; zero closures. Fair value and effective interest delegate to Common; provision, revenue and deferred tax recognition remain Accounting responsibilities. Protect existing specialised allocation and estimation until equivalence. No storage, writer, identity or runtime exceptions for Calculations. Resolved graph and numerical tests remain unverified.


## Revision 102 reconciliation
OVL-181–210 individually reviewed in reconciliation/FINDINGS-181-210.md. Preserve Banking rate authority under existing ADR; Common Market Data observations and Financial Mathematics conversion are distinct. No silent precision coercion, period closure prerequisite, or industry thresholds. Independent Rust vectors and separate dependency safety review required. Canonical index keys do not authorise physical path renaming. All findings remain open.


## Revision 103 — OVL-211–240
See `reconciliation/FINDINGS-211-240.md` for 30 individual indirect reviews. Calculations excludes commitment, receipt, reversal, draft, account and period lifecycle authority. Cash-gap composition uses supplied operands only; depreciation and prepayment arithmetic delegate to canonical Common APIs. No findings closed; 240/300 design-reviewed.


## Revision 104 — Findings OVL-241–270
See `reconciliation/FINDINGS-241-270.md` for 30 individual dispositions and acceptance gates. 270/300 individually reviewed; zero formally closed. Preserve exact Money, explicit allocation residuals, complete supplied populations and checked integer arithmetic. Calendar and Financial Mathematics remain canonical; no restoration, depreciation lifecycle, replication, persistence, tenancy or commitment authority enters Calculations. All migration gates remain pending.


## Revision 105 — final individual findings batch
OVL-271–300 individually reviewed in reconciliation/FINDINGS-271-300.md. All 300 design reviews now recorded across ten batches; zero formally closed. Preserve complete numerical populations, typed errors, immutable inputs, explicit resource budgets and feature-preserving migration. No database, security, tenancy or runtime authority enters Calculations. Final master conflict review and implementation readiness assessment remain pending.


## TRUST design upgrade: implementation handoff

Preserve prior finding identifiers and dispositions. Proposed conformance cases are not closure; reconcile each against exact source blob and independently executed numerical evidence.

See [repository adoption and verification](../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.
