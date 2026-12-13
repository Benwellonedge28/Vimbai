# Vimbai — Master Architectural Reconciliation

**Status:** Working draft, pending approval and completion of repository audit  
**Repository:** Benwellonedge28/Vimbai  
**Evidence baseline:** `ed207525a2c1f32eebb9f021ac54d264f00c1562`  
**Proposed repository location:** `docs/architecture/MASTER-ARCHITECTURAL-RECONCILIATION.md`  
**Scope:** OVL-001–OVL-300; subsequent findings shall extend this register.  
**Target:** D4 design readiness; implementation separately authorised.

## 1. Authority and change control

This document records the preceding architectural audit and proposes controlling reconciliation decisions. It does not certify implementation readiness or supersede approved ADRs without reconciliation and approval. Source observations are from selected sections at the pinned baseline, not a fresh exhaustive audit. No tests were executed. All ownership decisions below are proposed until approved.

Only design documents identified by this register may be rewritten during the design phase. Preserve valid requirements, exact monetary arithmetic, Safe Rust, offline-first operation, sovereignty, privacy, extensibility, deterministic behaviour, resilience, accessibility and independent verification. Do not modify source, manifests, lockfiles, schemas or executable tests during this phase. Do not create a second ledger. Ledger Core remains pure and store-free; database adapters execute durable transactions; Accounting owns recognition; Application orchestrates cross-domain operations. Do not introduce domain-to-domain dependencies contrary to existing dependency rules.

## 2. Reading the register

Each numbered entry records evidence, proposed destination/authority, affected design documents and future acceptance criteria. Paths are relative to `rust/crates/` unless otherwise stated. Design references use component keys resolved in section 4. Calculation packages without a verified design filename are marked discovery-required rather than assigned invented filenames. Every entry starts with design status **pending** and implementation status **deferred**. Priority P0 denotes potential financial/security integrity or false-success risks; P1 correctness and ownership; P2 structural consolidation. Priorities are provisional until production reachability is verified.

## 3. Reconciliation register

### OVL-001 — Identity duplicate designs

- Priority: P1 (provisional).
- Evidence: domains/identity/DOMAINS-IDENTITY-DESIGN.md; IDENTITY-DESIGN.md.
- Proposed reconciliation and destination: Merge canonical domain identity specification; platform Identity authenticates operators, domain Identity owns economic parties.
- Design rewrite keys: `identity`, `platform/identity`.
- Future implementation acceptance: One canonical domain design preserves unique requirements; no domain identity authentication engine.
- Status: design pending; implementation deferred.

### OVL-002 — Payroll and HR

- Priority: P1 (provisional).
- Evidence: domains/payroll/src/benefits.rs: benefit plans, enrolment and leave accrual.
- Proposed reconciliation and destination: HR owns workforce plans and leave quantities; Payroll values remuneration; Accounting recognises.
- Design rewrite keys: `payroll`, `human_resources`, `accounting`.
- Future implementation acceptance: One enrolment and leave authority; monetary payroll consumes verified facts.
- Status: design pending; implementation deferred.

### OVL-003 — Tax obligations

- Priority: P0 (provisional).
- Evidence: domains/accounting/src/tax.rs; domains/taxation/src/accounting.rs: parallel tax views, name matching, first rate, reversal omissions.
- Proposed reconciliation and destination: Taxation determines statutory obligations; Accounting owns recognised balances.
- Design rewrite keys: `accounting`, `taxation`.
- Future implementation acceptance: Reconcile statutory and posted balances with effective dates, reversals and provenance.
- Status: design pending; implementation deferred.

### OVL-004 — Procurement and Purchases

- Priority: P1 (provisional).
- Evidence: Procurement, Purchases and Logistics design scope conflicts.
- Proposed reconciliation and destination: Procurement owns sourcing; Purchases orders and acquisition; Contracts agreements; Payables obligations; Inventory receipt.
- Design rewrite keys: `procurement`, `purchases`, `logistics`, `contracts`, `payables`, `inventory`.
- Future implementation acceptance: One order lifecycle and explicit fulfilment contracts.
- Status: design pending; implementation deferred.

### OVL-005 — Transport and Logistics

- Priority: P1 (provisional).
- Evidence: Transport and Logistics design scopes.
- Proposed reconciliation and destination: Transport owns carriage, fleet and trips; Logistics shipments and distribution; Maintenance condition; Assets register.
- Design rewrite keys: `transport`, `logistics`, `maintenance`, `assets`.
- Future implementation acceptance: No duplicate trip or consignment authority.
- Status: design pending; implementation deferred.

### OVL-006 — Assets inventory

- Priority: P1 (provisional).
- Evidence: domains/assets/src/inventory.rs: inventory valuation and sales margin.
- Proposed reconciliation and destination: Inventory owns stock; migrate asset inventory functionality to Inventory and canonical costing.
- Design rewrite keys: `assets`, `inventory`, `costing`.
- Future implementation acceptance: Asset register no longer maintains competing stock balances.
- Status: design pending; implementation deferred.

### OVL-007 — Inventory valuation

- Priority: P0 (provisional).
- Evidence: domains/assets/src/inventory.rs: float arithmetic, FIFO/LIFO/weighted average, oversell checks not established.
- Proposed reconciliation and destination: Inventory cost layers; Costing allocation; Accounting measurement policy; canonical calculation.
- Design rewrite keys: `assets`, `inventory`, `costing`, `accounting`.
- Future implementation acceptance: Exact quantities and amounts; framework-specific methods; reject invalid stock movements.
- Status: design pending; implementation deferred.

### OVL-008 — Equity and Ownership

- Priority: P1 (provisional).
- Evidence: domains/equity/src/issued_share_capital.rs: shareholder and issuance records.
- Proposed reconciliation and destination: Ownership legal interests; Equity capital instruments and issuance; Accounting recognition.
- Design rewrite keys: `equity`, `ownership`, `accounting`.
- Future implementation acceptance: One ownership register and linked issuance facts.
- Status: design pending; implementation deferred.

### OVL-009 — Partnerships and Ownership

- Priority: P1 (provisional).
- Evidence: domains/partnerships/src/agreement.rs: partners and derived capital.
- Proposed reconciliation and destination: Partnerships lifecycle and allocations; Contracts agreements; Ownership interests; Accounting capital.
- Design rewrite keys: `partnerships`, `contracts`, `ownership`, `accounting`.
- Future implementation acceptance: No competing legal ownership or recognised capital balances.
- Status: design pending; implementation deferred.

### OVL-010 — Finance investment monitoring

- Priority: P1 (provisional).
- Evidence: domains/finance/src/investment_monitoring.rs: holdings, portfolios, performance.
- Proposed reconciliation and destination: Investment owns holdings and portfolio performance; Finance decision support.
- Design rewrite keys: `finance`, `investment`.
- Future implementation acceptance: Single holdings authority; Finance consumes it.
- Status: design pending; implementation deferred.

### OVL-011 — Treasury debt

- Priority: P1 (provisional).
- Evidence: domains/treasury/src/debt_management.rs: loan records and supplied balance.
- Proposed reconciliation and destination: Liabilities owns debt and schedules; Treasury funding and liquidity.
- Design rewrite keys: `treasury`, `liabilities`.
- Future implementation acceptance: Debt balances reconcile to authoritative obligations.
- Status: design pending; implementation deferred.

### OVL-012 — Bank reconciliation

- Priority: P0 (provisional).
- Evidence: domains/banking/src/reconciliation.rs; domains/accounting/src/bank_reconciliation.rs: competing matching rules.
- Proposed reconciliation and destination: Banking owns reconciliation; Accounting provides posted cash facts and adjustments.
- Design rewrite keys: `banking`, `accounting`.
- Future implementation acceptance: One matching authority, explicit tolerances, complete scoped data and historical migration.
- Status: design pending; implementation deferred.

### OVL-013 — Debentures

- Priority: P1 (provisional).
- Evidence: domains/equity/src/debentures.rs candidate from design; body unverified.
- Proposed reconciliation and destination: Liabilities debt; Equity conversion; Treasury funding; Accounting classification.
- Design rewrite keys: `equity`, `liabilities`, `treasury`, `accounting`.
- Future implementation acceptance: Verify source before migration; no duplicate debt register.
- Status: design pending; implementation deferred.

### OVL-014 — Equity journal preparation

- Priority: P1 (provisional).
- Evidence: domains/equity/src/issued_share_capital.rs: account resolution and nominal value constant.
- Proposed reconciliation and destination: Equity supplies issuance facts; Accounting prepares recognition; Ledger Services resolves accounts.
- Design rewrite keys: `equity`, `accounting`, `kernel/ledger-services`.
- Future implementation acceptance: No hardcoded nominal value or competing posting contract.
- Status: design pending; implementation deferred.

### OVL-015 — Finance and Treasury

- Priority: P1 (provisional).
- Evidence: Design scope overlap.
- Proposed reconciliation and destination: Finance planning and feasibility; Treasury liquidity, funding and exposure.
- Design rewrite keys: `finance`, `treasury`.
- Future implementation acceptance: Distinct planning and operational funding contracts.
- Status: design pending; implementation deferred.

### OVL-016 — Insurance and Pensions

- Priority: P1 (provisional).
- Evidence: Design scope: retirement and social insurance.
- Proposed reconciliation and destination: Insurance contracts and coverage; Pensions entitlements and retirement administration.
- Design rewrite keys: `insurance`, `pensions`.
- Future implementation acceptance: Explicit pension insurance integration without duplicate entitlement records.
- Status: design pending; implementation deferred.

### OVL-017 — Finance insurance claims

- Priority: P0 (provisional).
- Evidence: domains/finance/src/insurance_claims.rs: claim records and caller-supplied coverage.
- Proposed reconciliation and destination: Insurance owns claims and settlement using authoritative policy terms.
- Design rewrite keys: `finance`, `insurance`.
- Future implementation acceptance: No competing claim register or unverified settlement terms.
- Status: design pending; implementation deferred.

### OVL-018 — Pension measurement

- Priority: P0 (provisional).
- Evidence: calculations/equity_payroll/src/pension.rs; calculations/group_accounting/src/pension.rs: parallel requests; zero actual return treated as missing.
- Proposed reconciliation and destination: Canonical pension accounting measurement; Actuarial models; Pensions facts; Accounting recognition.
- Design rewrite keys: `pensions`, `accounting`, `common/actuarial`, `calculations/equity_payroll`, `calculations/group_accounting`.
- Future implementation acceptance: Distinguish zero from absent; exact amounts; equivalent verified calculations.
- Status: design pending; implementation deferred.

### OVL-019 — Compliance risk register

- Priority: P1 (provisional).
- Evidence: domains/compliance/src/risks.rs: risk records and fixed scoring.
- Proposed reconciliation and destination: Risk owns risk register and methodology; Compliance obligations and assessments.
- Design rewrite keys: `compliance`, `risk`.
- Future implementation acceptance: One risk register and versioned scoring policy.
- Status: design pending; implementation deferred.

### OVL-020 — Audit and Compliance

- Priority: P1 (provisional).
- Evidence: domains/audit/src/compliance.rs; domains/compliance/src/regulation.rs.
- Proposed reconciliation and destination: Compliance operational assessments; Audit independent assurance.
- Design rewrite keys: `audit`, `compliance`.
- Future implementation acceptance: No fabricated compliance from empty assessments; independent evidence retained.
- Status: design pending; implementation deferred.

### OVL-021 — Audit and Security evidence

- Priority: P1 (provisional).
- Evidence: Audit event and snapshot hashing; Security access evidence; competing persistence unconfirmed.
- Proposed reconciliation and destination: Security owns access decisions; Audit assurance; Ledger Core financial integrity; shared crypto primitives.
- Design rewrite keys: `audit`, `security`, `kernel/ledger-core`.
- Future implementation acceptance: Typed evidence provenance and independent verification; verify persistence overlap.
- Status: design pending; implementation deferred.

### OVL-022 — Sovereign treasury

- Priority: P1 (provisional).
- Evidence: domains/treasury/src/sovereign_treasury.rs: fiscal positions and debt records.
- Proposed reconciliation and destination: Public Finance fiscal position; Treasury liquidity; Liabilities debt; Budgeting appropriations.
- Design rewrite keys: `treasury`, `public_finance`, `liabilities`, `budgeting`.
- Future implementation acceptance: No competing sovereign debt or fiscal register.
- Status: design pending; implementation deferred.

### OVL-023 — Fund accounting

- Priority: P0 (provisional).
- Evidence: domains/accounting/src/fund_accounting.rs; domains/npo/src/npo.rs: competing funds and transactions.
- Proposed reconciliation and destination: Accounting financial fund authority; NPO donor restrictions; Public Finance statutory restrictions.
- Design rewrite keys: `accounting`, `npo`, `public_finance`.
- Future implementation acceptance: One recognised fund balance; migrate restrictions and historical transactions.
- Status: design pending; implementation deferred.

### OVL-024 — NPO budgets

- Priority: P1 (provisional).
- Evidence: domains/npo/src/npo.rs: NPO_BUDGET and NPO_BUDGET_LINE.
- Proposed reconciliation and destination: Budgeting owns budget versions; NPO programme context.
- Design rewrite keys: `npo`, `budgeting`.
- Future implementation acceptance: One budget authority.
- Status: design pending; implementation deferred.

### OVL-025 — NPO assurance

- Priority: P1 (provisional).
- Evidence: domains/npo/src/npo.rs: NPO_AUDIT_REPORT and NPO_INTERNAL_CONTROL.
- Proposed reconciliation and destination: Audit assurance; Compliance control obligations; NPO context.
- Design rewrite keys: `npo`, `audit`, `compliance`.
- Future implementation acceptance: No competing audit or control lifecycle.
- Status: design pending; implementation deferred.

### OVL-026 — NPO projects

- Priority: P1 (provisional).
- Evidence: domains/npo/src/npo.rs: NPO_PROJECT, NPO_PROGRAM, NPO_PROGRAM_METRIC.
- Proposed reconciliation and destination: Projects owns project execution; NPO programmes and mission outcomes.
- Design rewrite keys: `npo`, `projects`.
- Future implementation acceptance: Linked programme/project identities and no duplicate project state.
- Status: design pending; implementation deferred.

### OVL-027 — NPO volunteers

- Priority: P1 (provisional).
- Evidence: domains/npo/src/npo.rs: NPO_VOLUNTEER_RECORD.
- Proposed reconciliation and destination: HR owns workforce and volunteer administration; NPO programme assignments.
- Design rewrite keys: `npo`, `human_resources`.
- Future implementation acceptance: Single volunteer identity and service history.
- Status: design pending; implementation deferred.

### OVL-028 — NPO statements and assets

- Priority: P0 (provisional).
- Evidence: domains/npo/src/npo.rs: statements, incomplete liabilities and depreciation.
- Proposed reconciliation and destination: Accounting financial statements; Assets register; NPO mission metrics; Reporting composition.
- Design rewrite keys: `npo`, `assets`, `accounting`, `reporting`.
- Future implementation acceptance: Statements derive from recognised facts and reconcile; no fabricated balances.
- Status: design pending; implementation deferred.

### OVL-029 — Forecasting

- Priority: P1 (provisional).
- Evidence: Analytics, Finance and Budgeting design scopes.
- Proposed reconciliation and destination: Statistics models; Budgeting plans; Analytics interpretation; Finance decisions; Treasury cash forecast; Risk stress.
- Design rewrite keys: `analytics`, `finance`, `budgeting`, `treasury`, `risk`, `common/statistics`.
- Future implementation acceptance: One model implementation per methodology; distinct scenario ownership.
- Status: design pending; implementation deferred.

### OVL-030 — Automation and Workflow

- Priority: P1 (provisional).
- Evidence: domains/automation/src/engine.rs; domains/workflow/src/lib.rs: execution state and rollback records.
- Proposed reconciliation and destination: Automation triggers; Workflow process and compensation; Runtime execution; Application orchestration.
- Design rewrite keys: `automation`, `workflow`, `platform/events`, `runtime`.
- Future implementation acceptance: Actual execution evidence; no simulated compensation success.
- Status: design pending; implementation deferred.

### OVL-031 — Budget profit and loss

- Priority: P1 (provisional).
- Evidence: domains/budgeting/src/profit_loss.rs: fixed tax default and ratio semantics.
- Proposed reconciliation and destination: Accounting actuals; Budgeting forecasts; Analytics variance; Taxation tax policy.
- Design rewrite keys: `budgeting`, `accounting`, `analytics`, `taxation`.
- Future implementation acceptance: Actuals and forecasts clearly separated; applicable tax assumptions explicit.
- Status: design pending; implementation deferred.

### OVL-032 — Discounts and pricing

- Priority: P1 (provisional).
- Evidence: domains/invoicing/src/discounts.rs; domains/costing/src/price_reduction.rs.
- Proposed reconciliation and destination: Catalogue offers and promotions; Sales negotiated price; Invoicing application; Costing feasibility.
- Design rewrite keys: `catalogue`, `sales`, `invoicing`, `costing`.
- Future implementation acceptance: One promotion policy with exact invoice application.
- Status: design pending; implementation deferred.

### OVL-033 — Common and domain Contracts

- Priority: P1 (provisional).
- Evidence: Design scope overlap.
- Proposed reconciliation and destination: Common typed contract primitives; domain Contracts lifecycle.
- Design rewrite keys: `contracts`, `common/contracts`.
- Future implementation acceptance: No lifecycle persistence in Common.
- Status: design pending; implementation deferred.

### OVL-034 — Departmental accounting

- Priority: P1 (provisional).
- Evidence: domains/accounting/src/departments.rs: department and allocation records.
- Proposed reconciliation and destination: Departmental hierarchy; Costing allocation; Accounting recognition.
- Design rewrite keys: `departmental`, `costing`, `accounting`.
- Future implementation acceptance: One hierarchy and one allocation authority.
- Status: design pending; implementation deferred.

### OVL-035 — Department allocation

- Priority: P0 (provisional).
- Evidence: domains/accounting/src/departments.rs: ignored included departments, equal allocation defaults, repeat replacement.
- Proposed reconciliation and destination: Costing canonical allocation; Departmental supplies drivers; Accounting recognises.
- Design rewrite keys: `departmental`, `costing`, `accounting`, `budgeting`.
- Future implementation acceptance: Conserve totals, validate drivers, prevent duplicate allocation and require commitment evidence.
- Status: design pending; implementation deferred.

### OVL-036 — Backup placeholder

- Priority: P0 (provisional).
- Evidence: domains/data/src/backup.rs: zero size, metadata hash, no copied bytes.
- Proposed reconciliation and destination: Data policy and catalogue; adapters actual snapshots; infrastructure archive; Runtime execution.
- Design rewrite keys: `data`, `adapters`, `infrastructure`, `runtime`.
- Future implementation acceptance: Restore verified bytes and financial integrity; no metadata-only success.
- Status: design pending; implementation deferred.

### OVL-037 — ETL placeholder

- Priority: P0 (provisional).
- Evidence: domains/data/src/pipelines.rs: completed steps with zero processing.
- Proposed reconciliation and destination: Data transformation and lineage; Runtime execution; Workflow approvals; Automation triggers.
- Design rewrite keys: `data`, `automation`, `workflow`, `runtime`.
- Future implementation acceptance: Completion requires actual processed records and execution evidence.
- Status: design pending; implementation deferred.

### OVL-038 — Benchmark percentile

- Priority: P1 (provisional).
- Evidence: domains/analytics/src/benchmarking.rs: percentile can exceed 100.
- Proposed reconciliation and destination: Statistics canonical percentile; Analytics interpretation.
- Design rewrite keys: `analytics`, `common/statistics`.
- Future implementation acceptance: Bounded valid percentiles and documented ranking semantics.
- Status: design pending; implementation deferred.

### OVL-039 — Environmental financial boundaries

- Priority: P1 (provisional).
- Evidence: Environmental, Assets, Liabilities design scope.
- Proposed reconciliation and destination: Environmental operational facts; Assets recognised assets; Liabilities obligations; Accounting recognition.
- Design rewrite keys: `environmental`, `assets`, `liabilities`, `accounting`.
- Future implementation acceptance: No competing recognised balances.
- Status: design pending; implementation deferred.

### OVL-040 — Bad debts

- Priority: P0 (provisional).
- Evidence: domains/accounting/src/bad_debts.rs (exact filename to reverify); Receivables bad-debt records.
- Proposed reconciliation and destination: Receivables operational writeoff; Accounting recognition; Ledger Core validation.
- Design rewrite keys: `receivables`, `accounting`, `kernel/ledger-core`.
- Future implementation acceptance: Operation identity not debtor/day; verified writeoff and recovery commitment.
- Status: design pending; implementation deferred.

### OVL-041 — Doubtful debts

- Priority: P1 (provisional).
- Evidence: Receivables doubtful.rs: fixed rates and thresholds; grade relaxation.
- Proposed reconciliation and destination: Receivables exposures; Risk assessment; Accounting allowance.
- Design rewrite keys: `receivables`, `risk`, `accounting`.
- Future implementation acceptance: Versioned assumptions, explicit grade transitions and reconciled allowance.
- Status: design pending; implementation deferred.

### OVL-042 — Billing and entitlements

- Priority: P1 (provisional).
- Evidence: domains/invoicing/src/billing.rs: fixed plans and prices, preview ignores stored plan.
- Proposed reconciliation and destination: Catalogue customer offerings; Invoicing billing; Monetization platform entitlements.
- Design rewrite keys: `invoicing`, `catalogue`, `platform/monetization`, `receivables`.
- Future implementation acceptance: Separate customer subscriptions from platform subscriptions; actual plan terms used.
- Status: design pending; implementation deferred.

### OVL-043 — POS commitment

- Priority: P0 (provisional).
- Evidence: domains/payments/src/pos.rs: zero inventory reconciliation, caller marks synced.
- Proposed reconciliation and destination: Payments evidence; Application orchestrates Sales, Inventory, Receivables, Taxation, Accounting.
- Design rewrite keys: `payments`, `sales`, `inventory`, `receivables`, `taxation`, `accounting`, `application`.
- Future implementation acceptance: No success without verified financial commitment; no custody or direct money transfer.
- Status: design pending; implementation deferred.

### OVL-044 — Multimodal and Documents

- Priority: P1 (provisional).
- Evidence: domains/multimodal/src/capture.rs: capture/correction records.
- Proposed reconciliation and destination: Multimodal recognition candidates; Documents lifecycle; Data migration.
- Design rewrite keys: `multimodal`, `platform/documents`, `data`.
- Future implementation acceptance: One document lifecycle with traceable recognition evidence.
- Status: design pending; implementation deferred.

### OVL-045 — Multimodal and Intelligence

- Priority: P1 (provisional).
- Evidence: capture.rs: external recognition response; no actual recognition established.
- Proposed reconciliation and destination: Multimodal extraction; Intelligence reasoning; Runtime execution.
- Design rewrite keys: `multimodal`, `platform/intelligence`, `runtime`.
- Future implementation acceptance: Actual recognition and provenance; no fabricated confidence.
- Status: design pending; implementation deferred.

### OVL-046 — Trade boundaries

- Priority: P1 (provisional).
- Evidence: Trade, Sales, Purchases and Procurement design scopes.
- Proposed reconciliation and destination: Trade customs, origin and import/export; existing order authorities retained.
- Design rewrite keys: `trade`, `sales`, `purchases`, `procurement`, `logistics`, `taxation`.
- Future implementation acceptance: No duplicate order or shipment authority.
- Status: design pending; implementation deferred.

### OVL-047 — Trade finance

- Priority: P1 (provisional).
- Evidence: domains/finance/src/trade_finance.rs: fixed fees and risk thresholds.
- Proposed reconciliation and destination: Finance instruments; Trade commercial evidence; Risk assessment.
- Design rewrite keys: `finance`, `trade`, `risk`.
- Future implementation acceptance: Versioned terms and risk methodology; no status-only settlement.
- Status: design pending; implementation deferred.

### OVL-048 — Time value and DCF

- Priority: P1 (provisional).
- Evidence: calculations/capital_valuation/src/time_value.rs; dcf.rs: float amounts and defaults.
- Proposed reconciliation and destination: Financial Math canonical time value; Valuation methods; Finance decisions.
- Design rewrite keys: `common/financial_math`, `common/valuation`, `finance`, `calculations/capital_valuation`.
- Future implementation acceptance: Exact monetary boundaries, explicit compounding and terminal value assumptions.
- Status: design pending; implementation deferred.

### OVL-049 — IRR

- Priority: P1 (provisional).
- Evidence: calculations/capital_valuation/src/irr.rs; domains/finance/src/internal_rate_return.rs: competing solvers and negative rate scaling.
- Proposed reconciliation and destination: Financial Math canonical solver.
- Design rewrite keys: `common/financial_math`, `finance`, `calculations/capital_valuation`.
- Future implementation acceptance: Multiple roots, no-solution, irregular dates and negative rates correctly represented.
- Status: design pending; implementation deferred.

### OVL-050 — Option valuation

- Priority: P1 (provisional).
- Evidence: Treasury FX and Market Risk options: overlapping Black–Scholes; full comparison pending.
- Proposed reconciliation and destination: Valuation pricing; Statistics probability; Market Data observations; Risk exposure.
- Design rewrite keys: `common/valuation`, `common/statistics`, `common/market_data`, `treasury`, `risk`, `calculations/treasury_fx`, `calculations/market_risk`.
- Future implementation acceptance: Canonical pricing and Greeks with verified formulas and units.
- Status: design pending; implementation deferred.

### OVL-051 — Normal distribution

- Priority: P2 (provisional).
- Evidence: common/src/normal.rs already shared.
- Proposed reconciliation and destination: Statistics owns reusable probability primitives; Valuation pricing consumes.
- Design rewrite keys: `common/statistics`, `common/valuation`, `calculations/market_risk`.
- Future implementation acceptance: Preserve intentional reuse; no second production normal CDF.
- Status: design pending; implementation deferred.

### OVL-052 — FX and currency

- Priority: P1 (provisional).
- Evidence: common/src/fx.rs: translation policy mixed with conversion.
- Proposed reconciliation and destination: Currency identity and conversion; Market Data rates; Accounting IAS 21 policy.
- Design rewrite keys: `common/currency`, `common/market_data`, `accounting`, `treasury`, `risk`.
- Future implementation acceptance: Historical and fair-value dates distinguished; provenance retained.
- Status: design pending; implementation deferred.

### OVL-053 — Calendar

- Priority: P1 (provisional).
- Evidence: common/src/dates.rs: initial validation permits invalid civil dates.
- Proposed reconciliation and destination: Calendar canonical civil and business dates; Runtime clock; Accounting periods.
- Design rewrite keys: `common/calendar`, `accounting`, `runtime`.
- Future implementation acceptance: Reject invalid dates; version holidays and recurrence.
- Status: design pending; implementation deferred.

### OVL-054 — Standards and jurisdiction

- Priority: P2 (provisional).
- Evidence: Common design scope.
- Proposed reconciliation and destination: Standards editions; Jurisdiction legal authority; Classification schemes.
- Design rewrite keys: `common/standards`, `common/jurisdiction`, `common/classification`.
- Future implementation acceptance: Versioned semantic references without duplicate registries.
- Status: design pending; implementation deferred.

### OVL-055 — Commodities and units

- Priority: P2 (provisional).
- Evidence: Common and Catalogue design scope.
- Proposed reconciliation and destination: Commodities reference identity; Units quantities; Catalogue commercial products.
- Design rewrite keys: `common/commodities`, `common/units`, `catalogue`, `inventory`, `costing`.
- Future implementation acceptance: Precise quantities and linked product identities.
- Status: design pending; implementation deferred.

### OVL-056 — Economic events

- Priority: P1 (provisional).
- Evidence: Common Economic Events and Platform Events design scope.
- Proposed reconciliation and destination: Common occurrence representation; domain lifecycle; Events delivery; Ledger Core financial integrity.
- Design rewrite keys: `common/economic_events`, `platform/events`, `kernel/ledger-core`, `accounting`.
- Future implementation acceptance: Separate event occurrence, delivery and financial commitment.
- Status: design pending; implementation deferred.

### OVL-057 — Internationalisation

- Priority: P2 (provisional).
- Evidence: Common design scope.
- Proposed reconciliation and destination: Internationalisation presentation; Currency and Calendar semantic values.
- Design rewrite keys: `common/internationalisation`, `common/currency`, `common/calendar`.
- Future implementation acceptance: Locale changes never alter authoritative values.
- Status: design pending; implementation deferred.

### OVL-058 — Common and Calculations

- Priority: P1 (provisional).
- Evidence: Specialist Common directories design-only; financial_instruments absent at baseline.
- Proposed reconciliation and destination: Common reusable primitives; Calculations specialised models; domains operational administration.
- Design rewrite keys: `common`, `calculations/*`.
- Future implementation acceptance: Inventory functions and consumers; migrate with equivalence and correctness tests; no invented existing crate.
- Status: design pending; implementation deferred.

### OVL-059 — Consolidation

- Priority: P0 (provisional).
- Evidence: calculations/group_accounting/src/consolidation.rs; ratios_statements/src/consolidation.rs: legacy fabricated parent figures.
- Proposed reconciliation and destination: Group Accounting canonical consolidation; Accounting control and recognition; Ownership legal facts.
- Design rewrite keys: `accounting`, `ownership`, `reporting`, `calculations/group_accounting`, `calculations/ratios_statements`.
- Future implementation acceptance: No fabricated parent/subsidiary facts; reconcile elimination and consolidation.
- Status: design pending; implementation deferred.

### OVL-060 — Partnership calculations

- Priority: P2 (provisional).
- Evidence: equity_payroll/src/partnership.rs buyout; group_accounting/src/partnership.rs allocation.
- Proposed reconciliation and destination: Complementary calculations; Partnerships lifecycle; Accounting recognition.
- Design rewrite keys: `partnerships`, `accounting`, `calculations/equity_payroll`, `calculations/group_accounting`.
- Future implementation acceptance: Preserve distinct buyout and profit allocation semantics.
- Status: design pending; implementation deferred.

### OVL-061 — Group tax

- Priority: P1 (provisional).
- Evidence: calculations/tax/src/group.rs; tax_reporting/src/group.rs.
- Proposed reconciliation and destination: Taxation determines group tax; Tax Reporting presents.
- Design rewrite keys: `taxation`, `reporting`, `calculations/tax`, `calculations/tax_reporting`.
- Future implementation acceptance: One tax determination with jurisdiction and effective dates.
- Status: design pending; implementation deferred.

### OVL-062 — Tax risk

- Priority: P1 (provisional).
- Evidence: tax/src/risk.rs; tax_reporting/src/risk.rs: parallel exposure scoring.
- Proposed reconciliation and destination: Taxation exposure; Risk assessment; Statistics probability; Reporting presentation.
- Design rewrite keys: `taxation`, `risk`, `reporting`, `common/statistics`, `calculations/tax`, `calculations/tax_reporting`.
- Future implementation acceptance: One exposure assessment; explicit mitigation and jurisdiction.
- Status: design pending; implementation deferred.

### OVL-063 — Labour variance

- Priority: P1 (provisional).
- Evidence: cost_accounting/src/labour_variance.rs; variance/src/labour.rs: differing idle and output semantics.
- Proposed reconciliation and destination: Variance canonical calculation; HR time; Payroll remuneration; Manufacturing output.
- Design rewrite keys: `costing`, `human_resources`, `payroll`, `manufacturing`, `calculations/cost_accounting`, `calculations/variance`.
- Future implementation acceptance: Explicit sign convention and output-scaled standards; reconcile components.
- Status: design pending; implementation deferred.

### OVL-064 — Target costing

- Priority: P1 (provisional).
- Evidence: cost_accounting/src/target_cost.rs; target_costing.rs: float conversion and fixed feasibility cap.
- Proposed reconciliation and destination: Cost Accounting canonical target cost; Costing policy.
- Design rewrite keys: `costing`, `calculations/cost_accounting`.
- Future implementation acceptance: Exact amounts and evidence-based feasibility.
- Status: design pending; implementation deferred.

### OVL-065 — Foreign operation translation

- Priority: P1 (provisional).
- Evidence: Treasury FX fx_translation.rs: incomplete CTA and float amounts.
- Proposed reconciliation and destination: Accounting IAS 21 policy; Group Accounting foreign operation translation; Treasury exposure.
- Design rewrite keys: `accounting`, `treasury`, `calculations/treasury_fx`, `calculations/group_accounting`.
- Future implementation acceptance: Distinguish remeasurement from translation; complete CTA reconciliation.
- Status: design pending; implementation deferred.

### OVL-066 — Fixed FX table

- Priority: P0 (provisional).
- Evidence: performance_measures/src/fx.rs: fixed rates despite rate date.
- Proposed reconciliation and destination: Market Data versioned observations; Currency conversion.
- Design rewrite keys: `common/market_data`, `common/currency`, `calculations/performance_measures`.
- Future implementation acceptance: Unavailable rate explicitly reported; no fabricated historical rate.
- Status: design pending; implementation deferred.

### OVL-067 — Forecast model

- Priority: P1 (provisional).
- Evidence: Budgeting forecasting.rs: fixed alpha, horizon and confidence assumptions.
- Proposed reconciliation and destination: Statistics model and diagnostics; Budgeting scenarios.
- Design rewrite keys: `budgeting`, `common/statistics`.
- Future implementation acceptance: Explicit model parameters and uncertainty; reproducible forecast.
- Status: design pending; implementation deferred.

### OVL-068 — Cash forecast

- Priority: P0 (provisional).
- Evidence: Treasury cash_forecast.rs: ignored monthly/annual recurrence and incomplete runway.
- Proposed reconciliation and destination: Treasury forecast; Calendar recurrence; Financial Math/Statistics.
- Design rewrite keys: `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`.
- Future implementation acceptance: All supported recurrences included; runway reflects net cash flows.
- Status: design pending; implementation deferred.

### OVL-069 — Legacy compatibility

- Priority: P1 (provisional).
- Evidence: Multiple calculation ports preserve defective behaviour.
- Proposed reconciliation and destination: Preserve valid contracts, not fabricated data or incorrect math; version corrections.
- Design rewrite keys: `calculations/*`, `common`, `accounting`.
- Future implementation acceptance: Compatibility fixtures and correction evidence; no silent historical rewrite.
- Status: design pending; implementation deferred.

### OVL-070 — Lease accounting

- Priority: P0 (provisional).
- Evidence: ifrs/src/lease_accounting.rs; lease_management.rs: fixed 70/30 payment split and remaining balance.
- Proposed reconciliation and destination: Contracts terms; Liabilities schedule; Assets ROU; Accounting IFRS measurement.
- Design rewrite keys: `contracts`, `liabilities`, `assets`, `accounting`, `calculations/ifrs`, `common/financial_math`.
- Future implementation acceptance: Actual amortisation and payment reconciliation; no placeholder balances.
- Status: design pending; implementation deferred.

### OVL-071 — Interim reporting

- Priority: P0 (provisional).
- Evidence: ifrs/src/interim.rs: fabricated revenue, shares and cash flow; ratios_statements/src/interim_reporting.rs.
- Proposed reconciliation and destination: Accounting actual period facts; Reporting composition; IFRS rules.
- Design rewrite keys: `accounting`, `reporting`, `calculations/ifrs`, `calculations/ratios_statements`.
- Future implementation acceptance: Any period from actual records; no fabricated comparatives or fixed tax assumptions.
- Status: design pending; implementation deferred.

### OVL-072 — Segment reporting

- Priority: P1 (provisional).
- Evidence: ifrs/src/segments.rs; ratios_statements/src/segment_reporting.rs: parallel thresholds.
- Proposed reconciliation and destination: Accounting segment determination; Departmental hierarchy; Reporting disclosures.
- Design rewrite keys: `accounting`, `departmental`, `reporting`, `costing`, `calculations/ifrs`, `calculations/ratios_statements`.
- Future implementation acceptance: Versioned IFRS thresholds, zero denominator handling and coverage checks.
- Status: design pending; implementation deferred.

### OVL-073 — Financial ratios

- Priority: P1 (provisional).
- Evidence: ratios_statements/src/ratios.rs; ratio_analysis.rs: fabricated fallback inputs.
- Proposed reconciliation and destination: Canonical ratio math; Analytics interpretation.
- Design rewrite keys: `analytics`, `reporting`, `calculations/ratios_statements`.
- Future implementation acceptance: Missing, undefined and estimated values distinguished; no fabricated EBIT or market cap.
- Status: design pending; implementation deferred.

### OVL-074 — XBRL

- Priority: P1 (provisional).
- Evidence: reporting/src/xbrl.rs; tax_reporting/src/xbrl.rs: shared required concepts but incomplete validation.
- Proposed reconciliation and destination: Standards taxonomy; Reporting composition; Accounting and Taxation facts.
- Design rewrite keys: `common/standards`, `reporting`, `accounting`, `taxation`, `calculations/reporting`, `calculations/tax_reporting`.
- Future implementation acceptance: Preserve reuse; validate taxonomy, context, duplicates, signs and reconciliation.
- Status: design pending; implementation deferred.

### OVL-075 — Advisory audit

- Priority: P1 (provisional).
- Evidence: advisory/src/audit.rs: operating margin actually expense ratio.
- Proposed reconciliation and destination: Taxation determination; Audit independent examination; canonical ratios.
- Design rewrite keys: `audit`, `taxation`, `calculations/advisory`, `calculations/ratios_statements`.
- Future implementation acceptance: Correct ratio semantics and materiality evidence.
- Status: design pending; implementation deferred.

### OVL-076 — Assurance evidence

- Priority: P1 (provisional).
- Evidence: assurance/src/evidence.rs: ignored reliability factors and required types.
- Proposed reconciliation and destination: Audit engagement; Assurance evidence calculations.
- Design rewrite keys: `audit`, `calculations/assurance`.
- Future implementation acceptance: Reliability, relevance, completeness and independence explicitly evaluated.
- Status: design pending; implementation deferred.

### OVL-077 — Credit risk and impairment

- Priority: P1 (provisional).
- Evidence: market_risk/src/credit.rs; Receivables doubtful debt; Accounting impairment; full overlap unverified.
- Proposed reconciliation and destination: Risk PD/LGD/EAD; Accounting IFRS 9 measurement; Receivables exposures.
- Design rewrite keys: `risk`, `receivables`, `accounting`, `calculations/market_risk`, `common/statistics`.
- Future implementation acceptance: Versioned scenarios and horizons; distinguish risk from recognised impairment.
- Status: design pending; implementation deferred.

### OVL-078 — R&D tax credit

- Priority: P1 (provisional).
- Evidence: tax_reporting/src/credit.rs: fixed default rates.
- Proposed reconciliation and destination: Taxation statutory eligibility and determination; Tax Reporting presentation.
- Design rewrite keys: `taxation`, `reporting`, `calculations/tax_reporting`.
- Future implementation acceptance: Effective jurisdiction and legislation; not confused with credit risk.
- Status: design pending; implementation deferred.

### OVL-079 — Inventory costing methods

- Priority: P0 (provisional).
- Evidence: performance_measures/src/inventory.rs; domains/assets/src/inventory.rs.
- Proposed reconciliation and destination: Inventory cost layers; Units quantities; Accounting framework policy; canonical calculation.
- Design rewrite keys: `inventory`, `assets`, `accounting`, `costing`, `common/units`, `calculations/performance_measures`.
- Future implementation acceptance: Fractional quantities, exact money and framework-permitted methods.
- Status: design pending; implementation deferred.

### OVL-080 — Net realisable value

- Priority: P1 (provisional).
- Evidence: performance_measures/src/realizable.rs: invalid parse becomes zero, float output.
- Proposed reconciliation and destination: Valuation arithmetic; Costing costs; Accounting write-down policy.
- Design rewrite keys: `common/valuation`, `costing`, `accounting`, `inventory`, `calculations/performance_measures`.
- Future implementation acceptance: Reject malformed amounts; exact output and documented measurement.
- Status: design pending; implementation deferred.

### OVL-081 — Account classification

- Priority: P1 (provisional).
- Evidence: kernel/ledger-services/src/double_entry.rs: fixed types and unknown credit default.
- Proposed reconciliation and destination: Accounting and Classification define semantics; Ledger Services resolves accounts.
- Design rewrite keys: `kernel/ledger-services`, `accounting`, `common/classification`.
- Future implementation acceptance: Unknown classification rejected; journal suggestions not independent recognition.
- Status: design pending; implementation deferred.

### OVL-082 — Ledger precision

- Priority: P0 (provisional).
- Evidence: kernel/ledger-core/src/double_entry.rs: legacy f64 and ten-place rounding.
- Proposed reconciliation and destination: Exact Money authoritative; legacy conversion only at explicit compatibility boundary.
- Design rewrite keys: `kernel/ledger-core`, `common`.
- Future implementation acceptance: No float or arbitrary precision cap in authoritative validation.
- Status: design pending; implementation deferred.

### OVL-083 — Accounting record authority

- Priority: P0 (provisional).
- Evidence: domains/accounting/src/ledger_book.rs: statement omissions, limited source uniqueness.
- Proposed reconciliation and destination: Accounting recognition and journal preparation; one controlled writer; Ledger Core invariants.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters`, `application`.
- Future implementation acceptance: Balanced statements including period profit; all writers enforce invariants and idempotency.
- Status: design pending; implementation deferred.

### OVL-084 — Misplaced ledger analytics

- Priority: P0 (provisional).
- Evidence: kernel/ledger-core/src/analytics.rs: same-column validation, fixed DSO, gross/net margin confusion.
- Proposed reconciliation and destination: Move analytics to domains; Ledger Services inspection; Ledger Core exact validation.
- Design rewrite keys: `kernel/ledger-core`, `kernel/ledger-services`, `analytics`, `payables`, `receivables`, `reporting`.
- Future implementation acceptance: No defective analytical validator used for commitment; correct metrics.
- Status: design pending; implementation deferred.

### OVL-085 — Ageing duplication

- Priority: P1 (provisional).
- Evidence: kernel/ledger-core/src/analytics.rs; domains/accounting/src/ageing.rs.
- Proposed reconciliation and destination: Canonical exclusive ageing rules; configurable reporting bands.
- Design rewrite keys: `kernel/ledger-core`, `accounting`, `payables`, `receivables`.
- Future implementation acceptance: No overlapping buckets; reconcile total overdue amounts.
- Status: design pending; implementation deferred.

### OVL-086 — Integrity checks

- Priority: P0 (provisional).
- Evidence: kernel/ledger-services/src/integrity.rs: caller figures and cent tolerance.
- Proposed reconciliation and destination: Ledger Services verifies authoritative snapshots using Ledger Core; external tolerance separate.
- Design rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `audit`.
- Future implementation acceptance: Exact financial integrity; provenance and snapshot evidence.
- Status: design pending; implementation deferred.

### OVL-087 — Financial lifecycle

- Priority: P0 (provisional).
- Evidence: kernel/ledger-services/src/state_machine.rs: caller-named actor; posted transition.
- Proposed reconciliation and destination: Workflow approvals; Identity principal; Security delegation; writer commitment proof.
- Design rewrite keys: `kernel/ledger-services`, `workflow`, `security`, `platform/identity`, `accounting`, `application`.
- Future implementation acceptance: Posted status requires actual commitment; authenticated actor and delegation evidence.
- Status: design pending; implementation deferred.

### OVL-088 — SHA-256 paths

- Priority: P1 (provisional).
- Evidence: common/src/hash.rs handwritten; kernel/ledger-core/src/hash_chain.rs uses sha2.
- Proposed reconciliation and destination: Shared reviewed cryptographic primitive; Ledger Core canonical financial hashing.
- Design rewrite keys: `common`, `kernel/ledger-core`, `security`, `platform/identity`.
- Future implementation acceptance: One production primitive policy; independent verification permitted.
- Status: design pending; implementation deferred.

### OVL-089 — Hash-chain trust

- Priority: P0 (provisional).
- Evidence: kernel/ledger-core/src/hash_chain.rs: unkeyed chain.
- Proposed reconciliation and destination: Ledger Core chain rules; database atomic advancement; Security protected checkpoints.
- Design rewrite keys: `kernel/ledger-core`, `kernel/ledger-services`, `security`, `adapters`.
- Future implementation acceptance: Authenticated checkpoints, versioned encoding and recovery evidence.
- Status: design pending; implementation deferred.

### OVL-090 — Reversal interfaces

- Priority: P0 (provisional).
- Evidence: kernel/ledger-core/src/reversal.rs: exact and legacy float paths.
- Proposed reconciliation and destination: Exact reversal canonical; database enforces uniqueness.
- Design rewrite keys: `kernel/ledger-core`, `adapters`.
- Future implementation acceptance: Repeated accounts handled; concurrent duplicate reversal rejected.
- Status: design pending; implementation deferred.

### OVL-091 — Account resolution

- Priority: P1 (provisional).
- Evidence: kernel/ledger-services/src/accounts.rs: 2000 limit and named-account type inconsistency.
- Proposed reconciliation and destination: Ledger Services indexed scoped resolution; Accounting chart policy.
- Design rewrite keys: `kernel/ledger-services`, `accounting`, `adapters`.
- Future implementation acceptance: No arbitrary chart truncation; consistent posting eligibility.
- Status: design pending; implementation deferred.

### OVL-092 — Control reconciliation

- Priority: P1 (provisional).
- Evidence: kernel/ledger-services/src/control_account.rs: four fixed categories.
- Proposed reconciliation and destination: Ledger Services generic reconciliation; domains supply subsidiary facts.
- Design rewrite keys: `kernel/ledger-services`, `accounting`, `payables`, `receivables`, `payroll`, `taxation`, `inventory`.
- Future implementation acceptance: Extensible control types and authoritative snapshot comparison.
- Status: design pending; implementation deferred.

### OVL-093 — Balance replay

- Priority: P0 (provisional).
- Evidence: common/src/ledger.rs: vector search, invalid amount becomes zero, empty party.
- Proposed reconciliation and destination: Shared typed replay; domain movement semantics.
- Design rewrite keys: `common`, `receivables`, `payables`, `kernel/ledger-services`.
- Future implementation acceptance: Efficient deterministic accumulation; reject malformed movements.
- Status: design pending; implementation deferred.

### OVL-094 — Authorisation semantics

- Priority: P0 (provisional).
- Evidence: platform/access-control/abac/src/decision.rs; rbac/src/permission.rs; domains/security/src/zero_trust.rs.
- Proposed reconciliation and destination: Application combines Identity, Tenancy, RBAC, ABAC and Zero Trust into one enforcement outcome.
- Design rewrite keys: `platform/access-control`, `platform/identity`, `platform/tenancy`, `security`, `application`.
- Future implementation acceptance: Deny and unmet mandatory obligations block protected operations; authoritative attributes only.
- Status: design pending; implementation deferred.

### OVL-095 — Tenancy role authority

- Priority: P1 (provisional).
- Evidence: platform/tenancy/src/access.rs imports offline-sync ADMIN_ROLES.
- Proposed reconciliation and destination: Tenancy membership; RBAC roles; Books lifecycle; Offline Sync consumes.
- Design rewrite keys: `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `platform/books`.
- Future implementation acceptance: Access works independently of synchronisation.
- Status: design pending; implementation deferred.

### OVL-096 — Event and webhook subscriptions

- Priority: P1 (provisional).
- Evidence: platform/events/src/events.rs; platform/webhooks/src/webhooks.rs: parallel delivery records; shared signing.
- Proposed reconciliation and destination: Events internal publication; Webhooks external HTTP delivery.
- Design rewrite keys: `platform/events`, `platform/webhooks`, `platform/integrations`.
- Future implementation acceptance: One external delivery lifecycle; preserve shared signing.
- Status: design pending; implementation deferred.

### OVL-097 — Durable events

- Priority: P0 (provisional).
- Evidence: platform/events/src/broker.rs: broker failure does not fail publish; replay unverified.
- Proposed reconciliation and destination: Events durable publication; database transactional outbox; Runtime retries.
- Design rewrite keys: `platform/events`, `adapters`, `runtime`, `application`.
- Future implementation acceptance: Commit and event atomicity; recover delivery after outage; durable acknowledgements.
- Status: design pending; implementation deferred.

### OVL-098 — Socket scalability

- Priority: P1 (provisional).
- Evidence: platform/events/src/sockets.rs unbounded sender and mutex vector; realtime.rs payload-first routing.
- Proposed reconciliation and destination: Events delivery; Runtime resource control; Tenancy trusted scope.
- Design rewrite keys: `platform/events`, `runtime`, `platform/tenancy`.
- Future implementation acceptance: Backpressure, reconnect cursors, trusted routing and bounded deduplication semantics.
- Status: design pending; implementation deferred.

### OVL-099 — Alert rules

- Priority: P1 (provisional).
- Evidence: platform/alerts/src/alerts.rs: thresholds, patterns, deadlines, manual bypass.
- Proposed reconciliation and destination: Automation generic conditions; Alerts lifecycle and escalation.
- Design rewrite keys: `platform/alerts`, `automation`, `workflow`, `runtime`.
- Future implementation acceptance: Explicit authorised overrides; no competing rule evaluator.
- Status: design pending; implementation deferred.

### OVL-100 — Notification semantics

- Priority: P1 (provisional).
- Evidence: platform/notifications/src/notifications.rs: noncompleted workflows treated as failures; Events fixed fraud/budget thresholds.
- Proposed reconciliation and destination: Notifications communication; Workflow lifecycle; Risk and Budgeting determine conditions.
- Design rewrite keys: `platform/notifications`, `platform/events`, `platform/alerts`, `workflow`, `risk`, `budgeting`.
- Future implementation acceptance: Correct event classification; domain thresholds not transport policy.
- Status: design pending; implementation deferred.

### OVL-101 — Cache consistency

- Priority: P0 (provisional).
- Evidence: platform/cache/src/cache.rs: 10000 entries, request clock, 3600 TTL.
- Proposed reconciliation and destination: Cache disposable optimisation; authoritative snapshot and authorisation context.
- Design rewrite keys: `platform/cache`, `accounting`, `security`, `runtime`.
- Future implementation acceptance: Version-aware invalidation and resource budgets; never authoritative balances.
- Status: design pending; implementation deferred.

### OVL-102 — Books migration

- Priority: P1 (provisional).
- Evidence: platform/offline-sync/src/sync.rs: Book types, membership, devices and invitations.
- Proposed reconciliation and destination: Books lifecycle; Tenancy membership; Identity device identity; RBAC roles; Offline Sync replication.
- Design rewrite keys: `platform/books`, `platform/offline-sync`, `platform/tenancy`, `platform/identity`, `platform/access-control`.
- Future implementation acceptance: Preserve IDs, encrypted history and memberships; reconcile Book taxonomy.
- Status: design pending; implementation deferred.

### OVL-103 — Encrypted financial operations

- Priority: P0 (provisional).
- Evidence: platform/offline-sync/src/conflict.rs: undeclared records treated append-only; opaque payload.
- Proposed reconciliation and destination: Offline Sync replication; authorised environment validates decrypted operations with Ledger Core.
- Design rewrite keys: `platform/offline-sync`, `kernel/ledger-core`, `security`, `application`.
- Future implementation acceptance: Sync acceptance not financial commitment; no untrusted server key disclosure.
- Status: design pending; implementation deferred.

### OVL-104 — Placeholder OCR

- Priority: P0 (provisional).
- Evidence: platform/documents/src/documents.rs: placeholder extraction, extension-only file type.
- Proposed reconciliation and destination: Documents lifecycle; Multimodal recognition; Data validation; storage adapter content.
- Design rewrite keys: `platform/documents`, `multimodal`, `data`, `security`, `adapters`.
- Future implementation acceptance: Actual recognition evidence and content validation; no fabricated text or confidence.
- Status: design pending; implementation deferred.

### OVL-105 — GraphQL facade

- Priority: P0 (provisional).
- Evidence: platform/integrations/src/graphql.rs: fixed rows, ignored filters, nonpersistent mutations, unknown FX at 1.
- Proposed reconciliation and destination: Integrations interface; Application commands; domains and database authoritative results.
- Design rewrite keys: `platform/integrations`, `application`, `accounting`, `common/market_data`.
- Future implementation acceptance: Real queries and persistence; unknown rates refused; no false success.
- Status: design pending; implementation deferred.

### OVL-106 — Feature availability

- Priority: P1 (provisional).
- Evidence: platform/admin/src/admin.rs and seeds.json; Capabilities design.
- Proposed reconciliation and destination: Capabilities discovery; Admin rollout; Monetization entitlement; Books applicability; Access Control authorisation.
- Design rewrite keys: `platform/admin`, `platform/capabilities`, `platform/monetization`, `platform/books`, `platform/access-control`.
- Future implementation acceptance: Separate availability, entitlement, permission and actual health.
- Status: design pending; implementation deferred.

### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.

### OVL-108 — Runtime extraction and composition roots

- Priority: P1 (provisional).
- Evidence: runtime/RUNTIME-DESIGN.md (opening 12,000 characters); rust/Cargo.toml (complete); rust/apps/{local-runtime,api-server,sync-server}/src/main.rs. Runtime directory contains only design; executables independently build Tokio runtimes; local and sync reuse API router and governed middleware.
- Proposed reconciliation and destination: Extract reusable execution infrastructure into runtime; keep executable-specific composition and transport in apps. Preserve shared handlers and avoid Runtime depending on API executable. Inject store, security, clock and service interfaces.
- Design rewrite keys: `runtime`, `apps/local-runtime`, `apps/api-server`, `apps/sync-server`, `apps/worker`.
- Future implementation acceptance: Workspace registers shared runtime only during implementation; dependency graph acyclic; local, sync and cluster preserve common financial semantics and supported profiles.
- Status: design pending; implementation deferred.

### OVL-109 — Admission deadline and cancellation semantics

- Priority: P0 (provisional).
- Evidence: rust/apps/api-server/src/limits.rs: admit applies state.timeout separately to semaphore acquisition and next.run; configurable 256 requests and 30 seconds defaults.
- Proposed reconciliation and destination: Runtime owns admission and absolute deadline budget; API maps outcomes to HTTP. Use remaining budget after queue wait, distinguish cancellation from commitment outcome, bound queued work and isolate workloads. Do not assume timeout rolls back a financial write.
- Design rewrite keys: `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `kernel/ledger-services`.
- Future implementation acceptance: Queue plus execution respects one deadline; cancellation before commit is distinguishable from committed or uncertain outcomes; test saturation and cancellation at commit boundaries.
- Status: design pending; implementation deferred.

### OVL-110 — Request versus financial idempotency

- Priority: P0 (provisional).
- Evidence: rust/apps/api-server/src/idempotency.rs offsets 1–9500: optional header; caller/Book/key claim; method/path/body fingerprint excludes query string; in-progress recovery dispatches explicitly named Accounting paths.
- Proposed reconciliation and destination: API owns protocol replay; Application owns operation identity and recovery orchestration; database enforces atomic uniqueness and durable commitment receipt; Ledger Core validates financial invariants. Replace route-specific recovery with typed operation contracts; include all semantically relevant request inputs. Mandatory financial idempotency independent of optional HTTP header.
- Design rewrite keys: `runtime`, `apps/api-server`, `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `application`, `adapters/database`.
- Future implementation acceptance: Retries through different transports do not duplicate financial commitments; crash after commit before response recovers receipt; changed semantic input conflicts; verify all financial writer paths and claim atomicity.
- Status: design pending; implementation deferred.

### OVL-111 — Worker scheduling and distributed run ownership

- Priority: P0 (provisional).
- Evidence: rust/apps/worker/src/lib.rs opening 5000 characters: deterministic rule/due run ID, Started/Resumed/AlreadyDone, claims stored as Automation EXECUTION; main.rs periodic tick. Claim body and recovery concurrency not fully inspected.
- Proposed reconciliation and destination: Automation owns rule intent and run history; Runtime owns scheduling, execution leases, fencing, retry and recovery; Application automation-hands executes authorised actions. Durable run identity alone is not proof of exclusive resumed execution or exactly-once side effects.
- Design rewrite keys: `runtime`, `apps/worker`, `automation`, `workflow`, `application/automation-hands`, `adapters/database`.
- Future implementation acceptance: Concurrent workers and crash recovery cannot duplicate effects; stale owners fenced; committed actions recovered by operation identity; fault-injection tests cover claim, execution and completion.
- Status: design pending; implementation deferred.

### OVL-112 — Calendar recurrence and execution identity

- Priority: P1 (provisional).
- Evidence: rust/apps/worker/src/lib.rs: due_at_of and repeat_of use f64; due_key formats fractional instants to six decimals; every_of documents month recurrence.
- Proposed reconciliation and destination: Common Calendar owns recurrence and exact instant representation; Automation defines business schedule and missed-run policy; Runtime computes due work through Calendar. Preserve historical run IDs through explicit migration.
- Design rewrite keys: `runtime`, `apps/worker`, `automation`, `common/calendar`.
- Future implementation acceptance: No collisions between distinct supported instants; explicit precision and timezone; month-end, leap-year, DST and missed-run tests; no silent skipped financial obligations.
- Status: design pending; implementation deferred.

### OVL-113 — Deployment configuration and resource governance

- Priority: P1 (provisional).
- Evidence: rust/apps/api-server/src/main.rs configures worker threads; local-runtime and sync-server main.rs use default Tokio builder and set process environment for store and JWT; worker main.rs separately selects store.
- Proposed reconciliation and destination: Runtime centralises typed execution configuration and resource budgets; database adapter owns backend selection; Identity owns credential lifecycle; executable composition roots inject validated settings. Preserve existing CLI/env compatibility; avoid global mutable configuration as reusable library contract.
- Design rewrite keys: `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `apps/worker`, `adapters/database`, `platform/identity`.
- Future implementation acceptance: Consistent configuration validation, resource-aware profiles, safe startup/shutdown, no accidental store or credential divergence; invalid configuration diagnosed.
- Status: design pending; implementation deferred.

### OVL-114 — Book capability profiles and runtime routing

- Priority: P1 (provisional).
- Evidence: rust/apps/local-runtime/src/main.rs: fixed CORE_MEMBERS array of four gateway prefixes; full profile uses gateway manifest. Sync server surface restricts routes and shares API handlers.
- Proposed reconciliation and destination: Capabilities and Books own capability definitions and applicability; Admin owns rollout; gateway owns transport routing; Runtime applies deployment resource profile without overriding entitlement or authorisation. Preserve narrow sync surface and existing core/full compatibility.
- Design rewrite keys: `runtime`, `apps/local-runtime`, `apps/sync-server`, `platform/capabilities`, `platform/books`, `platform/admin`, `adapters/gateway`.
- Future implementation acceptance: New capability or Book type does not require duplicating routing policy; unavailable operations explicitly refused; no profile bypasses security; compatibility tests across deployments.
- Status: design pending; implementation deferred.

### OVL-115 — Application composition and calculation surface

- Priority: P1 (provisional).
- Evidence: application/Cargo.toml; application/src/lib.rs; APPLICATION-DESIGN.md: package vimbai_calculation_surface currently exposes realtime only; broader orchestration is proposed.
- Proposed reconciliation and destination: Application owns use-case orchestration, not domain arithmetic, security policy, persistence or runtime execution. Preserve package identity and existing /calc and /calculators contracts until consumer migration is approved.
- Design rewrite keys: `application`, `runtime`.
- Future implementation acceptance: Existing calculator routes remain compatible; cross-domain commands use explicit authoritative contracts without domain-to-domain imports.
- Status: design pending; implementation deferred.

### OVL-116 — Canonical calculation delegation

- Priority: P1 (provisional).
- Evidence: application/src/realtime.rs (complete): NPV delegates to Finance discounting, IRR to Capital Valuation, depreciation to Assets, amortisation to Treasury debt_management. No local arithmetic.
- Proposed reconciliation and destination: Preserve delegation; reconcile OVL-048/049/011 with Financial Math, Valuation, Assets and Liabilities. Application exposes typed units, rate conventions and provenance; pure calculations need no Book data, but access and resource policy still apply at entry.
- Design rewrite keys: `application`, `finance`, `calculations/capital_valuation`, `common/financial_math`, `common/valuation`, `assets`, `liabilities`, `treasury`.
- Future implementation acceptance: All interfaces call canonical calculations; equivalent inputs yield equivalent results; no fabricated or lossy authoritative monetary results.
- Status: design pending; implementation deferred.

### OVL-117 — Automation action binding and enforcement

- Priority: P0 (provisional).
- Evidence: application/automation-hands/src/lib.rs opening: EngineActions binds Graph, BookScope and f64 now; ACTIONS fixed to post_depreciation and close_period; manifest directly depends on Accounting and Assets.
- Proposed reconciliation and destination: Automation Hands owns action resolution and invocation, Application owns protected business operations, Security and Access Control supply verified decisions, Runtime executes. Replace fixed action catalogue with versioned registration, not arbitrary executable input.
- Design rewrite keys: `application`, `application/automation-hands`, `automation`, `security`, `platform/access-control`, `runtime`, `accounting`, `assets`.
- Future implementation acceptance: Every action has typed input, authenticated execution identity, scoped permission, durable operation identity and structured outcome; unsupported actions fail explicitly. Actual enforcement path remains to verify.
- Status: design pending; implementation deferred.

### OVL-118 — Depreciation and period-close ordering

- Priority: P0 (provisional).
- Evidence: application/automation-hands/src/standard.rs: both enabled monthly rules share due instant and last_month; separate rule definitions have no explicit dependency in inspected section.
- Proposed reconciliation and destination: Accounting owns close prerequisites and recognition policy; Automation defines rules, Workflow/Application coordinate dependency, Runtime executes. Required depreciation and other adjustments must complete or be explicitly resolved before closure. Continuous reporting never requires closing.
- Design rewrite keys: `application`, `application/automation-hands`, `accounting`, `assets`, `automation`, `workflow`, `runtime`.
- Future implementation acceptance: Concurrent and restarted execution cannot close prematurely or duplicate depreciation; late entries follow authorised reopening or adjustment policy; reporting remains continuously available. Actual scheduler ordering unverified.
- Status: design pending; implementation deferred.

### OVL-119 — Standard rule installation identity and concurrency

- Priority: P1 (provisional).
- Evidence: application/automation-hands/src/standard.rs: reads existing names then creates missing rules; name equality is installation identity in inspected body.
- Proposed reconciliation and destination: Books owns applicable default profile; Automation owns rule persistence; Automation Hands supplies versioned templates; database enforces atomic scoped installation identity independent of editable display name.
- Design rewrite keys: `application/automation-hands`, `application`, `automation`, `platform/books`, `adapters/database`.
- Future implementation acceptance: Concurrent initialisation creates one rule per template identity; renaming does not recreate defaults; user changes preserved; template upgrades explicit. Underlying uniqueness not yet verified.
- Status: design pending; implementation deferred.

### OVL-120 — Period policy and time representation

- Priority: P1 (provisional).
- Evidence: application/automation-hands/src/lib.rs: now f64, month/day derived by string slicing; period_of supports empty, last_month or named; depreciation checks length and hyphen. standard.rs uses first_of_next_month.
- Proposed reconciliation and destination: Calendar owns validated dates, recurrence and time zones; Accounting owns fiscal period and close policy; Books provides configuration; Runtime supplies trusted clock; Automation Hands resolves typed period references.
- Design rewrite keys: `application/automation-hands`, `accounting`, `common/calendar`, `platform/books`, `runtime`, `automation`.
- Future implementation acceptance: Invalid periods rejected; non-calendar fiscal periods and time zones supported; occurrence identity deterministic; no forced monthly closure for every Book type. Preserve existing defaults where applicable and approved.
- Status: design pending; implementation deferred.

### OVL-121 — Application design authority and historical baseline

- Priority: P2 (provisional).
- Evidence: application/APPLICATION-DESIGN.md and automation-hands/AUTOMATION-HANDS-DESIGN.md openings describe earlier commits where standalone documents did not exist; both now exist at pinned commit.
- Proposed reconciliation and destination: Retain historical baseline as dated evidence, update current inventory and align both designs with master ownership register. Clarify Ledger Core validates store-free invariants, database commits atomically, Application coordinates; no independent posting engine.
- Design rewrite keys: `application`, `application/automation-hands`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Future implementation acceptance: Both designs agree on package boundaries, commitment evidence and migration sequence; proposed modules distinguished from implemented modules.
- Status: design pending; implementation deferred.

### OVL-122 — Exact monetary ingress

- Priority: P0 (provisional).
- Evidence: adapters/database/src/amounts.rs: JSON numeric amounts pass through as_f64().unwrap_or(0.0); stored missing/null amounts become zero. adapters/wire/src/assurance.rs: ExpenditureDto.amount is f64.
- Proposed reconciliation and destination: Common Money owns exact decimal semantics; Wire validates canonical decimal inputs and explicit legacy conversions; Database preserves exact representations without silently substituting zero. Distinguish optional fields from corrupt required facts.
- Design rewrite keys: `adapters/database`, `adapters/wire`, `common/currency`, `accounting`.
- Future implementation acceptance: Large integers beyond binary64 exact range, fractional decimals, malformed and absent amounts are tested across HTTP, native and storage; no silent precision loss or fabricated zero.
- Status: design pending; implementation deferred.

### OVL-123 — Book ownership and storage scope

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: BookScope contains user_id, book_id and cursor; default records filter both. shared.rs: SharedRecords filters Book only and explicitly assumes prior membership verification.
- Proposed reconciliation and destination: Books and Tenancy own membership and ownership; Application supplies verified scoped authority; Database enforces typed access scopes and separates author attribution from ownership. Reconcile shared financial record visibility with approved Book ownership ADRs.
- Design rewrite keys: `adapters/database`, `platform/books`, `platform/tenancy`, `platform/access-control`, `security`, `application`, `accounting`.
- Future implementation acceptance: Two authorised members see the same authoritative Book facts where policy permits; revoked and cross-Book callers cannot access them; user-private records remain private. Verify all shared-record callers.
- Status: design pending; implementation deferred.

### OVL-124 — Journal persistence versus financial validation

- Priority: P0 (provisional).
- Evidence: adapters/database/src/postgres.rs and sqlite.rs openings describe transactional semantic doors; tests/journal_append.rs calls create_with_children with synthetic entry_hash and incomplete journal lines to test competing successors.
- Proposed reconciliation and destination: Ledger Core owns financial invariants; Accounting prepares recognised entries; Database atomically enforces persistence constraints, predecessor uniqueness and receipt. Restrict raw record mutation of protected financial families to validated posting contracts. Synthetic test fixtures are not proof of a production bypass.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`, `accounting`, `application`.
- Future implementation acceptance: Prove every reachable financial writer validates exact balanced lines, authorised accounts and canonical hash before commit; concurrent append and failure injection demonstrate no partial writes or forks.
- Status: design pending; implementation deferred.

### OVL-125 — Backend selection and legacy file safety

- Priority: P0 (provisional).
- Evidence: adapters/database/src/choose.rs selects PostgreSQL for deployments, rejects missing configuration and treats Neo4j as migration source. file.rs holds a MemoryGraph and instance-local Mutex, writes whole snapshots via temporary file. Worker main explicitly opens FileGraph when VIMBAI_STORE_FILE is set (prior audit).
- Proposed reconciliation and destination: Database owns one backend selection contract for each deployment profile; Runtime and executables consume it. SQLite is device authority under ADR-007; explicitly classify legacy file support and migration. Do not assume instance-local locking protects separate processes.
- Design rewrite keys: `adapters/database`, `runtime`, `apps/worker`, `apps/local-runtime`, `apps/sync-server`, `apps/api-server`.
- Future implementation acceptance: All cooperating processes open the same intended backend; test separate processes, crash durability, failed writes, migration and recovery. Confirm actual local engine selection before removing legacy support.
- Status: design pending; implementation deferred.

### OVL-126 — Schema migration and recovery authority

- Priority: P1 (provisional).
- Evidence: adapters/database/src/migrations.rs shares ordered migration planning and refuses newer schema; sqlite.rs defines backend-specific up/down SQL including DROP TABLE in initial rollback.
- Proposed reconciliation and destination: Database owns physical schema and migration execution; Data owns migration governance and verification; infrastructure supplies backup facilities. Preserve numbered migration history and require explicit recovery plan for destructive rollback.
- Design rewrite keys: `adapters/database`, `data`, `platform/books`.
- Future implementation acceptance: Test upgrade, interruption, unsupported schema, backup restoration and data-preserving recovery; rollback must not silently destroy financial history.
- Status: design pending; implementation deferred.

### OVL-127 — Portable dump and record registry

- Priority: P1 (provisional).
- Evidence: adapters/database/src/dump.rs preserves records and edges as JSON Lines; KINDS is a static record-kind list with documented coverage test.
- Proposed reconciliation and destination: Database owns faithful streaming export/import; domains own record semantics; Data and Books own portability policy and verification. Establish a versioned record registry with complete coverage and authenticated manifests; do not rederive historical relationships.
- Design rewrite keys: `adapters/database`, `data`, `platform/books`.
- Future implementation acceptance: Round-trip all supported kinds and edges, including unknown-version handling, exact money, protected journal history and encrypted content; prove completeness and atomic restoration.
- Status: design pending; implementation deferred.

### OVL-128 — Gateway authentication parity and route exemptions

- Priority: P0 (provisional).
- Evidence: adapters/gateway/src/gateway.rs uses shared identity token verifier and OPEN.iter().any(path.starts_with(open)); addresses.rs shares manifest and returns empty mounts on malformed JSON. Cluster Go gateway not yet inspected.
- Proposed reconciliation and destination: Identity owns token verification; Tenancy and Access Control own authorisation; Gateway owns transport enforcement and validated route manifest. Use explicit method/path exemption contracts and fail closed on invalid manifests; verify trusted identity header handling and parity across deployments.
- Design rewrite keys: `adapters/gateway`, `platform/identity`, `platform/tenancy`, `platform/access-control`, `security`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`.
- Future implementation acceptance: Test protected routes with lookalike prefixes, malformed manifests, forged headers, revoked membership and equivalent local/cluster decisions. No bypass is asserted without route reachability evidence.
- Status: design pending; implementation deferred.

### OVL-129 — Wire canonical calculation and error contracts

- Priority: P1 (provisional).
- Evidence: adapters/wire/src/http.rs serialises Value to JSON string and parses response from shared assurance functions; assurance.rs delegates to group_accounting pension, tax_reporting group/risk, market_risk and other calculation packages.
- Proposed reconciliation and destination: Wire owns transport representation only; Application routes to reconciled canonical calculation owners. Common owns exact value types; retain native and HTTP compatibility through explicit versioned adapters. Separate pure calculation errors from storage errors.
- Design rewrite keys: `adapters/wire`, `application`, `accounting`, `taxation`, `pensions`, `risk`, `common/currency`.
- Future implementation acceptance: Native and HTTP paths return equivalent typed results and errors for identical inputs; canonical calculator changes propagate to all consumers without duplicate arithmetic or silent defaults.
- Status: design pending; implementation deferred.

### OVL-130 — Stored response evidence versus request echo

- Priority: P0 (provisional).
- Evidence: adapters/database/src/write.rs: remember fills missing returned fields from original request after store_record.
- Proposed reconciliation and destination: Database returns authoritative persisted facts and receipts; Application/Wire may separately label request echoes but never use them as proof of storage or financial commitment.
- Design rewrite keys: `adapters/database`, `application`, `adapters/wire`, `kernel/ledger-services`.
- Future implementation acceptance: Simulate omitted persisted fields and failed/partial writes; response cannot claim a field was stored or a financial operation committed without authoritative evidence.
- Status: design pending; implementation deferred.

### OVL-131 — Compose deployment store drift

- Priority: P0 (provisional).
- Evidence: infrastructure/compose/compose.yaml; adapters/database/src/choose.rs; infrastructure/kubernetes/base/kustomization.yaml.
- Proposed reconciliation and destination: Database owns backend selection; Compose must use the approved PostgreSQL deployment contract, with legacy Neo4j only in explicitly isolated migration profiles. Align engine, worker and sync store identity.
- Design rewrite keys: `infrastructure/compose`, `infrastructure/kubernetes`, `adapters/database`, `apps/worker`, `apps/sync-server`, `apps/api-server`.
- Future implementation acceptance: All supported deployment profiles share the intended store; no silent fallback or split Books; integration startup and posting/recovery tests pass.
- Status: design pending; implementation deferred.

### OVL-132 — Network policy flow completeness

- Priority: P0 (provisional).
- Evidence: infrastructure/kubernetes/base/network-policies.yaml: default deny ingress and egress; explicit DNS egress only; backend ingress and RabbitMQ ingress rules..
- Proposed reconciliation and destination: Infrastructure Security owns network policy requirements; Kubernetes renders least-privilege bidirectional flow rules for actual gateway, engine, sync, database, broker and telemetry dependencies. Do not substitute network trust for application authorisation.
- Design rewrite keys: `infrastructure/security`, `infrastructure/kubernetes`, `adapters/gateway`, `security`.
- Future implementation acceptance: Rendered policies permit required flows and deny unrelated flows in a policy-enforcing cluster; external policies and CNI behaviour must be verified before declaring an outage.
- Status: design pending; implementation deferred.

### OVL-133 — Operational telemetry target drift

- Priority: P1 (provisional).
- Evidence: infrastructure/monitoring/prometheus.yml: legacy accounting-service:8001, NPO, banking, finance and other standalone targets; neo4j target; production external label..
- Proposed reconciliation and destination: Monitoring owns telemetry discovery and operational health; deployment manifests supply actual targets and environment identity. Runtime and applications emit measured health, not fabricated Admin status.
- Design rewrite keys: `infrastructure/monitoring`, `infrastructure/compose`, `infrastructure/kubernetes`, `runtime`, `platform/admin`.
- Future implementation acceptance: Every required deployed process is observed; absent metrics are distinguishable from healthy zero values; no retired service targets or false environment labels.
- Status: design pending; implementation deferred.

### OVL-134 — Dashboard and metric contract reconciliation

- Priority: P1 (provisional).
- Evidence: infrastructure/monitoring/grafana/dashboards/vimbai-overview.json and vimbai_overview.json: overlapping request/health panels, different metric names and label conventions..
- Proposed reconciliation and destination: Monitoring owns versioned metric catalogue and dashboard provisioning; retain distinct dashboards only for distinct audiences, with canonical metric units and labels.
- Design rewrite keys: `infrastructure/monitoring`, `runtime`, `infrastructure/compose`.
- Future implementation acceptance: Dashboards and alerts query emitted metrics with tested units, labels and missing-data semantics; provisioning verifies unique identities.
- Status: design pending; implementation deferred.

### OVL-135 — Memory utilisation alert arithmetic

- Priority: P1 (provisional).
- Evidence: infrastructure/monitoring/alert_rules.yml: usage_bytes / (usage_bytes + (1 - usage_bytes)) > 0.9..
- Proposed reconciliation and destination: Monitoring owns operational alert expressions; use measured usage divided by applicable capacity or resource limit; define missing or unlimited capacity explicitly.
- Design rewrite keys: `infrastructure/monitoring`, `runtime`.
- Future implementation acceptance: Rule tests demonstrate 50% does not trigger a 90% threshold, 95% does after duration, and missing capacity is not reported as healthy.
- Status: design pending; implementation deferred.

### OVL-136 — Immutable release and supply-chain authority

- Priority: P1 (provisional).
- Evidence: infrastructure/docker/Dockerfile.rust: rust:1-slim and debian:bookworm-slim; cargo --locked; Kubernetes worker and calculation-api images use latest; security/README.md claims never latest..
- Proposed reconciliation and destination: Docker owns reproducible image construction; Kubernetes and Compose consume approved immutable release identities; Infrastructure Security owns provenance and vulnerability policy. Preserve locked Cargo build.
- Design rewrite keys: `infrastructure/docker`, `infrastructure/kubernetes`, `infrastructure/compose`, `infrastructure/security`.
- Future implementation acceptance: Release manifests identify immutable digests and provenance; rollback restores verified release; no mutable production tags; dependency and image verification evidence retained.
- Status: design pending; implementation deferred.

### OVL-137 — Worker liveness and distributed execution

- Priority: P0 (provisional).
- Evidence: infrastructure/kubernetes/base/worker.yaml: one replica, Recreate, no probe; production overlay scales API/sync/gateway only..
- Proposed reconciliation and destination: Runtime owns durable execution leases and fencing; Worker reports real progress and graceful drain; Kubernetes owns placement/restarts. Single replica is not proof of exactly-once effects.
- Design rewrite keys: `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/worker`, `runtime`, `application/automation-hands`.
- Future implementation acceptance: Stalled worker detected; restart and overlapping workers cannot duplicate financial effects; missed occurrences recover under explicit policy.
- Status: design pending; implementation deferred.

### OVL-138 — Health and readiness contract

- Priority: P1 (provisional).
- Evidence: infrastructure/docker/Dockerfile.rust: shared HEALTH_PORT=8099 probe; compose.yaml sync probe uses 8099; prior sync main default 8100 unless configured; Docker comment says health answers without store..
- Proposed reconciliation and destination: Applications expose distinct liveness/readiness and dependency state; Docker and deployment profiles bind probes to actual configured ports; Monitoring consumes truthful status.
- Design rewrite keys: `infrastructure/docker`, `infrastructure/compose`, `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/sync-server`, `apps/api-server`.
- Future implementation acceptance: Rendered probes match listening ports; missing required store prevents readiness but not necessarily liveness; worker has appropriate non-HTTP health evidence.
- Status: design pending; implementation deferred.

### OVL-139 — Secret and infrastructure security contract

- Priority: P0 (provisional).
- Evidence: infrastructure/security/README.md documents neo4j-password and old flows; compose.yaml has development password/JWT fallbacks; Kubernetes calculation-api and worker use VIMBAI_POSTGRES_URL secret..
- Proposed reconciliation and destination: Infrastructure Security owns secret provisioning, rotation and deployment trust boundaries; Identity owns signing policy; Database owns connection configuration. Explicitly isolate development defaults from production; verify credential names and actual consumers.
- Design rewrite keys: `infrastructure/security`, `infrastructure/compose`, `infrastructure/kubernetes`, `platform/identity`, `adapters/database`.
- Future implementation acceptance: Production fails closed on missing or development credentials; rotation and least privilege verified; documentation matches actual secret consumers; no claim of encryption merely from named key.
- Status: design pending; implementation deferred.


### OVL-140 — Canonical MFA verification

- Priority: P0 (provisional).
- Evidence: platform/identity/src/mfa.rs explicitly preserves a non-cryptographic legacy verifier; totp.rs provides RFC 6238 primitives, OS entropy and matched-step reporting. Production reachability not verified.
- Proposed reconciliation and destination: Platform Identity owns enrolment, proof verification and replay protection. Consolidate all MFA paths on genuine factor verification; retire legacy acceptance, invalidate untrusted historical factor evidence and provide secure re-enrolment. Security consumes verified factor evidence, not caller assertions.
- Design rewrite keys: `platform/identity`, `security`, `platform/access-control`, `application`, `adapters/gateway`.
- Future implementation acceptance: Every protected operation requiring MFA rejects invalid, expired or replayed proofs; atomic challenge consumption across concurrent requests; recovery and offline enrolment tested.
- Status: design pending; implementation deferred.

### OVL-141 — Permission vocabulary and token freshness

- Priority: P0 (provisional).
- Evidence: platform/identity/src/accounts.rs defines 22 capability strings and resolves permissions at token issue. RBAC independently owns roles and assignments.
- Proposed reconciliation and destination: RBAC owns permission grants; Capabilities owns capability identifiers and availability, Identity authenticates and issues scoped claims. Security and Application enforce current policy with explicit revocation and offline freshness rules.
- Design rewrite keys: `platform/identity`, `platform/access-control`, `platform/capabilities`, `security`, `application`.
- Future implementation acceptance: Role removal and account suspension invalidate or constrain previously issued authorisation within documented bounds; no token grants an unassigned capability.
- Status: design pending; implementation deferred.

### OVL-142 — Session lifecycle and concurrency

- Priority: P1 (provisional).
- Evidence: platform/identity/src/session.rs defines absolute/idle expiry, rotation on use, session caps and optional address binding; to_json comment says no roles but response includes roles.
- Proposed reconciliation and destination: Identity owns session lifecycle and evidence. Runtime and Database provide concurrency and atomic persistence; Gateway consumes session validity. Define rotation races, revocation, trusted time and response minimisation.
- Design rewrite keys: `platform/identity`, `runtime`, `adapters/database`, `adapters/gateway`, `security`.
- Future implementation acceptance: Concurrent validation and rotation cannot resurrect revoked sessions or cause uncontrolled lockouts; expiry and response disclosure match documented policy.
- Status: design pending; implementation deferred.

### OVL-143 — Role assignment identity and audit history

- Priority: P0 (provisional).
- Evidence: platform/access-control/rbac/src/assignment.rs checks active user/org/role duplicates then inserts by supplied ID into IndexMap; revoke removes the assignment.
- Proposed reconciliation and destination: RBAC owns immutable assignment identity and grant/revoke lifecycle; Tenancy supplies scope, Identity supplies actor, Security authorises elevation and Audit independently verifies history. Database enforces uniqueness and atomicity.
- Design rewrite keys: `platform/access-control`, `platform/tenancy`, `platform/identity`, `security`, `audit`, `adapters/database`.
- Future implementation acceptance: Identifier collision cannot overwrite another grant; concurrent grants are deterministic; revocation preserves evidence and expiry is validated.
- Status: design pending; implementation deferred.

### OVL-144 — Typed exact ABAC comparisons

- Priority: P0 (provisional).
- Evidence: platform/access-control/abac/src/operator.rs converts JSON numbers and numeric strings to f64; type mismatch is a reported non-match. rule.rs validates operator and list shape.
- Proposed reconciliation and destination: ABAC owns typed predicates; Common Money and Units supply exact comparisons. Security combines outcomes, treating missing or invalid mandatory evidence as indeterminate rather than permission.
- Design rewrite keys: `platform/access-control`, `security`, `common`, `adapters/wire`.
- Future implementation acceptance: Large and fractional monetary thresholds compare exactly with currency and unit checks; missing/type mismatch cannot bypass mandatory restrictions.
- Status: design pending; implementation deferred.

### OVL-145 — Cryptographic primitives and canonical encodings

- Priority: P1 (provisional).
- Evidence: platform/identity/src/crypto.rs delegates SHA-256 to Common but implements base64url manually, accepting alternate alphabet and padding; totp.rs separately implements base32.
- Proposed reconciliation and destination: Identity owns protocol semantics, Common owns shared vetted primitives where appropriate; Infrastructure Security owns deployment key protection. Preserve protocol-specific encodings and independent verification; avoid unnecessary custom crypto.
- Design rewrite keys: `platform/identity`, `common`, `security`, `infrastructure/security`, `kernel/ledger-core`.
- Future implementation acceptance: Strict protocol parsing, known-answer vectors, malformed input rejection, secure entropy failures and versioned compatibility tested; no claim that existing JWT signature verification is broken without inspection.
- Status: design pending; implementation deferred.

### OVL-146 — Credential policy and algorithm migration

- Priority: P1 (provisional).
- Evidence: platform/identity/src/password.rs defines bcrypt cost 12, 8-character minimum, 72-byte maximum and NFKC compatibility; comments anticipate algorithm migration.
- Proposed reconciliation and destination: Identity owns versioned password and recovery policy; Security supplies assurance requirements, Runtime resource budgets, Infrastructure Security secret protection. Review applicable standards and support safe algorithm upgrades without truncation.
- Design rewrite keys: `platform/identity`, `security`, `runtime`, `infrastructure/security`.
- Future implementation acceptance: Legacy hashes migrate safely on verified authentication; Unicode and length behaviour explicit; resource exhaustion controlled; recovery cannot bypass required assurance.
- Status: design pending; implementation deferred.

### OVL-147 — Unified policy evaluation and evidence

- Priority: P0 (provisional).
- Evidence: domains/security/src/zero_trust.rs documents first matching policy, unknown clearance mapped to lowest and empty role gate; ABAC rule.rs documents deny-overrides and approval obligations. Extends OVL-094.
- Proposed reconciliation and destination: Security owns final business enforcement outcome, ABAC predicates, RBAC grants, Identity verified authentication and Tenancy scope. Application binds decision and obligations to exact operation and policy version before mutation.
- Design rewrite keys: `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`, `adapters/database`, `audit`.
- Future implementation acceptance: Conflicting deny wins; unknown clearance and missing mandatory evidence cannot grant access; approval and step-up are bound to operation and checked before commitment; decision evidence independently verifiable.
- Status: design pending; implementation deferred.

### OVL-148 — Goodwill and CGU impairment

- Priority: P1 (provisional).
- Evidence: calculations/group_accounting/src/impairment.rs (complete): f64 amounts, recoverable inputs default zero, unknown method defaults HigherOf, goodwill-first aggregate allocation without asset-level floors.
- Proposed reconciliation and destination: Accounting owns IAS 36 recognition and CGU policy; Assets supplies carrying amounts; Valuation supplies evidenced fair value less disposal costs and value in use; Group Accounting owns consolidation-specific goodwill allocation.
- Design rewrite keys: `accounting`, `assets`, `common/valuation`, `calculations/group_accounting`.
- Future implementation acceptance: Reject missing valuation evidence and invalid carrying amounts; allocate losses subject to asset floors, distinguish permitted reversals from prohibited goodwill reversals, reconcile exact totals.
- Status: design pending; implementation deferred.

### OVL-149 — Financial instrument classification

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents category echo, SPPI failure not forcing appropriate classification, business model inferred from category.
- Proposed reconciliation and destination: Accounting owns framework-specific classification; Contracts and Investment supply instrument terms and actual business model evidence; IFRS calculation implements versioned tests.
- Design rewrite keys: `accounting`, `contracts`, `investment`, `common/standards`, `calculations/ifrs`.
- Future implementation acceptance: Test debt, equity and derivatives separately; evaluate contractual cash flows and business model independently; reject unsupported classification; preserve evidence and permitted elections.
- Status: design pending; implementation deferred.

### OVL-150 — Expected credit loss measurement

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents fixed lifetime PD multipliers and maximum across stage figures; extends OVL-041 and OVL-077.
- Proposed reconciliation and destination: Risk owns evidenced credit models; Accounting owns applicable impairment methodology and stage determination; IFRS calculation consumes versioned scenarios, exposure and discount inputs.
- Design rewrite keys: `risk`, `receivables`, `accounting`, `common/statistics`, `common/financial_math`, `calculations/ifrs`.
- Future implementation acceptance: Validate probability bounds, stage-specific horizons, discounted cash shortfalls and scenario weights; distinguish missing from zero; no arbitrary multipliers or maximum across incompatible stages.
- Status: design pending; implementation deferred.

### OVL-151 — Financial instrument fair value and interest

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents flat 2% fair value movement and interest applied once without date basis.
- Proposed reconciliation and destination: Valuation owns measurement methods, Market Data observations, Financial Math effective-interest schedules, Accounting classification and recognition; Investment supplies holdings.
- Design rewrite keys: `accounting`, `investment`, `common/valuation`, `common/market_data`, `common/financial_math`, `calculations/ifrs`.
- Future implementation acceptance: No fabricated price changes; use dated valuation evidence and effective-interest schedule with applicable day count; reconcile amortised cost, OCI and profit or loss movements.
- Status: design pending; implementation deferred.

### OVL-152 — Provision recognition evidence

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/provisions.rs: missing probable defaults true; recognition tests positive estimate and probability only; f64 amounts; legal advice field documented unused.
- Proposed reconciliation and destination: Liabilities owns obligation facts; Contracts supplies contractual evidence; Risk supplies uncertainty; Accounting owns IAS 37 recognition and measurement; Taxation owns uncertain tax facts under applicable tax rules.
- Design rewrite keys: `liabilities`, `contracts`, `risk`, `accounting`, `taxation`, `calculations/ifrs`.
- Future implementation acceptance: Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts.
- Status: design pending; implementation deferred.

### OVL-153 — Revenue recognition evidence and allocation

- Priority: P1 (provisional).
- Evidence: calculations/ifrs/src/revenue.rs opening: exact Money proportional allocation is intentional reuse; progress ratios are f64, invalid rate conversion falls back to zero, zero denominator returns zero. Full recognition body not inspected.
- Proposed reconciliation and destination: Accounting owns recognition; Contracts owns enforceable agreements; Sales and Projects supply fulfilment evidence; Invoicing bills; Receivables owns collection obligations; IFRS calculation performs framework-specific allocation.
- Design rewrite keys: `accounting`, `contracts`, `sales`, `projects`, `invoicing`, `receivables`, `calculations/ifrs`.
- Future implementation acceptance: Preserve exact allocation; validate progress and denominators; reconcile residual allocation and cumulative versus incremental recognition; verify contract modifications, satisfaction evidence and independent billing dates before posting.
- Status: design pending; implementation deferred.

### OVL-154 — Current and deferred tax authority

- Priority: P0 (provisional).
- Evidence: calculations/tax_reporting/src/provision.rs opening: f64 amounts, default statutory rate 0.25, temporary differences used to adjust taxable income; comment describes deferred movement as DTL minus DTA. Full result body pending.
- Proposed reconciliation and destination: Taxation determines statutory tax and tax bases; Accounting owns current/deferred recognition and opening-to-closing reconciliation; Tax Reporting consumes canonical results; Jurisdiction and Standards supply effective rules.
- Design rewrite keys: `taxation`, `accounting`, `reporting`, `common/jurisdiction`, `common/standards`, `calculations/tax_reporting`.
- Future implementation acceptance: Require applicable enacted or substantively enacted rates as appropriate; distinguish balances from period movements, validate recoverability and loss utilisation, reconcile opening balances and OCI/equity allocations; exact money.
- Status: design pending; implementation deferred.

### OVL-155 — Runtime and nested Common family classification

- Priority: P1 (provisional).
- Evidence: rust/xtask/src/boundaries.rs: Family enum lacks Runtime; R1 prohibits all internal Common dependencies. rust/Cargo.toml lists only the root Common package.
- Proposed reconciliation and destination: Extend existing classifier and approved dependency rules before introducing Runtime and specialist Common packages. Specify acyclic shared vocabulary dependencies; do not allow arbitrary Common coupling.
- Design rewrite keys: `runtime`, `common`, `xtask`.
- Future implementation acceptance: New families and nested packages are classified; permitted and forbidden edge fixtures pass; existing rules remain enforced.
- Status: design pending; implementation deferred.

### OVL-156 — Ledger Services dependency exception

- Priority: P1 (provisional).
- Evidence: rust/xtask/src/boundaries.rs: R2 and explicit vimbai_ledger_services → vimbai_store exception referencing ADR-009.
- Proposed reconciliation and destination: Preserve the documented read-side exception, subject to ADR review; Ledger Core stays store-free. Do not broaden the exception to financial posting or other kernel packages.
- Design rewrite keys: `ledger-services`, `ledger-core`, `adapters/database`, `xtask`.
- Future implementation acceptance: Exact exception is documented and tested; stale exceptions fail; Core has no storage dependency.
- Status: design pending; implementation deferred.

### OVL-157 — Dependency graph completeness

- Priority: P1 (provisional).
- Evidence: rust/xtask/src/boundaries.rs documents line-shaped manifest parsing; dependency_rules.rs tests minimum 60 crates and 150 edges.
- Proposed reconciliation and destination: Extend existing graph checker with complete resolved Cargo metadata verification, including aliases, workspace inheritance, target conditions, features and build dependencies. Preserve offline bootstrap scanner and compare results when metadata is available.
- Design rewrite keys: `xtask`.
- Future implementation acceptance: Every manifest and resolved edge is accounted for; cycles and forbidden edges rejected; incomplete scans cannot pass. Full graph not yet computed.
- Status: design pending; implementation deferred.

### OVL-158 — Adapter direction and financial authority

- Priority: P0 (provisional).
- Evidence: rust/xtask/src/boundaries.rs R4–R7 permit broad family edges; R6 delegates store purity to crates.rs.
- Proposed reconciliation and destination: Retain store purity and distinguish persistence adapters from wire/gateway composition. Specify allowed package-level interfaces and financial mutation ownership; family permissions alone do not confer authority.
- Design rewrite keys: `xtask`, `application`, `adapters/database`, `adapters/wire`, `adapters/gateway`.
- Future implementation acceptance: Negative fixtures reject bypass writers and prohibited package edges; authorised Application paths remain functional.
- Status: design pending; implementation deferred.

### OVL-159 — Endpoint ownership versus normative authority

- Priority: P1 (provisional).
- Evidence: rust/xtask/src/owners.rs attributes routes by handler delegation and prefix majority, reports disagreements; routed catalogue prefixes excluded from attribution.
- Proposed reconciliation and destination: Keep discovered ownership as evidence, compare against approved capability and operation authority register; mixed prefixes must have operation-level owners, not majority-derived normative ownership.
- Design rewrite keys: `xtask`, `application`, `adapters/gateway`.
- Future implementation acceptance: Every operation has explicit owner; discrepancies and unattributed operations fail the appropriate gate.
- Status: design pending; implementation deferred.

### OVL-160 — Reachability versus executable correctness

- Priority: P0 (provisional).
- Evidence: rust/xtask/src/reachability.rs documents import-based analysis rooted in apps and adapters and historical unwired calculations including IFRS 9 and IFRS 15.
- Proposed reconciliation and destination: Expand existing reachability tooling to distinguish public exports, route registration, authenticated invocation and committed effects. Do not infer current reachability from historical comments.
- Design rewrite keys: `xtask`, `application`, `apps/api-server`, `adapters/wire`.
- Future implementation acceptance: Route-to-handler-to-authority evidence and executable positive/negative tests; no success claim from imports alone.
- Status: design pending; implementation deferred.

### OVL-161 — Workspace membership and design maturity

- Priority: P1 (provisional).
- Evidence: rust/xtask/src/workspace.rs compares manifests on disk with members/exclude; rust/Cargo.toml has design-only components absent by construction.
- Proposed reconciliation and destination: Preserve membership checks; separately track design-only, implemented, wired and verified maturity. Register new packages only during authorised implementation.
- Design rewrite keys: `xtask`, `runtime`.
- Future implementation acceptance: Design-only components cannot be reported implemented; every actual package built or explicitly excluded with independent verification.
- Status: design pending; implementation deferred.

### OVL-162 — CI and reproducible verification

- Priority: P1 (provisional).
- Evidence: .github/workflows/library-ci.yml provisions PostgreSQL, builds local and sync binaries, runs safety, fmt, clippy and workspace tests; shown cargo commands omit --locked.
- Proposed reconciliation and destination: Extend existing CI rather than duplicate it; enforce locked dependency resolution, explicit test execution evidence, backend conformance and architecture gates.
- Design rewrite keys: `xtask`, `workflows`, `adapters/database`.
- Future implementation acceptance: Locked builds, no silent mandatory test skips, recorded backend results and negative architectural fixtures; no CI pass claimed without execution.
- Status: design pending; implementation deferred.

### OVL-163 — Universal financial operation identity

- Priority: P0 (provisional).
- Evidence: domains/accounting/src/ledger_book.rs declares REFERENCE_CHECKED with 19 entries, while its introductory comment says six. database/tests/journal_append.rs passes a caller-selected uniqueness boolean to append_journal.
- Proposed reconciliation and destination: Application owns stable operation identity; Accounting defines recognition intent; Database enforces durable uniqueness and returns the original receipt on identical retry. Remove module allowlist as the authority; distinguish conflicting payloads from identical retries.
- Design rewrite keys: `accounting`, `application`, `adapters/database`, `apps/api-server`.
- Future implementation acceptance: Exercise every financial source, concurrent duplicates, changed payloads and restart after commit; no duplicate economic effect.
- Status: design pending; implementation deferred.

### OVL-164 — Journal writer capability boundary

- Priority: P0 (provisional).
- Evidence: adapters/database/tests/journal_append.rs directly invokes generic create_with_children with JOURNAL_ENTRY and caller-supplied stamps; this is a test seam, not proof of production bypass.
- Proposed reconciliation and destination: Keep low-level storage tests, but restrict production journal writes to a validated commit contract carrying Ledger Core evidence and authoritative scope. Generic record CRUD must not be an alternative financial writer.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`, `accounting`, `application`, `xtask`.
- Future implementation acceptance: Enumerate all mutation call sites; negative tests reject unvalidated append, update, delete and import paths across backends.
- Status: design pending; implementation deferred.

### OVL-165 — Concurrent chain commitment and retry

- Priority: P0 (provisional).
- Evidence: database/tests/journal_append.rs check_conflicting_appends uses two writers and a barrier, requires one success and one conflict, checks no orphan lines and subsequent extension.
- Proposed reconciliation and destination: Preserve atomic predecessor compare-and-append; Application retries only after rereading and revalidating state, Runtime bounds retry work, Database serialises commitment within Book scope.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `application`, `runtime`.
- Future implementation acceptance: Run on SQLite and PostgreSQL with separate connections, many writers, process restart and independent Books; prove no forks or lost acknowledged writes.
- Status: design pending; implementation deferred.

### OVL-166 — Period state and commit isolation

- Priority: P0 (provisional).
- Evidence: database/tests/journal_append.rs check_closure_before_append tests sequential close, duplicate close, rejected append and reopening; it does not by itself prove simultaneous close versus append ordering.
- Proposed reconciliation and destination: Accounting owns period policy; Database must atomically check period version with append; Application enforces authorised close/reopen and dependency completion.
- Design rewrite keys: `accounting`, `adapters/database`, `application`, `security`.
- Future implementation acceptance: Race closing, reopening and posting, including backdated entries; every outcome corresponds to an authorised serial order.
- Status: design pending; implementation deferred.

### OVL-167 — Atomic business operation and durable receipt

- Priority: P0 (provisional).
- Evidence: database/src/write.rs store_record and remember perform single record creation; journal_append tests cover journal header and children, not an entire multi-record business operation.
- Proposed reconciliation and destination: Application defines operation transaction boundary; Database atomically persists journal, required business state, operation receipt and durable event intent, or uses explicit recoverable workflow for external effects.
- Design rewrite keys: `application`, `adapters/database`, `platform/events`, `runtime`, `accounting`.
- Future implementation acceptance: Inject failures before and after each durable boundary; recover without partial recognised transactions or duplicate events; reconcile unknown commit outcomes.
- Status: design pending; implementation deferred.

### OVL-168 — Precision and independent verification coverage

- Priority: P1 (provisional).
- Evidence: rust/tests/financial-integrity/tests/invariants.rs tests exact large integer and decimal-string journal amounts, rejects unrepresentable six-decimal journal lines, and verifies chain using MemoryGraph.
- Proposed reconciliation and destination: Preserve these regression tests; reconcile generic numeric ingress with journal-specific parsing. Independent suite must verify all mandatory backend and transport paths, not only MemoryGraph.
- Design rewrite keys: `kernel/ledger-core`, `accounting`, `adapters/database`, `xtask`, `workflows`.
- Future implementation acceptance: Execute exact arithmetic, wire round-trip, tamper, reversal and backend parity tests with recorded evidence; no silent skips.
- Status: design pending; implementation deferred.

### OVL-169 — Durability and recovery evidence

- Priority: P0 (provisional).
- Evidence: Inspected journal append tests assert stored rows after conflicts; independent invariant tests use MemoryGraph. Neither inspected excerpt establishes crash or power-loss durability.
- Proposed reconciliation and destination: Database owns durable commit and recovery configuration; Runtime owns restart orchestration; Application resolves uncertain outcomes by operation receipt. Audit verifies recovered chain and business state.
- Design rewrite keys: `adapters/database`, `runtime`, `application`, `audit`, `kernel/ledger-services`.
- Future implementation acceptance: Crash injection, restart, backup restoration and recovery on supported backends; distinguish acknowledged commits from uncertain outcomes; verify no acknowledged loss.
- Status: design pending; implementation deferred.

### OVL-170 — Runtime composition dependency extraction

- Priority: P1 (provisional).
- Evidence: rust/apps/local-runtime/Cargo.toml and rust/apps/sync-server/Cargo.toml both name vimbai_api via ../api-server. The API package exposes a library as well as a binary; this is package coupling, not proof of linking an executable.
- Proposed reconciliation and destination: Extend OVL-108: extract reusable governed transport assembly into an appropriate shared library; Runtime owns execution, Application owns use cases, app roots select profiles. Preserve existing route compatibility.
- Design rewrite keys: `runtime`, `application`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `xtask`.
- Future implementation acceptance: Build each profile independently; verify no runtime library depends on an app package and shared routes retain identical enforcement.
- Status: design pending; implementation deferred.

### OVL-171 — Access-control exact value dependency

- Priority: P0 (provisional).
- Evidence: Both RBAC and ABAC manifests lack a direct Common dependency. ABAC operator.rs uses f64 conversion as recorded in OVL-144.
- Proposed reconciliation and destination: Common supplies exact typed values and identifiers; ABAC owns comparison semantics, RBAC role grants. Introduce only necessary lower-level dependencies; do not duplicate Money or import Accounting.
- Design rewrite keys: `common`, `platform/access-control`, `xtask`.
- Future implementation acceptance: Test exact threshold comparisons above 2^53, missing attributes, currency mismatches and deny semantics across transports.
- Status: design pending; implementation deferred.

### OVL-172 — Book membership dependency migration

- Priority: P1 (provisional).
- Evidence: Tenancy and NPO both directly depend on vimbai_service_offline_sync. Earlier OVL-095 and OVL-102 establish misplaced membership responsibilities. Manifest edges alone do not prove every use is inappropriate.
- Proposed reconciliation and destination: Move authoritative Book and membership contracts to Books/Tenancy, preserving NPO-specific governance and Offline Sync replication. Use Application for cross-domain operations.
- Design rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `npo`, `application`.
- Future implementation acceptance: Inventory imported symbols before migration; preserve offline membership and revocation semantics; reject new membership ownership in sync.
- Status: design pending; implementation deferred.

### OVL-173 — Wire and API calculation delegation

- Priority: P1 (provisional).
- Evidence: Wire manifest imports Assets and calculation packages directly; API manifest imports both Wire and Application calculation surface alongside many direct domain and calculation dependencies.
- Proposed reconciliation and destination: Extend OVL-115/129/158: canonical Application use-case dispatch; Wire handles transport encoding. Pure calculations may remain exposed through explicitly governed stateless contracts. Update dependency rules before introducing any new edge.
- Design rewrite keys: `adapters/wire`, `application`, `apps/api-server`, `xtask`.
- Future implementation acceptance: Compare native and HTTP results, errors, policy versions and authorisation; no competing financial recognition path.
- Status: design pending; implementation deferred.

### OVL-174 — Manifest graph versus resolved graph verification

- Priority: P1 (provisional).
- Evidence: All 72 explicitly listed main workspace package manifests retrieved; 71 complete in first pass and API manifest retrieved completely separately. Sixteen calculation manifests have no direct domain dependency. Separate native workspace and unlisted manifests not inventoried in this batch.
- Proposed reconciliation and destination: Extend OVL-157/161: xtask must reconcile actual package inventory, normal/build/dev/target/optional edges and aliases with Cargo metadata and locked resolution. Maintain independent suite dependencies without treating dev-only edges as runtime violations.
- Design rewrite keys: `xtask`, `common`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Future implementation acceptance: Generate machine-readable resolved graph per supported profile; check strongly connected components, forbidden directions, exception scope and missing members. Do not certify cycle freedom from this manual manifest review.
- Status: design pending; implementation deferred.

### OVL-175 — Canonical Domain Identity specification

- Priority: P1 (provisional).
- Evidence: domains/identity/DOMAINS-IDENTITY-DESIGN.md explicitly targets IDENTITY-DESIGN.md as a revision, not a competing architecture; both files exist. This refines OVL-001.
- Proposed reconciliation and destination: Consolidate valid requirements into IDENTITY-DESIGN.md after approval; retain historical provenance and mark the other document superseded or archive it under approved governance. Do not delete either now.
- Design rewrite keys: `identity`, `platform/identity`, `xtask`.
- Future implementation acceptance: Compare both complete documents, preserve requirement traceability, and ensure one normative owner.
- Status: design pending; implementation deferred.

### OVL-176 — Platform Identity document target mismatch

- Priority: P2 (provisional).
- Evidence: platform/identity/PLATFORM-IDENTITY-DESIGN.md declares target platform/identity/IDENTITY-DESIGN.md, differing from its actual filename.
- Proposed reconciliation and destination: Retain verified PLATFORM-IDENTITY-DESIGN.md as canonical unless an approved rename is required; update internal target and references.
- Design rewrite keys: `platform/identity`, `xtask`.
- Future implementation acceptance: Validate canonical paths and references without creating a second specification.
- Status: design pending; implementation deferred.

### OVL-177 — Authentication versus financial security ownership

- Priority: P0 (provisional).
- Evidence: Accounting design section 3 assigns authentication, authorisation, security policies and cryptographic services collectively to Security; Platform Identity design explicitly owns authentication evidence.
- Proposed reconciliation and destination: Clarify Accounting consumes verified evidence; Platform Identity authenticates, access-control evaluates permissions, domain Security evaluates final policy and obligations, Application enforces; shared cryptographic primitives remain separately governed.
- Design rewrite keys: `accounting`, `platform/identity`, `security`, `application`.
- Future implementation acceptance: Cross-document ownership matrix and operation evidence contracts agree; no second authentication engine.
- Status: design pending; implementation deferred.

### OVL-178 — Ledger lifecycle versus workflow authority

- Priority: P1 (provisional).
- Evidence: Ledger Services design section 2 includes financial document lifecycle services while excluding a second posting engine; Ledger Core design excludes accounting workflows. This refines OVL-087, not a newly proven duplicate.
- Proposed reconciliation and destination: Ledger Services may expose ledger-facing lifecycle views and validation; Accounting owns financial recognition and correction policy, Workflow owns approval processes, Application coordinates, Database commits.
- Design rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `accounting`, `workflow`, `application`.
- Future implementation acceptance: Each transition has one authority and durable evidence; no generic state transition can bypass posting invariants.
- Status: design pending; implementation deferred.

### OVL-179 — Design provenance and readiness consistency

- Priority: P1 (provisional).
- Evidence: Six inspected design introductions cite different historical commits; Domain Identity reconciled design records an unavailable local SECURITY_CONTRACT.md; Ledger designs label D4 as target.
- Proposed reconciliation and destination: Separate historical evidence, pinned current baseline, proposed target and verified readiness; explicitly track unavailable local contracts without assuming implementation or absence. Remove conversational process residue in approved rewrites.
- Design rewrite keys: `identity`, `platform/identity`, `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `security`, `xtask`.
- Future implementation acceptance: Every rewritten design has canonical path, baseline commit, evidence scope, requirement traceability and explicit unverified dependencies.
- Status: design pending; implementation deferred.

### OVL-180 — Security decision composition and evidence completeness

- Priority: P0 (provisional).
- Evidence: Security design opening documents first-match policy, caller attributes and 1000-record retrieval; Access Control design separates permissions from protective conditions and describes denial and approval obligations. These are complementary authorities, not proof of integrated enforcement.
- Proposed reconciliation and destination: RBAC and ABAC resolve permission evidence; Security composes protective obligations with authoritative identity and tenancy evidence; Application enforces before commitment. Incomplete policy enumeration or unavailable mandatory evidence must not grant access. Refines OVL-094/147.
- Design rewrite keys: `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`.
- Future implementation acceptance: Test deny precedence, missing evidence, policy pagination and revision changes at commitment across all transports.
- Status: design pending; implementation deferred.

### OVL-181 — Local security contract evidence boundary

- Priority: P1 (provisional).
- Evidence: Access Control and Tenancy design openings explicitly reference a local SECURITY_CONTRACT.md unavailable at their historical GitHub baselines. Its content was not supplied in this audit.
- Proposed reconciliation and destination: Preserve the stated reuse requirement; obtain actual contract and source before defining integration APIs. Do not infer absence locally or invent interfaces. Security owns protective policy; Application composes it.
- Design rewrite keys: `security`, `platform/access-control`, `platform/tenancy`, `application`.
- Future implementation acceptance: Reconcile contract version, source paths, public interfaces and tests against the approved baseline before design approval.
- Status: design pending; implementation deferred.

### OVL-182 — Book association and membership migration

- Priority: P0 (provisional).
- Evidence: Books design cites ADR-010 one organisation or none and prohibits detachment; Tenancy design owns associations and membership; Offline Sync design lists create_book, invite_member, update_member, leave_book and membership_check. ADR text itself not reread in this batch.
- Proposed reconciliation and destination: Tenancy owns association and membership authority; Books owns lifecycle; RBAC owns grants; Offline Sync transports authorised changes and preserves compatibility during migration. Preserve no-detachment rule subject to ADR verification. Refines OVL-095/102/172.
- Design rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `application`.
- Future implementation acceptance: Verify one authoritative membership revision, revoked access, atomic owner creation, no detachment, migration and offline conflict tests.
- Status: design pending; implementation deferred.

### OVL-183 — Book container versus physical backup and key custody

- Priority: P1 (provisional).
- Evidence: Books design opening includes encrypted containers, snapshots, backup, restoration and independent verification; Offline Sync explicitly excludes physical database management and security policy evaluation.
- Proposed reconciliation and destination: Books owns portable container manifest and lifecycle; Data owns retention and backup governance; Database owns physical snapshot and restoration; Security owns protection policy and Identity owns authenticated device evidence; Offline Sync transfers authorised encrypted material. No duplicate snapshot engine.
- Design rewrite keys: `platform/books`, `platform/offline-sync`, `platform/identity`, `security`, `data`, `adapters/database`, `audit`.
- Future implementation acceptance: Verify authenticated manifests, scoped key access, consistent revision, restoration integrity and independent ledger verification.
- Status: design pending; implementation deferred.

### OVL-184 — Exact monetary scale and transport contract alignment

- Priority: P0 (provisional).
- Evidence: Complete rust/MONEY.md specifies exact Money, decimal strings, edge rounding, six fractional places for current journal/client contract and rejection of excess nonzero fractional digits; it also documents legacy float parity and numeric ratios.
- Proposed reconciliation and destination: Common owns exact representation; Accounting owns recognition and rounding policy; Ledger Core validates exact invariants; Wire owns serialization contract; Database preserves exact values. Separate internal precision from current journal boundary. No silent coercion or rounding. MONEY.md is governing contract, not an automatically authorised rewrite. Refines OVL-082/122/168.
- Design rewrite keys: `common`, `accounting`, `kernel/ledger-core`, `adapters/database`, `adapters/wire`.
- Future implementation acceptance: Test huge amounts, excess scale refusal, trailing zeros, allocation, exact round trips and authoritative ratio use; reconcile legacy parity without preserving known monetary loss.
- Status: design pending; implementation deferred.

### OVL-185 — Book design baseline and capability activation

- Priority: P1 (provisional).
- Evidence: BOOKS-DESIGN.md says its directory does not exist at historical commit; pinned inventory now contains the design but no package. Opening includes capability activation and distinguishes Book types from industry profiles under cited ADR-014.
- Proposed reconciliation and destination: Refresh evidence without claiming implementation; Books owns type applicability, Capabilities owns catalogue, Monetization owns entitlement, Access Control owns permission and Security owns protective conditions. Verify ADR-014 before normative rewrite.
- Design rewrite keys: `platform/books`, `platform/capabilities`, `platform/monetization`, `platform/access-control`, `security`.
- Future implementation acceptance: Test new Book type registration without global entitlement rewrite; distinguish design-only from implemented and verified capability.
- Status: design pending; implementation deferred.

### OVL-186 — Accepted posting authority and enforcement contract

- Priority: P0 (provisional).
- Evidence: ADR-002 read in full: kernel alone defines balance, immutability, reversal and chain; Accounting orchestrates business validation; Ledger Services cannot post or independently validate balance. Database design describes semantic storage doors.
- Proposed reconciliation and destination: Preserve ADR-002 as normative; Accounting prepares authorised intent, Core validates, Database atomically enforces validated commitment, Application coordinates operation receipt. No independent balance or posting rules. Refines OVL-083/086/164.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`, `application`.
- Future implementation acceptance: Prove all writer paths invoke canonical validation; reject unchained, unbalanced or duplicate reversal commits across supported backends.
- Status: design pending; implementation deferred.

### OVL-187 — Accounting principles versus shared measurement algorithms

- Priority: P1 (provisional).
- Evidence: Accounting design characters 4501–11000 propose principles/measurement/{fair_value,amortised_cost,present_value,recoverable_amount}. Earlier Common valuation and financial math designs allocate reusable algorithms. Directory names alone do not prove duplication.
- Proposed reconciliation and destination: Accounting owns applicability, recognition, measurement basis and evidence; delegate numerical algorithms to Common valuation/financial math or appropriate calculation library; standards registry supplies versioned references.
- Design rewrite keys: `accounting`, `common/valuation`, `common/financial_math`, `common/standards`.
- Future implementation acceptance: One canonical algorithm per method; policy selection and exact numerical conformance tested independently.
- Status: design pending; implementation deferred.

### OVL-188 — Account authority and ledger-facing resolution

- Priority: P1 (provisional).
- Evidence: Accounting design owns chart and classification; Ledger Core design characters 4501–11000 lists account management jointly under Accounting and Ledger Services. ADR-002 gives Accounting business validation and Ledger Services read/report authority.
- Proposed reconciliation and destination: Accounting owns account lifecycle and classification; Ledger Services resolves and reads accounts through canonical contracts, Core validates structural invariants. Database enforces identity and uniqueness. Refines OVL-091.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Future implementation acceptance: No competing chart mutation; resolve account identity and classification at the committed revision.
- Status: design pending; implementation deferred.

### OVL-189 — Accepted tenancy association and access rule

- Priority: P0 (provisional).
- Evidence: ADR-010 read in full: one organisation or none; organisation membership replaces per-Book membership for associated Books; tenancy::access::allows is sole access rule; last owner protected; moving in requires both rights; moving out not offered.
- Proposed reconciliation and destination: Preserve ADR-010; Books owns lifecycle, Tenancy association and access; Offline Sync replicates authoritative state without granting rights; gateway and direct API reuse same rule. Refines OVL-095/182; actual detachment reachability not verified.
- Design rewrite keys: `platform/tenancy`, `platform/books`, `platform/offline-sync`, `adapters/gateway`, `apps/api-server`, `adapters/database`.
- Future implementation acceptance: Test last-owner protection, both-rights association, no detachment, direct/gateway parity and no stale membership widening.
- Status: design pending; implementation deferred.

### OVL-190 — Logical isolation versus physical deployment isolation

- Priority: P0 (provisional).
- Evidence: ADR-010 explicitly says organisations share tables and logical access is enforced by access rule and Book scoping; physical separation requires separate deployment. Database design describes person-owned and shared Book records and caller membership responsibility.
- Proposed reconciliation and destination: Tenancy defines logical scope; Database enforces scoped persistence; Application and gateway bind verified scope; infrastructure deployment provides physical separation where required. Do not claim existing storage-layer tenant isolation or invent a competing membership engine.
- Design rewrite keys: `platform/tenancy`, `adapters/database`, `application`, `adapters/gateway`, `security`.
- Future implementation acceptance: Cross-tenant negative tests for all storage doors, direct and gateway calls; verify separate deployment credentials and restore isolation.
- Status: design pending; implementation deferred.

### OVL-191 — Canonical accounting specification and continuous report contract

- Priority: P1 (provisional).
- Evidence: Accounting design opening requires arbitrary-time statements at consistent ledger revision; later proposed root includes DESIGN.md despite existing ACCOUNTING-DESIGN.md and contracts/report_snapshot.rs. Ledger Core design separates validation from durability.
- Proposed reconciliation and destination: Retain existing ACCOUNTING-DESIGN.md as canonical; no second normative design. Accounting owns statement semantics, Reporting renders canonical snapshot, Database supplies consistent revision, Application publishes committed receipt. Period closure not prerequisite.
- Design rewrite keys: `accounting`, `reporting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Future implementation acceptance: Report arbitrary as-of dates from one committed revision; pending operations excluded or explicitly labelled; no duplicate normative design.
- Status: design pending; implementation deferred.

### OVL-192 — Ledger Services exception and persisted findings

- Priority: P1 (provisional).
- Evidence: ADR-009 explicitly permits Ledger Services to read the store and persist findings; posting rules remain in store-free Ledger Core.
- Proposed reconciliation and destination: Preserve the scoped exception; distinguish verification findings from journal mutations. No new read port merely for layering; evaluate with data-layer split.
- Design rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `adapters/database`, `xtask`.
- Future implementation acceptance: Gate permits only the documented exception; no posting authority or independent balance comparison in Ledger Services.
- Status: design pending; implementation deferred.

### OVL-193 — Business-specific configuration versus immutable invariants

- Priority: P0 (provisional).
- Evidence: ADR-014 items 1–5 distinguish per-Book data from invariant code; its historical backlog is not a current count.
- Proposed reconciliation and destination: Books and Accounting own versioned configuration; Ledger Core retains immutable financial invariants; xtask guards business vocabulary.
- Design rewrite keys: `platform/books`, `accounting`, `kernel/ledger-core`, `xtask`, `common/classification`.
- Future implementation acceptance: Rename accounts, change currency and fiscal calendar without changing engine code or weakening invariants.
- Status: design pending; implementation deferred.

### OVL-194 — Prohibited industry profiles and measure threshold nudges

- Priority: P1 (provisional).
- Evidence: ADR-014 explicitly strikes out industry profiles and threshold warnings/watchpoint nudges. Earlier source audit identified fixed event thresholds and alert rules (OVL-099–100).
- Proposed reconciliation and destination: Remove conflicting proposed requirements after document verification; distinguish operational security/health alarms from prohibited financial measure nudges; no exception without approved ADR.
- Design rewrite keys: `platform/intelligence`, `analytics`, `platform/alerts`, `reporting`, `automation`, `platform/books`, `platform/events`, `platform/notifications`.
- Future implementation acceptance: No industry-selected measure dashboard or financial measure threshold notification; operational alerts separately justified.
- Status: design pending; implementation deferred.

### OVL-195 — Atomic provisional account creation

- Priority: P0 (provisional).
- Evidence: ADR-015 requires account creation and posting as one act; its text describes implementation as outstanding at time of writing.
- Proposed reconciliation and destination: Accounting owns account eligibility and classification; Ledger Services resolves purposes; Database atomically commits eligible provisional account and journal; Ledger Core validates posting.
- Design rewrite keys: `accounting`, `kernel/ledger-services`, `kernel/ledger-core`, `adapters/database`, `application`.
- Future implementation acceptance: Concurrent account creation avoids duplicates; failed posting leaves no provisional account; reclassification is a transfer entry.
- Status: design pending; implementation deferred.

### OVL-196 — Control account creation prohibition

- Priority: P0 (provisional).
- Evidence: ADR-015 forbids auto-creating control accounts during posting, but permits declaring them during Book setup.
- Proposed reconciliation and destination: Accounting and Books coordinate opening chart; missing control account yields explicit policy refusal; Ledger Services resolves configured account.
- Design rewrite keys: `accounting`, `platform/books`, `kernel/ledger-services`, `adapters/database`.
- Future implementation acceptance: Missing control account never produces an invented account or partial journal; setup and posting remain distinct.
- Status: design pending; implementation deferred.

### OVL-197 — Purpose-based account resolution and legacy compatibility

- Priority: P0 (provisional).
- Evidence: ADR-018 requires one purpose lookup, unique role per account purpose, type restriction and legacy name fallback only for accounts lacking roles. Historical test counts are not current execution evidence.
- Proposed reconciliation and destination: Accounting owns purpose catalogue and chart; Ledger Services provides shared resolution; Database enforces uniqueness; xtask guards new name-based lookups. Reconcile OVL-081 and OVL-091 without inventing business-specific roles.
- Design rewrite keys: `accounting`, `kernel/ledger-services`, `adapters/database`, `xtask`, `common/classification`.
- Future implementation acceptance: Renaming/localising chart preserves posting; duplicate purposes refused; legacy fallback isolated; explicit missing purpose refusal.
- Status: design pending; implementation deferred.

### OVL-198 — Supported storage profiles and capability refusal

- Priority: P0 (provisional).
- Evidence: ADR-007 and its amendments establish PostgreSQL deployment and SQLite device targets, Neo4j read-only legacy access, shared Rust aggregation and explicit capability refusal.
- Proposed reconciliation and destination: Database owns semantic operations and capability declaration; Runtime selects supported profiles; infrastructure configures deployment. Preserve the migration tool and do not promise multi-store routing as implemented. Extends OVL-125/131.
- Design rewrite keys: `adapters/database`, `runtime`, `infrastructure/compose`, `infrastructure/kubernetes`.
- Future implementation acceptance: Unsupported capabilities refuse without silent degradation; backend conformance and migration preserve exact records and edges.
- Status: design pending; implementation deferred.

### OVL-199 — Schema evolution versus financial recovery

- Priority: P0 (provisional).
- Evidence: ADR-011 requires numbered steps, transactional version records, common planning, newer-schema refusal and tested down steps.
- Proposed reconciliation and destination: Database owns schema steps; Data and infrastructure govern recovery. Distinguish reversible schema tests from permission to erase production financial history. Extends OVL-126.
- Design rewrite keys: `adapters/database`, `data`, `infrastructure/security`.
- Future implementation acceptance: Both backends share step order; interrupted migration preserves version consistency; newer schema refuses; restoration preserves committed history.
- Status: design pending; implementation deferred.

### OVL-200 — Exchange rate authority and market observations

- Priority: P0 (provisional).
- Evidence: ADR-012 assigns dated sourced rate rows to Banking and shared currency and FX primitives to Common. It distinguishes realised, unrealised and translation differences.
- Proposed reconciliation and destination: Preserve Banking rate authority under current ADR; Common Market Data supplies observations, Currency supplies exact primitives, Accounting selects policy and recognises differences. Any relocation requires an approved ADR amendment. Extends OVL-052/065/066.
- Design rewrite keys: `banking`, `accounting`, `common/currency`, `common/market_data`, `treasury`, `reporting`.
- Future implementation acceptance: Historical rate revisions remain traceable; no silent fallback; settlement, revaluation and translation reconcile independently.
- Status: design pending; implementation deferred.

### OVL-201 — Autonomous reporting and pending financial effects

- Priority: P0 (provisional).
- Evidence: ADR-013 requires arbitrary reporting windows, no prerequisite endpoint, explicit missing policy and disclosure of unposted effects.
- Proposed reconciliation and destination: Accounting owns recognised financial views and pending status; Application orchestrates fact-to-posting; Reporting renders consistent revisions. Runtime executes due work without requiring a user to start it. Extends OVL-118/191.
- Design rewrite keys: `accounting`, `reporting`, `application`, `runtime`, `automation`.
- Future implementation acceptance: Reports before close are correct at a stated revision; missing policy refuses posting; provisional figures disclose pending effects.
- Status: design pending; implementation deferred.

### OVL-202 — Executable automation and default rule ownership

- Priority: P1 (provisional).
- Evidence: ADR-016 addresses executable action binding and initial Book rules; its scope distinguishes time-driven depreciation and closing from other financial facts.
- Proposed reconciliation and destination: Automation owns rules; Application automation-hands binds approved actions; Runtime and worker execute durable claims; Accounting owns financial policy; Books coordinates initialisation. Verify exact default activation policy before rewrite. Extends OVL-111/117/118/119.
- Design rewrite keys: `automation`, `application/automation-hands`, `runtime`, `apps/worker`, `accounting`, `platform/books`.
- Future implementation acceptance: Initialisation is idempotent; due actions are authorised and traceable; no duplicate posting; closing cannot precede required work.
- Status: design pending; implementation deferred.

### OVL-203 — Book-owned measure definitions and source vocabulary

- Priority: P1 (provisional).
- Evidence: ADR-017 establishes BookMeasure rows and six sources: accounts, documents, tax, entries, difference, percent. The window is explicit and unreadable rows report errors.
- Proposed reconciliation and destination: Accounting owns canonical financial measure evaluation; Books owns configuration lifecycle; Reporting and Analytics consume results; Intelligence cannot substitute guessed values or prohibited threshold nudges. Any vocabulary extension requires decision reconciliation.
- Design rewrite keys: `accounting`, `platform/books`, `reporting`, `analytics`, `platform/intelligence`.
- Future implementation acceptance: Editable measures use canonical sources, explicit windows and visible errors; no hidden hardcoded industry branch or silent zero.
- Status: design pending; implementation deferred.

### OVL-204 — Language policy and stale Python parity requirements

- Priority: P0 (provisional).
- Evidence: ADR-001 prohibits Python throughout the repository and requires Safe Rust backend, Go gateway and Flutter client. MONEY.md still describes Python parity migration; this is stale guidance, not permission to restore Python.
- Proposed reconciliation and destination: Preserve exact monetary contracts; replace obsolete Python-oracle requirements with independently specified Rust verification vectors and supported client contract tests. Record dependency unsafe-code review separately from crate-root prohibition.
- Design rewrite keys: `common`, `calculations/*`, `adapters/wire`, `xtask`, `workflows`.
- Future implementation acceptance: No new Python repository artifacts; exact arithmetic verified independently; dependency safety decisions documented.
- Status: design pending; implementation deferred.

### OVL-205 — Modular crate boundaries and Common ownership

- Priority: P1 (provisional).
- Evidence: ADR-003 explicitly retains Money, identifiers and hashing in existing Common and rejects duplicate foundational crates. Proposed specialist Common designs require a boundary review, not automatic package creation.
- Proposed reconciliation and destination: Retain canonical Common types; add modules or independently justified packages only with an approved dependency direction and migration. Preserve one business domain per crate.
- Design rewrite keys: `common`, `application`, `xtask`, `runtime`.
- Future implementation acceptance: No competing Money or identifier types; every proposed split has a documented coupling benefit and approved dependency graph.
- Status: design pending; implementation deferred.

### OVL-206 — Deployment and service catalogue authority

- Priority: P1 (provisional).
- Evidence: ADR-003 requires modular monolith deployment by default and generated catalog/services/catalog.yaml from gateway routes and ownership; separate deployment needs isolation, scaling or availability justification.
- Proposed reconciliation and destination: Runtime and infrastructure define deployment profiles, not one service per domain. Keep generated route catalogue authoritative; capability metadata must reference it without duplicating routes.
- Design rewrite keys: `runtime`, `infrastructure/kubernetes`, `infrastructure/compose`, `platform/capabilities`, `platform/admin`, `xtask`.
- Future implementation acceptance: Catalogue regeneration matches published routes; deployment manifests contain only justified independently deployed processes.
- Status: design pending; implementation deferred.

### OVL-207 — Published API contract and versioned compatibility

- Priority: P0 (provisional).
- Evidence: ADR-004 requires stable paths, versioned breaking changes, at least one client release deprecation, exact string money, scoped headers, pagination and idempotency. It explicitly notes opt-in pagination cannot exceed handler caps.
- Proposed reconciliation and destination: Root contracts/ owns published schemas; Application owns operation identity, adapters own transport mapping. Replace capped financial reads with complete cursor-backed queries; preserve old clients via versioned migration without weakening mandatory security.
- Design rewrite keys: `application`, `apps/api-server`, `adapters/gateway`, `adapters/wire`, `adapters/database`, `platform/tenancy`, `xtask`.
- Future implementation acceptance: Bidirectional route/schema tests, exact money round trips, complete pagination and retry tests; approved migration for incompatible changes.
- Status: design pending; implementation deferred.

### OVL-208 — External payment records and POS scope

- Priority: P1 (provisional).
- Evidence: ADR-005 limits existing payments domain to POS till support and excludes provider adapters, settlement engine, stored value, wallets and payment links from roadmap. External movement requires separately reviewed provider and licensing arrangements.
- Proposed reconciliation and destination: Payments records external financial facts and till operations; Accounting recognises effects; do not expand into custody or execution. Preserve the accepted scope unless formally revised.
- Design rewrite keys: `payments`, `accounting`, `platform/integrations`, `platform/monetization`.
- Future implementation acceptance: No custody or settlement execution introduced; external payment evidence and accounting receipts remain traceable.
- Status: design pending; implementation deferred.

### OVL-209 — Deferred developer platform and existing integration boundaries

- Priority: P1 (provisional).
- Evidence: ADR-006 defers portal, SDK generation, sandbox, extension registry and certification; specified customer or integration evidence triggers a minimal reviewed slice.
- Proposed reconciliation and destination: Keep internal integration contracts and identity infrastructure distinct from deferred public developer products. Do not interpret a proposed directory as authorisation to implement deferred features.
- Design rewrite keys: `platform/integrations`, `platform/identity`, `platform/capabilities`, `adapters/gateway`, `application`.
- Future implementation acceptance: No deferred product scope enters implementation without documented trigger and approval.
- Status: design pending; implementation deferred.

### OVL-210 — Canonical calculation paths and reconciliation index aliases

- Priority: P2 (provisional).
- Evidence: ADR-008 retains existing underscore calculation paths and forbids cosmetic renaming. Master index has both calc/ and calculations/ keys for the same family.
- Proposed reconciliation and destination: Normalise master keys to calculations/ without renaming repository paths; merge duplicate index rows, preserve all finding IDs, verify actual design filenames before rewriting.
- Design rewrite keys: `calculations/*`, `xtask`.
- Future implementation acceptance: One canonical index key per calculation package; existing package names and paths preserved.
- Status: design pending; implementation deferred.

### OVL-211 — Posting status derived from operation

- Priority: P0 (provisional).
- Evidence: ledger_book.rs create_entry routes draft separately but write_posting copies payload status with draft default; create_posting_with_receipt calls it directly. Accepted status set and backend checks not yet verified.
- Proposed reconciliation and destination: Accounting derives canonical lifecycle state from typed command; Ledger Core validates commitment state; Database refuses invalid transitions.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `application`.
- Future implementation acceptance: Test arbitrary status, receipt path, draft promotion and reversal; only valid posted commitments enter journal.
- Status: design pending; implementation deferred.

### OVL-212 — Canonical commitment payload ownership

- Priority: P0 (provisional).
- Evidence: ledger_book.rs entry_payload selects entry ID, date, description, reference, source, status and lines; optional reverses_entry_id. compute_entry_hash is delegated to Ledger Core. Other body fields including fraud metadata and timestamps are not in this payload.
- Proposed reconciliation and destination: Ledger Core owns versioned canonical commitment schema; Accounting supplies typed financial facts; distinguish mutable annotations from committed facts and preserve historical verification.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `audit`, `adapters/database`.
- Future implementation acceptance: Golden vectors across backends; mutation tests for committed fields; explicit annotation integrity policy; old hashes remain verifiable.
- Status: design pending; implementation deferred.

### OVL-213 — Legacy hash reconstruction isolation

- Priority: P1 (provisional).
- Evidence: ledger_book.rs legacy_payload parses debit and credit as f64 with zero fallback. This is a historical verification representation, not evidence that new postings use floats.
- Proposed reconciliation and destination: Isolate versioned historical verifier from exact posting and reporting; classify malformed historical evidence explicitly; no silent repair or new legacy commitments.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `audit`, `common`.
- Future implementation acceptance: Verify historical fixtures, malformed amounts and precision loss; report legacy assurance limits without changing stored history.
- Status: design pending; implementation deferred.

### OVL-214 — Account and period precondition commitment

- Priority: P0 (provisional).
- Evidence: write_posting validates account existence and periods::refusal_for before store_journal_tip and append. Backend atomic revalidation not established. Extends OVL-166 and OVL-188.
- Proposed reconciliation and destination: Accounting defines account and period policy; Database checks versioned preconditions atomically with journal commitment; Application handles conflicts and retries.
- Design rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Future implementation acceptance: Race account changes and period close against posting; no stale-policy commitment; retry revalidates.
- Status: design pending; implementation deferred.

### OVL-215 — Receipt-bearing posting path equivalence

- Priority: P0 (provisional).
- Evidence: create_posting_with_receipt calls write_posting with PostingReceipt; create_entry rejects caller reversal link and routes drafts separately. Receipt-specific persistence branch and callers not yet inspected.
- Proposed reconciliation and destination: Application defines operation identity; Accounting uses same typed posting validation for all entry doors; Database binds receipt to committed operation and result.
- Design rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Future implementation acceptance: Trace all callers; compare draft, direct, reversal and receipt paths; verify atomic receipt, replay and changed-payload refusal.
- Status: design pending; implementation deferred.

### OVL-216 — Draft lookup completeness

- Priority: P0 (provisional).
- Evidence: `domains/accounting/src/ledger_book.rs`: drafts lists at most 4000 rows; find_draft scans that list. An existing draft outside the returned window may be treated as missing.
- Proposed reconciliation and destination: Database provides scoped indexed lookup by immutable draft ID; Accounting uses it for promotion/edit/delete; Application distinguishes absence from failure.
- Design rewrite keys: `accounting`, `adapters/database`, `application`.
- Future implementation acceptance: Exercise more than 4000 drafts and direct lookup, including tenant isolation.
- Status: design pending; implementation deferred.

### OVL-217 — Draft snapshot concurrency and replay

- Priority: P0 (provisional).
- Evidence: `domains/accounting/src/ledger_book.rs`: post_draft passes the original snapshot to write_posting; edit_draft uses generic update. Backend snapshot comparison and replay semantics remain unverified.
- Proposed reconciliation and destination: Accounting defines draft revision and lifecycle; Database atomically compares revision, consumes draft and commits posting/receipt; Application recovers original outcome.
- Design rewrite keys: `accounting`, `adapters/database`, `application`.
- Future implementation acceptance: Race edit/delete/promotion and duplicate promotion; only one committed effect and deterministic receipt.
- Status: design pending; implementation deferred.

### OVL-218 — Storage error classification

- Priority: P1 (provisional).
- Evidence: `domains/accounting/src/ledger_book.rs`: get_entry, update_entry and delete_entry fall back to draft paths on any journal lookup error; post_draft uses is_ok for posted existence.
- Proposed reconciliation and destination: Database exposes typed absence, unavailable, forbidden and corruption outcomes; Accounting falls back only on confirmed absence; Application maps errors consistently.
- Design rewrite keys: `accounting`, `adapters/database`, `application`.
- Future implementation acceptance: Inject backend failures and verify no misleading not-found or alternate mutation.
- Status: design pending; implementation deferred.

### OVL-219 — Reversal authority and immutable lifecycle

- Priority: P0 (provisional).
- Evidence: `domains/accounting/src/ledger_book.rs`: write_reversal swaps exact amounts and calls write_posting; no explicit kernel mirror validation is visible in this function. delete_entry permits deletion of journal rows not marked posted. Backend safeguards unverified.
- Proposed reconciliation and destination: Ledger Core owns mirror validation and immutable commitment semantics; Accounting supplies original and correction intent; Database enforces unique reversal and prohibits deletion of committed rows regardless of display status.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `audit`.
- Future implementation acceptance: Verify exact mirror, duplicate-line multiplicity, concurrent reversal, invalid status and generic deletion refusal.
- Status: design pending; implementation deferred.

### OVL-220 — Receipt dispatch parity

- Priority: P0 (provisional).
- Evidence: `domains/accounting/src/ledger_book.rs`: write_posting dispatches seven PostingReceipt variants to dedicated append methods and returns before ordinary append/promotion branch. Backend implementations not yet read.
- Proposed reconciliation and destination: Database unifies atomic commitment invariants across all seven receipt variants and ordinary posting; Accounting supplies typed business effects; Application owns replay and recovery.
- Design rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Future implementation acceptance: Compare all receipt doors for chain, period, account, reversal and uniqueness enforcement; inject crash and retry.
- Status: design pending; implementation deferred.

### OVL-221 — Transactional predecessor and period enforcement

- Priority: P0 (provisional).
- Evidence: Both database/src/sqlite.rs and postgres.rs create_family recheck period closure and consumed predecessor inside the transaction; semantic Journal writes also compare current tip. SQLite reserves its writer with Immediate; PostgreSQL locks a schema-qualified Book advisory domain. This narrows OVL-214: period recheck exists, account recheck and all period mutation paths remain unverified.
- Proposed reconciliation and destination: Preserve Database coordination and Ledger Core preconditions; Accounting supplies period policy; Runtime handles bounded conflict retry without duplicate effects.
- Design rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`, `runtime`.
- Future implementation acceptance: Concurrent close versus append, separate connections, independent Books and stale predecessor tests; verify all period mutations share coordination.
- Status: design pending; implementation deferred.

### OVL-222 — Reversal validation at durable boundary

- Priority: P0 (provisional).
- Evidence: Both check_journal_identity implementations check original posted status, existing reversal and call verify_journal_reversal with stored original lines and proposed children. This refines OVL-219; helper delegation to Ledger Core not yet inspected.
- Proposed reconciliation and destination: Preserve atomic reversal uniqueness in Database; Ledger Core owns exact mirror semantics, Accounting correction intent.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`, `audit`.
- Future implementation acceptance: Inspect shared helper; test mismatched mirrors, duplicate reversals across connections and rollback.
- Status: design pending; implementation deferred.

### OVL-223 — Semantic journal family versus generic family writes

- Priority: P0 (provisional).
- Evidence: Both store_append_journal implementations route to create_family with FamilyWrite::Journal. Tip and identity checks are conditional on that variant and predecessor presence; generic family writes may have different checks. Public guard and predecessor helper not inspected.
- Proposed reconciliation and destination: Database must expose a single validated commitment boundary; generic CRUD cannot substitute for it. Application and Accounting use typed intent; Ledger Core defines invariants.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`, `application`.
- Future implementation acceptance: Trace all public and trait doors, verify missing predecessor and generic journal mutation refusal; preserve legitimate draft and migration operations.
- Status: design pending; implementation deferred.

### OVL-224 — Draft snapshot and receipt transaction parity

- Priority: P0 (provisional).
- Evidence: PostgreSQL consume_draft locks the scoped row FOR UPDATE, compares header and children and deletes them in the transaction. SQLite consume_draft reads scoped snapshot; journal family reserves writer. Both store_append_journal carry optional draft and receipt through FamilyWrite::Journal. Full receipt application and commit tail not inspected.
- Proposed reconciliation and destination: Database owns snapshot consumption and receipt atomicity; Application owns replay; Accounting owns lifecycle. Refines OVL-217 and OVL-220 rather than claiming absent mechanisms.
- Design rewrite keys: `adapters/database`, `accounting`, `application`.
- Future implementation acceptance: Verify all seven receipt variants, rollback after draft consumption, simultaneous edits and replay after uncertain commit.
- Status: design pending; implementation deferred.

### OVL-225 — Generic update scope and immutability guards

- Priority: P0 (provisional).
- Evidence: SQLite store_update reads a scoped record, merges patch fields and derives indexed columns from the merged record; comment says scope must not move. Upstream patch sanitisation and protected-kind guards remain unverified. No production bypass established.
- Proposed reconciliation and destination: Database enforces immutable ownership and committed journal protection at every reachable mutation boundary; Tenancy provides authoritative scope and Application supplies authorised commands.
- Design rewrite keys: `adapters/database`, `accounting`, `application`, `platform/tenancy`, `kernel/ledger-core`.
- Future implementation acceptance: Attempt forbidden scope changes and journal mutations through all public doors; verify typed refusal and unchanged records.
- Status: design pending; implementation deferred.

### OVL-226 — Mandatory typed journal commitment guards

- Priority: P0 (provisional).
- Evidence: Database src/lib.rs journal_predecessor returns None for missing or empty prev_hash; SQLite and PostgreSQL create_family condition their journal coordination on this result. Generic create_with_children dispatches separately from commit_journal. Full upstream validation and reachability not established.
- Proposed reconciliation and destination: Database must select protected write semantics by authoritative record kind and typed operation, never optional payload fields. Ledger Core validates commitment; Application supplies authorised operation. Refines OVL-223.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `application`.
- Future implementation acceptance: Missing or malformed predecessor, generic creation and unsupported status must refuse without mutation; preserve genesis and migration semantics.
- Status: design pending; implementation deferred.

### OVL-227 — Exact reversal delegation preservation

- Priority: P0 (provisional).
- Evidence: Database src/lib.rs verify_journal_reversal checks Book ownership of all lines and invokes vimbai_ledger_core::reversal::check_exact_reversal on exact parsed movements. Both backend check_journal_identity call it.
- Proposed reconciliation and destination: Preserve existing Core authority; Database owns scoped original retrieval and atomic uniqueness, Accounting correction policy. Refines OVL-222; no competing reversal algorithm.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`.
- Future implementation acceptance: Concurrent reversals, repeated accounts, large exact amounts, wrong Book and mismatched lines; exactly one committed correction.
- Status: design pending; implementation deferred.

### OVL-228 — Mandatory validated accounting date

- Priority: P0 (provisional).
- Evidence: Database src/lib.rs journal_month returns Option from entry_date and common dates::month_of; both create_family paths condition period check on Some(month). Upstream date validation not established.
- Proposed reconciliation and destination: Common Calendar owns date parsing; Accounting determines effective period; Database requires validated period identity for every financial commit. Refines OVL-214 and OVL-221.
- Design rewrite keys: `common/calendar`, `accounting`, `adapters/database`.
- Future implementation acceptance: Missing, invalid and boundary dates cannot bypass closed-period enforcement; concurrent closure tests.
- Status: design pending; implementation deferred.

### OVL-229 — Immutable scope and protected generic mutations

- Priority: P0 (provisional).
- Evidence: Both backend store_update implementations merge patch before deriving ownership columns and update by kind/id. Generic store_delete lacks visible protected-kind distinction in inspected bodies. Platform update methods also merge arbitrary fields. Upstream sanitisation, delete_owned internals and production callers remain unverified.
- Proposed reconciliation and destination: Database must enforce immutable identity/scope, protected financial record kinds and versioned conditional updates; Tenancy and Application provide verified authority. Refines OVL-225.
- Design rewrite keys: `adapters/database`, `platform/tenancy`, `application`, `kernel/ledger-core`.
- Future implementation acceptance: Direct and wrapped mutation tests reject ownership changes, journal edits/deletes and stale updates; verify cross-Book isolation.
- Status: design pending; implementation deferred.

### OVL-230 — Receipt transaction parity and authoritative evidence

- Priority: P0 (provisional).
- Evidence: Both create_family receipt matches invoke commit_payment, commit_opening_balance, commit_depreciation, accrual insertion and commit_prepayment_release using the active transaction. Extracted sections do not establish all seven complete branches or commit tails.
- Proposed reconciliation and destination: Preserve existing transactional receipt architecture; Database owns durable atomic effect and receipt, Accounting recognition, Application replay. Refines OVL-220 and OVL-224.
- Design rewrite keys: `adapters/database`, `accounting`, `application`.
- Future implementation acceptance: All seven variants tested for rollback, duplicate operations, uncertain outcomes, and receipt equality across backends.
- Status: design pending; implementation deferred.

### OVL-231 — Typed retryable commitment conflicts

- Priority: P1 (provisional).
- Evidence: Database src/lib.rs journal_tip_advanced matches StoreError::Conflict message against JOURNAL_TIP_CONFLICT string; PostgreSQL book_write uses ReadCommitted for guarded writes with advisory coordination.
- Proposed reconciliation and destination: Database owns typed conflict categories; Runtime retry budgets and Application revalidation/replay. Preserve per-Book coordination; do not assume isolation level alone guarantees correctness.
- Design rewrite keys: `adapters/database`, `runtime`, `application`.
- Future implementation acceptance: Stable error categories across wording changes; retry only safe conflicts, reread and revalidate, distinguish uncertain commit from rejection.
- Status: design pending; implementation deferred.

### OVL-232 — Atomic account relationship integrity

- Priority: P0 (provisional).
- Evidence: Both database create_family bodies insert journal lines and only link account relationships if account_id returns Some; missing account does not itself refuse in this loop.
- Proposed reconciliation and destination: Database must enforce account existence and stable identity at commit; Ledger Core defines financial invariants and Accounting owns chart policy. Refines OVL-214.
- Design rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`.
- Future implementation acceptance: Concurrent account deletion or change cannot produce an orphan posting; exact line/account relationship parity.
- Status: design pending; implementation deferred.

### OVL-233 — Period reopening semantic transition

- Priority: P0 (provisional).
- Evidence: Accounting periods.rs reopen_period reads a bounded list then uses Records::update with supplied reopened_by and date. Both backend close paths coordinate with journal writes, but reopening uses generic update.
- Proposed reconciliation and destination: Preserve coordinated close/append; Accounting owns period policy, Database atomic versioned close/reopen transition, Application and Security bind authorised actor and evidence.
- Design rewrite keys: `accounting`, `adapters/database`, `application`, `security`, `audit`.
- Future implementation acceptance: Concurrent close/reopen/append tests, stale reopen refusal and durable actor/reason evidence.
- Status: design pending; implementation deferred.

### OVL-234 — Complete period history and valid effective dates

- Priority: P0 (provisional).
- Evidence: periods.rs closed_months and reopen_period list at most 4000 records; refusal_for returns Ok(None) when month_of fails. close_period compares month rather than exact end date and permits same-month closure.
- Proposed reconciliation and destination: Use indexed complete period queries and validated Calendar dates; Accounting explicitly defines permitted early closure policy, Database enforces committed period state. Refines OVL-228.
- Design rewrite keys: `accounting`, `adapters/database`, `common/calendar`.
- Future implementation acceptance: Invalid dates refused before posting; more than 4000 historical records cannot hide a closure; policy tests for same-month closure.
- Status: design pending; implementation deferred.

### OVL-235 — Cash projection versus journal authority

- Priority: P0 (provisional).
- Evidence: Both commit_payment bodies update CASH_BANK_ACCOUNT current_balance via expense_cash_balance and insert cash entry and receipt in the journal transaction. PostgreSQL locks the cash account row.
- Proposed reconciliation and destination: Preserve atomic receipt effects; Accounting and Banking define cash register semantics, Ledger Core remains sole financial authority; Database maintains reconcilable projections, Ledger Services reads and verifies.
- Design rewrite keys: `accounting`, `banking`, `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`.
- Future implementation acceptance: Exact cash-to-journal reconciliation, concurrent updates, rollback and rebuild from authoritative history.
- Status: design pending; implementation deferred.

### OVL-236 — Semantic wrapper protection and direct mutation boundary

- Priority: P0 (provisional).
- Evidence: Database lib.rs commit_journal rejects missing stamps; Records::clean_fields rejects user_id/book_id and is called by update. Generic delete delegates directly; generic create_with_children uses FamilyWrite::Record. Both create_family bodies commit all seven receipt branches in the active transaction.
- Proposed reconciliation and destination: Preserve wrapper sanitisation and existing atomic receipt architecture. Narrow direct Graph mutation authority and protect journal kinds at all entry points; do not claim wrapper scope protection absent. Refines OVL-223/226/229/230.
- Design rewrite keys: `adapters/database`, `application`, `kernel/ledger-core`, `accounting`.
- Future implementation acceptance: Negative tests for generic journal writes/deletes and direct scope changes; all seven receipts rollback and replay consistently.
- Status: design pending; implementation deferred.

### OVL-237 — Opening balance lifecycle and durable uniqueness

- Priority: P0 (provisional).
- Evidence: `adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit. Both backend commit_opening_balance helpers check for any OPENING_BALANCE record in the Book before insertion.
- Proposed reconciliation and destination: Accounting owns opening recognition and correction policy; Database preserves transactional uniqueness and immutable provenance. Distinguish initial migration from later adjustments.
- Design rewrite keys: `accounting`, `adapters/database`, `kernel/ledger-core`, `audit`.
- Future implementation acceptance: Concurrent opening attempts yield one effect; retry returns original receipt; corrections use authorised journal entries.
- Status: design pending; implementation deferred.

### OVL-238 — Depreciation register transition and replay

- Priority: P0 (provisional).
- Evidence: `adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit. Both commit_depreciation helpers compare the expected register snapshot and check other records for the same asset and period; PostgreSQL locks the register row.
- Proposed reconciliation and destination: Assets owns asset facts; Accounting owns recognition; Database owns atomic register transition and durable operation identity. Preserve existing checks; explicitly prevent re-posting an already linked register.
- Design rewrite keys: `assets`, `accounting`, `adapters/database`, `application`.
- Future implementation acceptance: Concurrent and repeated depreciation requests produce one effect per authorised recognition identity; changed snapshot refuses.
- Status: design pending; implementation deferred.

### OVL-239 — Accrual reversal register linkage

- Priority: P0 (provisional).
- Evidence: `adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit. Both commit_accrual_reversal helpers compare expected snapshot and set reversal_entry_id and reversed_on; PostgreSQL locks the row.
- Proposed reconciliation and destination: Accounting owns accrual lifecycle; Ledger Core validates reversal; Database atomically binds the original accrual and reversal with explicit allowed-state preconditions.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `audit`.
- Future implementation acceptance: Repeated reversal and competing changes cannot replace the original reversal linkage; original entry remains immutable.
- Status: design pending; implementation deferred.

### OVL-240 — Prepayment release policy versus persistence

- Priority: P0 (provisional).
- Evidence: `adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit. Both commit_prepayment_release helpers delegate to apply_prepayment_release and update the scoped register; PostgreSQL locks the row. Shared helper body not inspected in this batch.
- Proposed reconciliation and destination: Accounting owns schedule and release eligibility; Database applies validated transition atomically with journal and receipt. Preserve shared implementation until ownership migration is verified.
- Design rewrite keys: `accounting`, `adapters/database`, `application`.
- Future implementation acceptance: Exact scheduled release, duplicate refusal, changed policy and concurrent release parity across both backends.
- Status: design pending; implementation deferred.

### OVL-241 — Evidence-based prepayment register restoration

- Priority: P0 (provisional).
- Evidence: `adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit. SQLite store_restore_prepayment_register reads original journal and lines and cash, calls verify_prepayment_restore, checks conflicting registers, reversals, release reference prefix and cash records, inserts register only in immediate transaction. PostgreSQL opening uses Book lock and cash row lock; remaining body not inspected.
- Proposed reconciliation and destination: Accounting owns repair eligibility; Database owns atomic evidence recheck and register-only restoration; Audit independently verifies original journal and repair provenance. Replace reference-prefix inference with explicit links when compatible migration approved.
- Design rewrite keys: `accounting`, `adapters/database`, `audit`, `application`.
- Future implementation acceptance: Restoration never adds or rewrites journal entries; conflicting evidence refuses; repeated request returns durable outcome; both backends prove equivalent behaviour.
- Status: design pending; implementation deferred.

### OVL-242 — Accounting-specific receipt validation ownership

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: verify_prepayment_creation and verify_accrual_journal enforce posted status, source module, reference, exact two-line account movements and positive amounts. These are existing useful checks, not evidence of duplicate implementations. Pinned baseline.
- Proposed reconciliation and destination: Accounting owns recognition and receipt policy; Ledger Core owns universal movement invariants; Database consumes validated policy evidence and rechecks persisted preconditions without a domain dependency. Application orchestrates. Preserve existing checks until equivalent contracts are proven.
- Design rewrite keys: `accounting`, `adapters/database`, `kernel/ledger-core`, `application`.
- Future implementation acceptance: Reject inconsistent accounts, amounts, references and source evidence on both backends; demonstrate no weaker alternative writer.
- Status: design pending; implementation deferred.

### OVL-243 — Prepayment schedule and release semantics

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: prepayment_release_receipt requires unique matching schedule share, exact positive movement, posted status, reference format and month-end date; apply_prepayment_release verifies schedule and rejects duplicate period in released and release_receipts arrays. Schedule verifier opening uses exact Money and unique period set; remaining body not reviewed. Pinned baseline.
- Proposed reconciliation and destination: Accounting owns schedule, allocation, release timing and history semantics; Common Calendar owns dates; Database atomically applies validated transition and enforces unique release identity. Do not infer that month-end-only policy supports all reporting requirements.
- Design rewrite keys: `accounting`, `common/calendar`, `adapters/database`, `application`.
- Future implementation acceptance: Exact allocation conservation, valid periods, partial reporting without forced close, concurrent release uniqueness, replay and historical policy version tests.
- Status: design pending; implementation deferred.

### OVL-244 — Restoration evidence identity and legacy recognition

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: verify_prepayment_restore compares full journal/cash snapshots, receipt links, empty released array and exact creation checks. prepayment_cash_amount identifies legacy cash by description prefix, status, date and positive amount. postgres.rs complete restoration transaction uses Book lock, cash row lock, conflict queries and register-only insert. Pinned baseline.
- Proposed reconciliation and destination: Accounting owns repair eligibility and explicit evidence identity; Database owns atomic snapshot checks and register-only persistence; Audit verifies provenance. Legacy description recognition is migration evidence, not a universal business identity. Preserve conservative refusal for ambiguous history.
- Design rewrite keys: `accounting`, `adapters/database`, `audit`, `application`.
- Future implementation acceptance: Restore without new journal or cash movement; refuse conflicting or changed evidence; durable replay receipt; explicit historical linkage and independent verification.
- Status: design pending; implementation deferred.

### OVL-245 — Exact cash projection and account mapping parity

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: expense_cash_balance subtracts exact Money delta, checks positive amount equals receipt total and six-place representability; explicit ledger account mapping check is conditional on PREPAYMENT. Expense mapping elsewhere remains unverified. Pinned baseline.
- Proposed reconciliation and destination: Banking owns cash account facts and projection; Accounting owns posting mapping; Database enforces atomic projection update and validated mapping; Ledger Core remains journal authority. Preserve exact arithmetic and distinguish wire boundary from internal precision.
- Design rewrite keys: `banking`, `accounting`, `adapters/database`, `kernel/ledger-core`, `common`.
- Future implementation acceptance: Expense and prepayment mapping parity, exact balances and independent journal reconciliation; invalid amount and stale projection refuse.
- Status: design pending; implementation deferred.

### OVL-246 — Fail-closed financial backend capability contract

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: default Graph::store_append_journal refuses receipts but ignores unique_reference and creates journal family before separately deleting draft. Comment explicitly identifies legacy graph and scripted tests. SQLite and PostgreSQL override with atomic paths. Pinned baseline.
- Proposed reconciliation and destination: Database owns mandatory semantic capability contract; unsupported production backends refuse financial writes and draft promotion rather than silently degrade. Keep legacy/test compatibility isolated; Runtime selects approved profile; Application enforces capability and operation identity.
- Design rewrite keys: `adapters/database`, `runtime`, `application`, `kernel/ledger-core`.
- Future implementation acceptance: Unsupported backend refuses before mutation; test doubles cannot masquerade as production; conformance proves atomic draft consumption, uniqueness and receipt parity.
- Status: design pending; implementation deferred.

### OVL-247 — Journal tip integrity versus full chain verification

- Priority: P1 (provisional).
- Evidence: adapters/database/src/lib.rs: journal_tip_from_candidates returns Ledger Core genesis for empty candidates, single tip for one, refuses no unlinked tip marker or multiple tips. This is a local structural check, not full history verification. Pinned baseline.
- Proposed reconciliation and destination: Preserve Database transactional tip check; Ledger Core owns chain verification, Audit independently verifies full history and checkpoints. Define recovery quarantine and distinguish empty Book from damaged history.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `audit`, `application`.
- Future implementation acceptance: Detect disconnected or damaged history independently of tip count; no silent repair or genesis reset; preserve valid chain extension.
- Status: design pending; implementation deferred.

### OVL-248 — HTTP financial operation composition

- Priority: P0 (provisional).
- Evidence: rust/apps/api-server/src/accounting_book.rs opening handlers delegate create_entry, post_draft and reverse_entry directly to Accounting after scope_of; no application command envelope visible in these handlers. Middleware and full route reachability not established.
- Proposed reconciliation and destination: Preserve delegation and stable routes; Application owns shared authorised operation envelope, Accounting owns recognition, Ledger Core invariants, Database commitment.
- Design rewrite keys: `apps/api-server`, `application`, `accounting`, `kernel/ledger-core`, `adapters/database`.
- Future implementation acceptance: HTTP and local execution produce equivalent receipts and refuse unauthorised operations; verify middleware and route coverage.
- Status: design pending; implementation deferred.

### OVL-249 — Encrypted replication is not journal commitment

- Priority: P0 (provisional).
- Evidence: platform/offline-sync/src/sync.rs opening documentation and constants distinguish opaque SyncEntry from JournalEntry; membership, device sequence and retry-by-entry-ID are described. Actual push implementation not yet inspected.
- Proposed reconciliation and destination: Offline Sync owns encrypted replication and transport acknowledgements; Application owns authorised financial command replay; Accounting and Ledger Core validate before Database commitment. Do not equate sync acknowledgement with posting.
- Design rewrite keys: `platform/offline-sync`, `application`, `accounting`, `kernel/ledger-core`, `adapters/database`.
- Future implementation acceptance: Test replay, changed payload under same identity, revoked device, conflicting financial operations and distinct sync versus posting receipts.
- Status: design pending; implementation deferred.

### OVL-250 — Automation depreciation completion evidence

- Priority: P0 (provisional).
- Evidence: application/automation-hands/src/lib.rs post_depreciation calls assets::fixed_assets_register::depreciate and counts Ok as charged; returned amount is copied into output. No journal receipt check visible in this function. Downstream implementation not inspected in this batch.
- Proposed reconciliation and destination: Assets supplies register facts and calculations; Application orchestrates Accounting posting and requires durable receipt before declaring financial completion. Preserve independent per-asset progress.
- Design rewrite keys: `application/automation-hands`, `application`, `assets`, `accounting`, `automation`, `adapters/database`.
- Future implementation acceptance: Trace downstream calls; demonstrate each completed asset-period has exactly one committed journal effect, including interruption and resume.
- Status: design pending; implementation deferred.

### OVL-251 — Typed automation replay and partial progress

- Priority: P0 (provisional).
- Evidence: automation-hands/src/lib.rs treats Invalid containing already recorded as already charged; successful assets can precede failed assets, then function returns a string error.
- Proposed reconciliation and destination: Automation owns run and per-item state; Application resolves durable operation identity and typed outcomes; Runtime resumes outstanding work; Database preserves receipts.
- Design rewrite keys: `application/automation-hands`, `automation`, `application`, `runtime`, `adapters/database`.
- Future implementation acceptance: Crash after each asset; resume without duplicate effects; distinguish already committed, register-only, refused and uncertain outcomes.
- Status: design pending; implementation deferred.

### OVL-252 — Automation register enumeration completeness

- Priority: P1 (provisional).
- Evidence: automation-hands/src/lib.rs calls list_assets with active filter and converts non-array result to empty list, returning success for empty. Pagination and downstream list limits not inspected.
- Proposed reconciliation and destination: Assets provides complete paginated eligible snapshot; Application refuses malformed responses and tracks coverage; Automation reports incomplete runs explicitly.
- Design rewrite keys: `application/automation-hands`, `assets`, `automation`, `application`.
- Future implementation acceptance: Large registers, malformed responses and concurrent changes cannot silently produce a successful incomplete run.
- Status: design pending; implementation deferred.

### OVL-253 — Atomic depreciation lifecycle

- Priority: P0 (provisional).
- Evidence: Assets fixed_assets_register.rs depreciate updates asset then creates DEPRECIATION_ENTRY separately; no journal commitment in this path. Automation calls this function (OVL-250).
- Proposed reconciliation and destination: Assets owns asset facts; Accounting recognises charges; Application coordinates register and journal; Database atomically commits or supports explicit recoverable pending state.
- Design rewrite keys: `assets`, `accounting`, `application`, `application/automation-hands`, `adapters/database`, `kernel/ledger-core`.
- Future implementation acceptance: Inject failure between writes; no double charge or false completion; receipt links journal and register.
- Status: design pending; implementation deferred.

### OVL-254 — Depreciation uniqueness and complete enumeration

- Priority: P0 (provisional).
- Evidence: list_assets and depreciate duplicate search each list at most 1000 records; filters run after listing.
- Proposed reconciliation and destination: Database indexed asset-period uniqueness and scoped cursor queries; Assets enumerates complete eligible population; automation checkpoints each operation.
- Design rewrite keys: `assets`, `adapters/database`, `automation`, `application/automation-hands`.
- Future implementation acceptance: Test more than 1000 assets and charges, concurrent duplicate attempts and restart.
- Status: design pending; implementation deferred.

### OVL-255 — Asset lifecycle versus carrying value

- Priority: P0 (provisional).
- Evidence: depreciate marks status disposed when net book value reaches salvage; uses to_f64_lossy comparisons; annual_percent also uses lossy comparison and defaults failed read to zero.
- Proposed reconciliation and destination: Assets separates physical disposal from depreciation exhaustion; Accounting owns recognition policy; Common exact Money comparisons; no silent invalid rate fallback.
- Design rewrite keys: `assets`, `accounting`, `common`.
- Future implementation acceptance: Test fully depreciated active asset, explicit disposal, invalid rate and exact boundary amounts.
- Status: design pending; implementation deferred.

### OVL-256 — Offline replay payload identity

- Priority: P0 (provisional).
- Evidence: sync.rs push_entries skips existing and pending entry_id matches before comparing body or claim.
- Proposed reconciliation and destination: Offline Sync binds immutable envelope digest and claim to scoped operation ID; Database enforces durable uniqueness; Application distinguishes transport acceptance from financial commitment.
- Design rewrite keys: `platform/offline-sync`, `adapters/database`, `application`, `security`.
- Future implementation acceptance: Same ID same content returns original receipt; changed content conflicts, including concurrent submissions.
- Status: design pending; implementation deferred.

### OVL-257 — Empty sync request authorisation

- Priority: P0 (provisional).
- Evidence: push_entries returns book_seq before member_of when entries empty; upstream middleware not verified.
- Proposed reconciliation and destination: Tenancy owns membership authority; Offline Sync checks it before every Book read including empty requests; Application enforces trusted scope.
- Design rewrite keys: `platform/offline-sync`, `platform/tenancy`, `application`, `security`.
- Future implementation acceptance: Unauthorised empty and nonempty pushes disclose no Book sequence; verify every transport.
- Status: design pending; implementation deferred.

### OVL-258 — Metadata ordering and protected namespaces

- Priority: P0 (provisional).
- Evidence: store_metadata updates existing row without comparing updated_at; upsert_metadata accepts nonempty key from writer. Test only checks increasing timestamps.
- Proposed reconciliation and destination: Offline Sync defines versioned deterministic metadata merge for nonfinancial data; Identity/Security own protected key evidence; Database conditional update; financial records never LWW.
- Design rewrite keys: `platform/offline-sync`, `platform/identity`, `security`, `adapters/database`.
- Future implementation acceptance: Out-of-order and equal-time concurrent writes converge; protected namespaces cannot be changed by generic metadata operations.
- Status: design pending; implementation deferred.

### OVL-259 — Book deletion lifecycle and audit retention

- Priority: P0 (provisional).
- Evidence: sync.rs checks journal and encrypted entries and other memberships, then separately deletes audit, device, membership and Book rows.
- Proposed reconciliation and destination: Books owns deletion lifecycle; Tenancy authorises; Database atomic exclusion of concurrent posting and deletion; Audit retention and evidence policy preserved; Sync removes only eligible replication data.
- Design rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `audit`, `adapters/database`, `kernel/ledger-core`.
- Future implementation acceptance: Race deletion against posting and membership changes; interruption cannot leave partially deleted Book; retain required evidence.
- Status: design pending; implementation deferred.

### OVL-260 — Atomic offline batch commitment

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/` — sync.rs::push_entries creates each SyncEntry, calls conflict::advance, updates Book and device and appends audit separately; preflight refusal is not rollback after a write failure.
- Proposed reconciliation and destination: Offline Sync owns batch semantics; Database provides a single atomic commit or an explicitly journalled recoverable protocol; Application distinguishes replication from financial commitment.
- Design rewrite keys: `platform/offline-sync`, `adapters/database`, `application`, `audit`.
- Future implementation acceptance: Inject failure at every write boundary; retry yields original durable outcome and no stranded versions, entries or audit evidence.
- Status: design pending; implementation deferred.

### OVL-261 — Concurrent sequence allocation

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/` — sync.rs::push_entries reads book_seq then increments locally before separate entry creation and Book update. Concurrent pushes can observe the same predecessor; actual database uniqueness not verified.
- Proposed reconciliation and destination: Database owns atomic per-Book sequence allocation and uniqueness; Offline Sync owns cursor semantics and device acknowledgement; Runtime coordinates bounded retries.
- Design rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`.
- Future implementation acceptance: Concurrent devices produce unique ordered sequences and monotonic acknowledged cursors; crash and replay cannot lose accepted entries.
- Status: design pending; implementation deferred.

### OVL-262 — Conflict plan compare-and-commit

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/` — conflict.rs::plan reads held versions before writes; advance independently reads and updates or creates version rows without visible expected-version comparison.
- Proposed reconciliation and destination: Offline Sync owns conflict decisions; Database validates expected versions and commits entries and version changes together.
- Design rewrite keys: `platform/offline-sync`, `adapters/database`.
- Future implementation acceptance: Two competing protected claims cannot both commit from the same version; stale plans fail without side effects.
- Status: design pending; implementation deferred.

### OVL-263 — Latest version within a batch

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/` — conflict.rs::plan uses picture.iter().find and picture.push for each accepted claim; a third consecutive claim sees the first recorded version, not the latest.
- Proposed reconciliation and destination: Offline Sync replaces running picture with keyed latest state; preserve deterministic input ordering and explicit conflicts.
- Design rewrite keys: `platform/offline-sync`.
- Future implementation acceptance: Test three or more consecutive changes to one key, interleaved keys, stale claims and replay; versions strictly advance.
- Status: design pending; implementation deferred.

### OVL-264 — Authoritative conflict classification

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/` — conflict.rs::Claim accepts client key; family_of splits at colon; MAY_LOSE_UPDATES permits six families; sync.rs permits omitted claims. Opaque payload cannot establish actual financial intent at server.
- Proposed reconciliation and destination: Offline Sync owns authenticated envelope and conflict policy; Security verifies declaration provenance; Application and Ledger Core validate financial effects at authorised plaintext execution boundary. Do not require server decryption of private Books.
- Design rewrite keys: `platform/offline-sync`, `security`, `application`, `kernel/ledger-core`.
- Future implementation acceptance: Mismatched or missing declarations cannot authorise financial mutation; encrypted replication acknowledgement never substitutes for financial commitment.
- Status: design pending; implementation deferred.

### OVL-265 — Exact version and sequence representation

- Priority: P1 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/` — conflict.rs::Claim::parse and version_of use number(...) as i64; plan increments current + 1; sync.rs::push_entries increments seq; pull uses numeric conversion.
- Proposed reconciliation and destination: Common supplies strict integer/version primitives as appropriate; Offline Sync owns protocol representation and Database exact storage; checked overflow and malformed input refusal.
- Design rewrite keys: `common`, `platform/offline-sync`, `adapters/database`.
- Future implementation acceptance: Reject fractional, missing, out-of-range and malformed versions; verify boundary and overflow behaviour without silent coercion.
- Status: design pending; implementation deferred.

### OVL-266 — Governed lossy conflict policy

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/` — conflict.rs::may_lose_updates permits note, draft, preference, view, setting, template; plan accepts any unequal version for these families, including future claims.
- Proposed reconciliation and destination: Offline Sync owns versioned conflict policy; Books and Security define protected settings; financial drafts require explicit revision semantics; no last-write-wins for financial commitments or security policy.
- Design rewrite keys: `platform/offline-sync`, `platform/books`, `security`.
- Future implementation acceptance: Reject future versions; verify protected settings and financial drafts cannot silently lose updates; record policy version and conflict outcome.
- Status: design pending; implementation deferred.

### OVL-267 — Shared persistence verified scope

- Priority: P0 (provisional).
- Evidence: adapters/database/src/shared.rs: SharedRecords::new accepts arbitrary RecordKind; get/create/update/delete accept a Book ID and rely explicitly on caller membership checks. Book scoping and rejection of user_id are existing safeguards, not proof of authorisation.
- Proposed reconciliation and destination: Tenancy and Access Control establish authoritative scope; Application supplies operation-bound evidence; Database requires verified scope for protected records, with narrowly defined bootstrap and internal capabilities. Preserve Book ownership separate from authorship.
- Design rewrite keys: `adapters/database`, `platform/tenancy`, `platform/access-control`, `application`, `security`, `platform/offline-sync`.
- Future implementation acceptance: Cross-Book denial, revoked membership and direct writer tests; preserve legitimate shared access.
- Status: design pending; implementation deferred.

### OVL-268 — Cross-Book discovery capability

- Priority: P0 (provisional).
- Evidence: adapters/database/src/shared.rs: everywhere accepts arbitrary property and value and delegates to store_shared_everywhere without actor context. Intended for membership discovery; other caller reachability unverified.
- Proposed reconciliation and destination: Tenancy owns membership discovery; Database exposes purpose-limited cross-Book query capability; Application authorises subject and purpose, Audit records privileged discovery.
- Design rewrite keys: `adapters/database`, `platform/tenancy`, `application`, `security`, `audit`.
- Future implementation acceptance: Reject unrelated subject/property access; demonstrate authorised membership discovery without unrestricted cross-Book enumeration.
- Status: design pending; implementation deferred.

### OVL-269 — Shared record immutable identity

- Priority: P0 (provisional).
- Evidence: adapters/database/src/shared.rs: update cleans fields and removes book_id and user_id but does not remove id. Backend identity enforcement not inspected in this batch.
- Proposed reconciliation and destination: Database owns immutable record identity and protected-kind field constraints; Offline Sync owns permitted semantic transitions. Reject identity changes at every write door.
- Design rewrite keys: `adapters/database`, `platform/offline-sync`, `security`.
- Future implementation acceptance: Test id mutation, ownership mutation and protected record transitions across both backends.
- Status: design pending; implementation deferred.

### OVL-270 — Explicit tenancy route exemptions

- Priority: P0 (provisional).
- Evidence: rust/apps/api-server/src/tenancy_gate.rs: BOOK_LESS includes /health, /books, /identity, /ws and check uses starts_with. Actual mounted paths and handler-level protections not yet fully inspected.
- Proposed reconciliation and destination: Application declares operation scope; API and Gateway apply exact method/route policies derived from the same contract; Tenancy retains allows as canonical membership authority.
- Design rewrite keys: `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`.
- Future implementation acceptance: Inventory every mounted route including version aliases; test prefix collisions and protected WebSocket/Book operations.
- Status: design pending; implementation deferred.

### OVL-271 — Mandatory scope and trusted actor context

- Priority: P0 (provisional).
- Evidence: rust/apps/api-server/src/tenancy_gate.rs: missing or blank user/book header passes to downstream handlers; header values assumed injected by gateway. No proof of complete downstream enforcement or direct ingress isolation.
- Proposed reconciliation and destination: Identity establishes actor evidence; Application requires declared operation scope; API/Gateway/Runtime enforce trusted ingress and local actor binding, not arbitrary client headers.
- Design rewrite keys: `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`, `runtime`.
- Future implementation acceptance: Test missing/blank/forged context in gateway, direct engine and local runtime profiles; explicitly authorise Book-less operations.
- Status: design pending; implementation deferred.

### OVL-272 — Missing Book versus authorised bootstrap

- Priority: P0 (provisional).
- Evidence: rust/apps/api-server/src/tenancy_gate.rs: tenancy::access::allows NotFound proceeds to handler, while other errors refuse. membership_answer maps NotFound to 404. Downstream mutation behaviour unverified.
- Proposed reconciliation and destination: Tenancy owns existence and membership decision; Books lifecycle bootstrap uses explicit operation capability; Application rejects missing Book for ordinary financial mutations, preserving legitimate creation.
- Design rewrite keys: `apps/api-server`, `application`, `platform/tenancy`, `platform/books`, `adapters/database`, `security`.
- Future implementation acceptance: Missing Book cannot acquire financial rows through ordinary mutation; authorised creation remains functional; distinguish unavailable store from absence.
- Status: design pending; implementation deferred.

### OVL-273 — Shared backend immutable identity and scope

- Priority: P0 (provisional).
- Evidence: Both adapters/database/src/sqlite.rs shared_update and postgres.rs store_shared_update read by kind, Book and ID, merge all supplied patch fields, derive indexed ownership from merged properties and update by kind and ID alone. SharedRecords sanitises ownership but not ID; raw trait calls have no equivalent sanitisation in these bodies.
- Proposed reconciliation and destination: Database must enforce immutable identity and scope at every native mutation door; Tenancy supplies verified scope and Application restricts mutation capability.
- Design rewrite keys: `adapters/database`, `platform/tenancy`, `application`.
- Future implementation acceptance: Reject ownership or identity changes even through direct backend calls; assert JSON and indexed identity parity and Book-scoped affected-row checks.
- Status: design pending; implementation deferred.

### OVL-274 — Shared optimistic concurrency and lost updates

- Priority: P0 (provisional).
- Evidence: SQLite shared_update holds its connection lock; PostgreSQL store_shared_update uses self.with and a read followed by update. Neither shown body uses an expected version predicate or explicit transactional row lock. Instance-local coordination is not proof of multi-connection safety.
- Proposed reconciliation and destination: Database owns atomic compare-and-update; Offline Sync owns expected-version protocol; Application handles typed conflicts.
- Design rewrite keys: `adapters/database`, `platform/offline-sync`, `application`.
- Future implementation acceptance: Concurrent writers using independent connections cannot silently overwrite each other; test stale revisions and retries.
- Status: design pending; implementation deferred.

### OVL-275 — Scoped edge identity and deletion

- Priority: P0 (provisional).
- Evidence: SQLite remove_record and PostgreSQL delete_record delete scoped records and then edges by from_id or to_id alone in a transaction. Record insert conflict key in SQLite is kind,id; global uniqueness across kinds has not been established. children_of joins on ID and child kind without explicit Book predicate.
- Proposed reconciliation and destination: Database owns unambiguous edge endpoint identity and referential integrity; Ledger Core defines immutable financial relationships; Ledger Services reads verified relationships.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`.
- Future implementation acceptance: Test same-ID records across kinds and Books; deletion and traversal must never affect unrelated edges. Preserve transactional deletion for eligible records only.
- Status: design pending; implementation deferred.

### OVL-276 — Bounded shared query execution

- Priority: P1 (provisional).
- Evidence: SQLite shared_where and shared_everywhere pass i64::MAX as usize to matching_by; PostgreSQL equivalents query without LIMIT and materialise all matching rows.
- Proposed reconciliation and destination: Database owns indexed seek and bounded streaming; Offline Sync consumes resumable pages; Application distinguishes complete processing from partial results.
- Design rewrite keys: `adapters/database`, `platform/offline-sync`, `application`.
- Future implementation acceptance: Large Book and cross-Book discovery tests demonstrate bounded memory, complete traversal and stable continuation; no silent truncation.
- Status: design pending; implementation deferred.

### OVL-277 — Canonical record identity in cursor traversal

- Priority: P1 (provisional).
- Evidence: Both listed_after helpers seek and sort by JSON props.id rather than the indexed record ID. Shared update merges arbitrary properties at native boundary, so identity parity is not established by those functions.
- Proposed reconciliation and destination: Database owns canonical identity and stable cursor semantics; Ledger Services consumes complete verified read windows.
- Design rewrite keys: `adapters/database`, `kernel/ledger-services`.
- Future implementation acceptance: Reject mismatched IDs, test migration detection and cursor completeness with concurrent writes under a documented snapshot contract.
- Status: design pending; implementation deferred.

### OVL-278 — Account lookup ambiguity at commitment

- Priority: P0 (provisional).
- Evidence: PostgreSQL account_id selects a Book account by account_number ordered newest first LIMIT 1. The helper does not itself detect multiple matching accounts; schema uniqueness and upstream checks remain unverified.
- Proposed reconciliation and destination: Accounting owns account numbering policy; Database enforces scoped uniqueness and refuses ambiguous account resolution; Ledger Core validates authoritative account references.
- Design rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`.
- Future implementation acceptance: Prove unique account number per Book or explicit versioned mapping; ambiguous or absent account must refuse posting atomically.
- Status: design pending; implementation deferred.

### OVL-279 — Journal durable uniqueness

- Priority: P0 (provisional).
- Evidence: Both SCHEMA arrays define ordinary predecessor, source-reference and reversal indexes, not unique indexes. Existing guarded transactions provide protection but not independent schema uniqueness. Source: `rust/crates/adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit.
- Proposed reconciliation and destination: Database owns durable constraints and atomic commitment; Ledger Core defines predecessor and reversal invariants; Accounting defines applicable reference policy. Preserve legitimate reference reuse and migrate existing conflicts without rewriting history.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`.
- Future implementation acceptance: Concurrent and alternative writer tests prove one successor and one permitted reversal; operation identity uniqueness is scoped and policy-aware.
- Status: design pending; implementation deferred.

### OVL-280 — Account number uniqueness

- Priority: P0 (provisional).
- Evidence: Both four-step schemas lack a unique Book/account-number constraint. PostgreSQL account_id selects LIMIT 1 as recorded in OVL-278. Source: `rust/crates/adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit.
- Proposed reconciliation and destination: Accounting owns chart identity policy; Database enforces unique canonical account identity and rejects ambiguous historical records; Audit verifies migration.
- Design rewrite keys: `adapters/database`, `accounting`, `audit`.
- Future implementation acceptance: Duplicate account numbers are refused or quarantined; historical postings remain intact.
- Status: design pending; implementation deferred.

### OVL-281 — Edge referential integrity

- Priority: P0 (provisional).
- Evidence: Both edge tables have primary key (from_id,label,to_id) but no declared foreign keys; record primary key is (kind,id). SQLite enables foreign_keys on file open, which alone cannot enforce absent references. Source: `rust/crates/adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit.
- Proposed reconciliation and destination: Database owns typed scoped endpoints and referential integrity; Ledger Core owns financial relationship invariants. Choose global identity or composite endpoint identity through approved design.
- Design rewrite keys: `adapters/database`, `kernel/ledger-core`, `audit`.
- Future implementation acceptance: Orphan and cross-scope edges refused; deletion cannot remove unrelated edges; migration detects ambiguity.
- Status: design pending; implementation deferred.

### OVL-282 — Canonical stored identity consistency

- Priority: P0 (provisional).
- Evidence: Both records tables permit nullable indexed Book/user fields and do not declare checks equating indexed identity with JSON properties. Some kinds legitimately lack scope. Source: `rust/crates/adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit.
- Proposed reconciliation and destination: Database enforces kind-specific scope and canonical identity consistency; preserve valid global records; Security supplies verified scope, not a second identity store.
- Design rewrite keys: `adapters/database`, `security`.
- Future implementation acceptance: Mismatch between stored ID, scope and JSON refused; global and Book-owned kinds retain distinct rules.
- Status: design pending; implementation deferred.

### OVL-283 — Atomic SQLite rollback version

- Priority: P0 (provisional).
- Evidence: SQLite rollback commits step.down then deletes/inserts schema_version outside the transaction. Previously inspected PostgreSQL rollback updates version within the same transaction. Source: `rust/crates/adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit.
- Proposed reconciliation and destination: Database migration machinery must atomically update schema and version in both directions; Runtime coordinates maintenance; Audit preserves recovery evidence. Append migration steps, do not edit shipped history.
- Design rewrite keys: `adapters/database`, `runtime`, `audit`.
- Future implementation acceptance: Crash injection at every rollback boundary leaves old or new schema/version pair, never mixed; refuse unsupported versions.
- Status: design pending; implementation deferred.

### OVL-284 — PostgreSQL active connection admission

- Priority: P1 (provisional).
- Evidence: PostgresGraph connection opens a new client when idle pool empty; capacity only checked when returning healthy client. with spawns a scoped thread and joins synchronously. Source: `rust/crates/adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit.
- Proposed reconciliation and destination: Database owns bounded active connection acquisition and typed timeout; Runtime owns admission/deadline and blocking execution budgets. No duplicate pools.
- Design rewrite keys: `adapters/database`, `runtime`.
- Future implementation acceptance: Concurrent load respects configured active limit, deadlines and cancellation; no unbounded thread growth.
- Status: design pending; implementation deferred.

### OVL-285 — Monotonic database ordering

- Priority: P1 (provisional).
- Evidence: PostgreSQL version() returns SystemTime epoch microseconds, or zero on error; no monotonic or uniqueness guarantee. This storage ordering is distinct from Book sync sequence. Source: `rust/crates/adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit.
- Proposed reconciliation and destination: Database owns stable ordering with unique tie-breaker or transactional sequence; Offline Sync owns protocol sequence; Runtime/Common supply clock evidence without treating wall time as causality.
- Design rewrite keys: `adapters/database`, `platform/offline-sync`, `runtime`.
- Future implementation acceptance: Equal timestamps and clock regression do not skip or duplicate cursor results; sync sequence independently verified.
- Status: design pending; implementation deferred.

### OVL-286 — Protected PostgreSQL transport

- Priority: P0 (provisional).
- Evidence: PostgresGraph connection uses Client::connect with NoTls. Actual deployment network protection and local socket configuration not verified. Source: `rust/crates/adapters/database/src/sqlite.rs` and `postgres.rs`, pinned commit.
- Proposed reconciliation and destination: Infrastructure Security owns deployment transport requirements; Database implements verified secure connection profiles; explicit approved local exception only, no silent downgrade.
- Design rewrite keys: `adapters/database`, `infrastructure/security`, `security`.
- Future implementation acceptance: Remote deployment rejects unprotected or unverified transport; certificate rotation and failure tested; local exception documented.
- Status: design pending; implementation deferred.

### OVL-287 — Sequence retrieval must preserve failure

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/sync.rs`: book_seq maps every book_of error to zero and converts seq through number as i64. A missing or unavailable Book is indistinguishable from genesis at this helper.
- Proposed reconciliation and destination: Offline Sync owns sequence semantics; Database supplies typed durable sequence retrieval; Runtime handles transient failures.
- Design rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`.
- Future implementation acceptance: Only explicitly initialised Books return zero; inject missing, forbidden, malformed and unavailable states and refuse advancement.
- Status: design pending; implementation deferred.

### OVL-288 — Atomic Book bootstrap

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/sync.rs`: create_book separately creates BOOK, owner MEMBERSHIP, optional wrapped key and audit; no enclosing transaction visible.
- Proposed reconciliation and destination: Books owns lifecycle, Tenancy initial ownership, Identity/Security key policy, Application orchestrates, Database commits bootstrap atomically or uses recoverable intent.
- Design rewrite keys: `platform/books`, `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `audit`, `platform/offline-sync`.
- Future implementation acceptance: Failure at each step leaves no usable partial Book; retry returns original outcome; encrypted profile requires valid key evidence.
- Status: design pending; implementation deferred.

### OVL-289 — Owner promotion and membership transition authority

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/sync.rs`: update_member accepts any ROLES value including owner while refusing modification of an existing owner. No explicit owner promotion rule in this function; upstream restrictions unverified.
- Proposed reconciliation and destination: Tenancy owns owner transitions and ADR-010 last-owner rule; Security and Application enforce authorised transition; Offline Sync replicates it, Database compares membership revision.
- Design rewrite keys: `platform/tenancy`, `security`, `application`, `platform/offline-sync`, `adapters/database`, `audit`.
- Future implementation acceptance: Test admin promotion, concurrent revocation, owner transfer and duplicate memberships against approved policy; no implicit privilege escalation.
- Status: design pending; implementation deferred.

### OVL-290 — Invitation acceptance and key availability

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/sync.rs`: accept_invite changes invited to active before reading wrapped metadata, defaults absent key to empty, then appends audit.
- Proposed reconciliation and destination: Tenancy owns invitation state; Identity/Security own recipient-bound key evidence; Application coordinates activation and Database atomic transition; Offline Sync delivers encrypted material.
- Design rewrite keys: `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `platform/offline-sync`, `audit`.
- Future implementation acceptance: Missing or invalid key does not activate an encrypted membership; retries recover receipt; concurrent acceptance/revocation has defined outcome.
- Status: design pending; implementation deferred.

### OVL-291 — Device enrolment and revocation evidence

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/sync.rs`: register_device checks membership, creates device with generated ID and zero last_seen_seq, then appends audit. No atomic evidence or device proof in this function.
- Proposed reconciliation and destination: Identity owns device credential evidence; Tenancy membership; Security enrolment policy; Offline Sync replication cursor; Database and Application coordinate durable registration.
- Design rewrite keys: `platform/identity`, `platform/tenancy`, `security`, `platform/offline-sync`, `application`, `adapters/database`, `audit`.
- Future implementation acceptance: Bind device to authenticated principal and Book, prove credential and revocation checks, atomic enrolment receipt; no duplicate enrolment on retry.
- Status: design pending; implementation deferred.

### OVL-292 — Membership departure and audit atomicity

- Priority: P0 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/sync.rs`: leave_book refuses owner departure, updates membership to revoked, then separately appends audit.
- Proposed reconciliation and destination: Tenancy owns revocation and last-owner policy; Security invalidates access evidence; Database commits transition and audit intent; Offline Sync handles revocation propagation.
- Design rewrite keys: `platform/tenancy`, `security`, `adapters/database`, `platform/offline-sync`, `audit`, `application`.
- Future implementation acceptance: Crash between transition and evidence cannot lose audit; stale device cannot commit after revocation under defined offline policy.
- Status: design pending; implementation deferred.

### OVL-293 — Strict sync pagination contract

- Priority: P1 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/sync.rs`: stated_limit uses number as i64 then clamp(1,1000); pull_entries scans and sorts all matching entries before truncation (prior inspection).
- Proposed reconciliation and destination: Offline Sync owns cursor semantics; Database indexed seek; Runtime configurable resource budgets; Application validates request contract. Preserve compatible defaults under ADR-004.
- Design rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`, `application`.
- Future implementation acceptance: Reject malformed/fractional limits under versioned contract; stable cursor and no skipped or repeated entries during concurrent writes; bounded memory.
- Status: design pending; implementation deferred.

### OVL-294 — Verified request actor context

- Priority: P0 (provisional).
- Evidence: `rust/apps/api-server/src/records.rs`, first 14,000 characters at pinned commit. scope_of, scope_in and user_scope_of construct BookScope from nonempty x-user-id headers; no credential verification occurs in these constructors. This refines OVL-271; trusted ingress and local runtime enforcement remain unverified.
- Proposed reconciliation and destination: Platform Identity verifies credentials; Application accepts authenticated actor context; API translates trusted ingress evidence, never raw client assertions. Preserve missing-header refusals.
- Design rewrite keys: `apps/api-server`, `platform/identity`, `application`, `security`.
- Future implementation acceptance: Test direct, gateway and local ingress with spoofed, absent, expired and valid identity evidence.
- Status: design pending; implementation deferred.

### OVL-295 — Path-target Book authorisation

- Priority: P0 (provisional).
- Evidence: `rust/apps/api-server/src/records.rs`, first 14,000 characters at pinned commit. scope_in takes the path Book and header actor; documentation explicitly makes path win over header. Tenancy gate previously inspected checks header Book or exempts /books prefix. Actual route-specific checks remain to be inventoried.
- Proposed reconciliation and destination: Tenancy owns target membership policy; Application enforces operation-specific invitation/bootstrap exceptions; API resolves target before enforcement.
- Design rewrite keys: `apps/api-server`, `platform/tenancy`, `application`, `security`.
- Future implementation acceptance: Test conflicting header/path Books, invited and revoked actors, and legitimate invitation acceptance.
- Status: design pending; implementation deferred.

### OVL-296 — Internal pagination cursor provenance

- Priority: P1 (provisional).
- Evidence: `rust/apps/api-server/src/records.rs`, first 14,000 characters at pinned commit. scope_of and scope_in accept x-vimbai-after directly into BookScope; comments say upstream layer supplies it. No validation in these constructors.
- Proposed reconciliation and destination: API pagination owns cursor validation and binding to actor, Book, query and snapshot; Database performs indexed seek. Preserve published pagination contract.
- Design rewrite keys: `apps/api-server`, `adapters/database`, `security`.
- Future implementation acceptance: Reject forged, cross-Book and incompatible cursors; verify stable complete traversal.
- Status: design pending; implementation deferred.

### OVL-297 — Public errors and protected diagnostics

- Priority: P1 (provisional).
- Evidence: `rust/apps/api-server/src/records.rs`, first 14,000 characters at pinned commit. fail maps StoreError::Graph to BAD_GATEWAY and serialises error.to_string(); backend errors may include detailed database causes. No actual sensitive disclosure demonstrated.
- Proposed reconciliation and destination: API maps typed errors to stable public envelope; Runtime and Security govern redacted protected diagnostics and correlation IDs.
- Design rewrite keys: `apps/api-server`, `runtime`, `security`, `adapters/database`.
- Future implementation acceptance: Inject backend faults; verify no credentials, private records or internal connection details in public responses.
- Status: design pending; implementation deferred.

### OVL-298 — Explicit backend capability selection

- Priority: P0 (provisional).
- Evidence: `rust/apps/api-server/src/records.rs`, first 14,000 characters at pinned commit. from_env selects SQLite by .db suffix, otherwise FileGraph; errors return None and routes may not mount. This refines earlier compatibility backend findings.
- Proposed reconciliation and destination: Runtime owns explicit deployment profile and readiness; Database exposes capabilities; API composition refuses unsupported financial writes. Preserve legacy read/migration access.
- Design rewrite keys: `apps/api-server`, `runtime`, `adapters/database`, `application`.
- Future implementation acceptance: Test wrong extension, unavailable backend, legacy file and required atomic-write capability; no silent downgrade.
- Status: design pending; implementation deferred.

### OVL-299 — Complete legacy migration enumeration

- Priority: P0 (provisional).
- Evidence: `rust/apps/api-server/src/records.rs`, first 14,000 characters at pinned commit. open_device_store calls Dump::take(&json, 100_000) before restore. Dump completeness semantics not reverified here; truncation is a risk, not established.
- Proposed reconciliation and destination: Database owns complete snapshot export/import and manifest verification; Runtime coordinates resumable migration; Audit verifies counts and commitments.
- Design rewrite keys: `apps/api-server`, `adapters/database`, `runtime`, `audit`.
- Future implementation acceptance: Migrate datasets exceeding 100000 records; verify all records, edges and financial commitments or explicitly refuse incomplete export.
- Status: design pending; implementation deferred.

### OVL-300 — Migration readiness and source retention

- Priority: P0 (provisional).
- Evidence: `rust/apps/api-server/src/records.rs`, first 14,000 characters at pinned commit. open_device_store logs legacy open/dump/restore failures then returns SQLite; successful restore attempts rename with ignored result. Existing source retention intent is valuable.
- Proposed reconciliation and destination: Database owns durable migration state and verified restoration; Runtime gates readiness and recovery; API exposes explicit migration status. Never declare an unverified destination authoritative.
- Design rewrite keys: `apps/api-server`, `adapters/database`, `runtime`, `audit`, `application`.
- Future implementation acceptance: Inject failures at export, restore, verification and rename; retry safely, preserve source, prevent partial destination writes.
- Status: design pending; implementation deferred.

## 4. Design rewrite index

This index identifies affected design documents, not permission to edit source. Domain keys resolve to `domains/<key>/<UPPERCASE-KEY>-DESIGN.md`, with underscores replaced by hyphens. Domain Identity has two existing designs and requires canonicalisation. The following exceptions and discovery gates apply.

| Component | Design document or discovery gate | Findings |
|---|---|---|
| `accounting` | domains/accounting/ACCOUNTING-DESIGN.md | OVL-002, OVL-003, OVL-007, OVL-008, OVL-009, OVL-012, OVL-013, OVL-014, OVL-018, OVL-023, OVL-028, OVL-031, OVL-034, OVL-035, OVL-039, OVL-040, OVL-041, OVL-043, OVL-052, OVL-053, OVL-056, OVL-059, OVL-060, OVL-065, OVL-069, OVL-070, OVL-071, OVL-072, OVL-074, OVL-077, OVL-079, OVL-080, OVL-081, OVL-083, OVL-085, OVL-087, OVL-091, OVL-092, OVL-101, OVL-105, OVL-110, OVL-117, OVL-118, OVL-120, OVL-122, OVL-123, OVL-124, OVL-129, OVL-148, OVL-149, OVL-150, OVL-151, OVL-152, OVL-153, OVL-154, OVL-163, OVL-164, OVL-166, OVL-167, OVL-168, OVL-177, OVL-178, OVL-179, OVL-184, OVL-186, OVL-187, OVL-188, OVL-191, OVL-193, OVL-195, OVL-196, OVL-197, OVL-200, OVL-201, OVL-202, OVL-203, OVL-208, OVL-211, OVL-212, OVL-213, OVL-214, OVL-215, OVL-216, OVL-217, OVL-218, OVL-219, OVL-220, OVL-221, OVL-222, OVL-223, OVL-224, OVL-225, OVL-227, OVL-228, OVL-230, OVL-232, OVL-233, OVL-234, OVL-235, OVL-236, OVL-237, OVL-238, OVL-239, OVL-240, OVL-241, OVL-242, OVL-243, OVL-244, OVL-245, OVL-248, OVL-249, OVL-250, OVL-253, OVL-255, OVL-278, OVL-279, OVL-280 |
| `adapters` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-036, OVL-083, OVL-089, OVL-090, OVL-091, OVL-097, OVL-104 |
| `adapters/database` | adapters/database/DATABASE-DESIGN.md | OVL-110, OVL-111, OVL-113, OVL-119, OVL-121, OVL-122, OVL-123, OVL-124, OVL-125, OVL-126, OVL-127, OVL-130, OVL-131, OVL-139, OVL-142, OVL-143, OVL-147, OVL-156, OVL-158, OVL-162, OVL-163, OVL-164, OVL-165, OVL-166, OVL-167, OVL-168, OVL-169, OVL-174, OVL-183, OVL-184, OVL-186, OVL-188, OVL-189, OVL-190, OVL-191, OVL-192, OVL-195, OVL-196, OVL-197, OVL-198, OVL-199, OVL-207, OVL-211, OVL-212, OVL-214, OVL-215, OVL-216, OVL-217, OVL-218, OVL-219, OVL-220, OVL-221, OVL-222, OVL-223, OVL-224, OVL-225, OVL-226, OVL-227, OVL-228, OVL-229, OVL-230, OVL-231, OVL-232, OVL-233, OVL-234, OVL-235, OVL-236, OVL-237, OVL-238, OVL-239, OVL-240, OVL-241, OVL-242, OVL-243, OVL-244, OVL-245, OVL-246, OVL-247, OVL-248, OVL-249, OVL-250, OVL-251, OVL-253, OVL-254, OVL-256, OVL-258, OVL-259, OVL-260, OVL-261, OVL-262, OVL-265, OVL-267, OVL-268, OVL-269, OVL-272, OVL-273, OVL-274, OVL-275, OVL-276, OVL-277, OVL-278, OVL-279, OVL-280, OVL-281, OVL-282, OVL-283, OVL-284, OVL-285, OVL-286, OVL-287, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-293, OVL-296, OVL-297, OVL-298, OVL-299, OVL-300 |
| `adapters/gateway` | adapters/gateway/RUST-GATEWAY-DESIGN.md | OVL-114, OVL-128, OVL-132, OVL-140, OVL-142, OVL-158, OVL-159, OVL-189, OVL-190, OVL-207, OVL-209, OVL-270, OVL-271 |
| `adapters/wire` | adapters/wire/WIRE-DESIGN.md | OVL-122, OVL-129, OVL-130, OVL-144, OVL-158, OVL-160, OVL-173, OVL-184, OVL-204, OVL-207 |
| `analytics` | domains/analytics/ANALYTICS-DESIGN.md | OVL-029, OVL-031, OVL-038, OVL-073, OVL-084, OVL-194, OVL-203 |
| `application` | application/APPLICATION-DESIGN.md | OVL-043, OVL-083, OVL-087, OVL-094, OVL-097, OVL-103, OVL-105, OVL-110, OVL-115, OVL-116, OVL-117, OVL-118, OVL-119, OVL-121, OVL-123, OVL-124, OVL-129, OVL-130, OVL-140, OVL-141, OVL-147, OVL-158, OVL-159, OVL-160, OVL-163, OVL-164, OVL-165, OVL-166, OVL-167, OVL-169, OVL-170, OVL-172, OVL-173, OVL-177, OVL-178, OVL-180, OVL-181, OVL-182, OVL-186, OVL-190, OVL-191, OVL-195, OVL-201, OVL-205, OVL-207, OVL-209, OVL-211, OVL-214, OVL-215, OVL-216, OVL-217, OVL-218, OVL-220, OVL-223, OVL-224, OVL-225, OVL-226, OVL-229, OVL-230, OVL-231, OVL-233, OVL-236, OVL-238, OVL-240, OVL-241, OVL-242, OVL-243, OVL-244, OVL-246, OVL-247, OVL-248, OVL-249, OVL-250, OVL-251, OVL-252, OVL-253, OVL-256, OVL-257, OVL-260, OVL-264, OVL-267, OVL-268, OVL-270, OVL-271, OVL-272, OVL-273, OVL-274, OVL-276, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-293, OVL-294, OVL-295, OVL-298, OVL-300 |
| `application/automation-hands` | application/automation-hands/AUTOMATION-HANDS-DESIGN.md | OVL-111, OVL-117, OVL-118, OVL-119, OVL-120, OVL-121, OVL-137, OVL-202, OVL-250, OVL-251, OVL-252, OVL-253, OVL-254 |
| `apps/api-server` | rust/apps/api-server/API-SERVER-DESIGN.md | OVL-108, OVL-109, OVL-110, OVL-113, OVL-125, OVL-128, OVL-131, OVL-138, OVL-160, OVL-163, OVL-170, OVL-173, OVL-189, OVL-207, OVL-248, OVL-270, OVL-271, OVL-272, OVL-294, OVL-295, OVL-296, OVL-297, OVL-298, OVL-299, OVL-300 |
| `apps/local-runtime` | rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md | OVL-108, OVL-109, OVL-113, OVL-114, OVL-125, OVL-128, OVL-170 |
| `apps/sync-server` | rust/apps/sync-server/SYNC-SERVER-DESIGN.md | OVL-108, OVL-109, OVL-113, OVL-114, OVL-125, OVL-128, OVL-131, OVL-138, OVL-170 |
| `apps/worker` | rust/apps/worker/WORKER-DESIGN.md | OVL-108, OVL-111, OVL-112, OVL-113, OVL-125, OVL-131, OVL-137, OVL-202 |
| `assets` | domains/assets/ASSETS-DESIGN.md | OVL-005, OVL-006, OVL-007, OVL-028, OVL-039, OVL-070, OVL-079, OVL-116, OVL-117, OVL-118, OVL-148, OVL-238, OVL-250, OVL-252, OVL-253, OVL-254, OVL-255 |
| `audit` | domains/audit/AUDIT-DESIGN.md | OVL-020, OVL-021, OVL-025, OVL-075, OVL-076, OVL-086, OVL-143, OVL-147, OVL-169, OVL-183, OVL-212, OVL-213, OVL-219, OVL-222, OVL-233, OVL-237, OVL-239, OVL-241, OVL-244, OVL-247, OVL-259, OVL-260, OVL-268, OVL-280, OVL-281, OVL-283, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-299, OVL-300 |
| `automation` | domains/automation/AUTOMATION-DESIGN.md | OVL-030, OVL-037, OVL-099, OVL-111, OVL-112, OVL-117, OVL-118, OVL-119, OVL-120, OVL-194, OVL-201, OVL-202, OVL-250, OVL-251, OVL-252, OVL-254 |
| `banking` | domains/banking/BANKING-DESIGN.md | OVL-012, OVL-200, OVL-235, OVL-245 |
| `budgeting` | domains/budgeting/BUDGETING-DESIGN.md | OVL-022, OVL-024, OVL-029, OVL-031, OVL-035, OVL-067, OVL-100 |
| `calculations/*` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-058, OVL-069, OVL-204, OVL-210 |
| `calculations/advisory` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-075 |
| `calculations/assurance` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-076 |
| `calculations/capital_valuation` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-048, OVL-049, OVL-116 |
| `calculations/cost_accounting` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-063, OVL-064 |
| `calculations/equity_payroll` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-018, OVL-060 |
| `calculations/group_accounting` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-018, OVL-059, OVL-060, OVL-065, OVL-148 |
| `calculations/ifrs` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-070, OVL-071, OVL-072, OVL-149, OVL-150, OVL-151, OVL-152, OVL-153 |
| `calculations/market_risk` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-050, OVL-051, OVL-077 |
| `calculations/performance_measures` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-066, OVL-079, OVL-080 |
| `calculations/ratios_statements` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-059, OVL-071, OVL-072, OVL-073, OVL-075 |
| `calculations/reporting` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-074 |
| `calculations/tax` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-061, OVL-062 |
| `calculations/tax_reporting` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-061, OVL-062, OVL-074, OVL-078, OVL-154 |
| `calculations/treasury_fx` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-050, OVL-065 |
| `calculations/variance` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-063 |
| `catalogue` | domains/catalogue/CATALOGUE-DESIGN.md | OVL-032, OVL-042, OVL-055 |
| `common` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-058, OVL-069, OVL-082, OVL-088, OVL-093, OVL-144, OVL-145, OVL-155, OVL-171, OVL-174, OVL-184, OVL-204, OVL-205, OVL-213, OVL-245, OVL-255, OVL-265 |
| `common/actuarial` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-018 |
| `common/calendar` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-053, OVL-057, OVL-068, OVL-107, OVL-112, OVL-120, OVL-228, OVL-234, OVL-243 |
| `common/classification` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-054, OVL-081, OVL-107, OVL-193, OVL-197 |
| `common/commodities` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-055, OVL-107 |
| `common/contracts` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-033 |
| `common/currency` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-052, OVL-057, OVL-066, OVL-107, OVL-122, OVL-129, OVL-200 |
| `common/economic_events` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-056 |
| `common/financial_math` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-048, OVL-049, OVL-068, OVL-070, OVL-116, OVL-150, OVL-151, OVL-187 |
| `common/internationalisation` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-057, OVL-107 |
| `common/jurisdiction` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-054, OVL-107, OVL-154 |
| `common/market_data` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-050, OVL-052, OVL-066, OVL-105, OVL-107, OVL-151, OVL-200 |
| `common/standards` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-054, OVL-074, OVL-107, OVL-149, OVL-154, OVL-187 |
| `common/statistics` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-029, OVL-038, OVL-050, OVL-051, OVL-062, OVL-067, OVL-068, OVL-077, OVL-150 |
| `common/units` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-055, OVL-079, OVL-107 |
| `common/valuation` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-048, OVL-050, OVL-051, OVL-080, OVL-116, OVL-148, OVL-151, OVL-187 |
| `compliance` | domains/compliance/COMPLIANCE-DESIGN.md | OVL-019, OVL-020, OVL-025 |
| `contracts` | domains/contracts/CONTRACTS-DESIGN.md | OVL-004, OVL-009, OVL-033, OVL-070, OVL-149, OVL-152, OVL-153 |
| `costing` | domains/costing/COSTING-DESIGN.md | OVL-006, OVL-007, OVL-032, OVL-034, OVL-035, OVL-055, OVL-063, OVL-064, OVL-072, OVL-079, OVL-080 |
| `data` | domains/data/DATA-DESIGN.md | OVL-036, OVL-037, OVL-044, OVL-104, OVL-126, OVL-127, OVL-183, OVL-199 |
| `departmental` | domains/departmental/DEPARTMENTAL-DESIGN.md | OVL-034, OVL-035, OVL-072 |
| `environmental` | domains/environmental/ENVIRONMENTAL-DESIGN.md | OVL-039 |
| `equity` | domains/equity/EQUITY-DESIGN.md | OVL-008, OVL-013, OVL-014 |
| `finance` | domains/finance/FINANCE-DESIGN.md | OVL-010, OVL-015, OVL-017, OVL-029, OVL-047, OVL-048, OVL-049, OVL-116 |
| `human_resources` | domains/human_resources/HUMAN-RESOURCES-DESIGN.md | OVL-002, OVL-027, OVL-063 |
| `identity` | domains/identity/DOMAINS-IDENTITY-DESIGN.md and domains/identity/IDENTITY-DESIGN.md | OVL-001, OVL-175, OVL-179 |
| `infrastructure` | Discovery required: confirm exact existing design filename(s) before rewrite. | OVL-036 |
| `infrastructure/compose` | infrastructure/compose/COMPOSE-DESIGN.md | OVL-131, OVL-133, OVL-134, OVL-136, OVL-138, OVL-139, OVL-198, OVL-206 |
| `infrastructure/docker` | infrastructure/docker/DOCKER-DESIGN.md | OVL-136, OVL-138 |
| `infrastructure/kubernetes` | infrastructure/kubernetes/KUBERNETES-DESIGN.md | OVL-131, OVL-132, OVL-133, OVL-136, OVL-137, OVL-138, OVL-139, OVL-198, OVL-206 |
| `infrastructure/monitoring` | infrastructure/monitoring/MONITORING-DESIGN.md | OVL-133, OVL-134, OVL-135, OVL-137, OVL-138 |
| `infrastructure/security` | infrastructure/security/INFRASTRUCTURE-SECURITY.md | OVL-132, OVL-136, OVL-139, OVL-145, OVL-146, OVL-199, OVL-286 |
| `insurance` | domains/insurance/INSURANCE-DESIGN.md | OVL-016, OVL-017 |
| `inventory` | domains/inventory/INVENTORY-DESIGN.md | OVL-004, OVL-006, OVL-007, OVL-043, OVL-055, OVL-079, OVL-080, OVL-092 |
| `investment` | domains/investment/INVESTMENT-DESIGN.md | OVL-010, OVL-149, OVL-151 |
| `invoicing` | domains/invoicing/INVOICING-DESIGN.md | OVL-032, OVL-042, OVL-153 |
| `kernel/ledger-core` | kernel/ledger-core/LEDGER-DESIGN.md | OVL-021, OVL-040, OVL-056, OVL-082, OVL-083, OVL-084, OVL-085, OVL-086, OVL-088, OVL-089, OVL-090, OVL-103, OVL-110, OVL-121, OVL-124, OVL-145, OVL-164, OVL-165, OVL-168, OVL-174, OVL-178, OVL-179, OVL-184, OVL-186, OVL-188, OVL-191, OVL-192, OVL-193, OVL-195, OVL-211, OVL-212, OVL-213, OVL-214, OVL-215, OVL-219, OVL-220, OVL-221, OVL-222, OVL-223, OVL-225, OVL-226, OVL-227, OVL-229, OVL-232, OVL-235, OVL-236, OVL-237, OVL-239, OVL-242, OVL-245, OVL-246, OVL-247, OVL-248, OVL-249, OVL-253, OVL-259, OVL-264, OVL-275, OVL-278, OVL-279, OVL-281 |
| `kernel/ledger-services` | kernel/ledger-services/LEDGER-SERVICES-DESIGN.md | OVL-014, OVL-081, OVL-083, OVL-084, OVL-086, OVL-087, OVL-089, OVL-091, OVL-092, OVL-093, OVL-109, OVL-110, OVL-121, OVL-124, OVL-130, OVL-164, OVL-169, OVL-174, OVL-178, OVL-179, OVL-186, OVL-188, OVL-192, OVL-195, OVL-196, OVL-197, OVL-235, OVL-275, OVL-277 |
| `liabilities` | domains/liabilities/LIABILITIES-DESIGN.md | OVL-011, OVL-013, OVL-022, OVL-039, OVL-070, OVL-116, OVL-152 |
| `logistics` | domains/logistics/LOGISTICS-DESIGN.md | OVL-004, OVL-005, OVL-046 |
| `maintenance` | domains/maintenance/MAINTENANCE-DESIGN.md | OVL-005 |
| `manufacturing` | domains/manufacturing/MANUFACTURING-DESIGN.md | OVL-063 |
| `multimodal` | domains/multimodal/MULTIMODAL-DESIGN.md | OVL-044, OVL-045, OVL-104 |
| `npo` | domains/npo/NPO-DESIGN.md | OVL-023, OVL-024, OVL-025, OVL-026, OVL-027, OVL-028, OVL-172 |
| `ownership` | domains/ownership/OWNERSHIP-DESIGN.md | OVL-008, OVL-009, OVL-059 |
| `partnerships` | domains/partnerships/PARTNERSHIPS-DESIGN.md | OVL-009, OVL-060 |
| `payables` | domains/payables/PAYABLES-DESIGN.md | OVL-004, OVL-084, OVL-085, OVL-092, OVL-093 |
| `payments` | domains/payments/PAYMENTS-DESIGN.md | OVL-043, OVL-208 |
| `payroll` | domains/payroll/PAYROLL-DESIGN.md | OVL-002, OVL-063, OVL-092 |
| `pensions` | domains/pensions/PENSIONS-DESIGN.md | OVL-016, OVL-018, OVL-129 |
| `platform/access-control` | platform/access-control/ACCESS-CONTROL-DESIGN.md | OVL-094, OVL-095, OVL-102, OVL-106, OVL-117, OVL-123, OVL-128, OVL-140, OVL-141, OVL-143, OVL-144, OVL-147, OVL-171, OVL-180, OVL-181, OVL-182, OVL-185, OVL-267 |
| `platform/admin` | platform/admin/ADMIN-DESIGN.md | OVL-106, OVL-114, OVL-133, OVL-206 |
| `platform/alerts` | platform/alerts/ALERTS-DESIGN.md | OVL-099, OVL-100, OVL-194 |
| `platform/books` | platform/books/BOOKS-DESIGN.md | OVL-095, OVL-102, OVL-106, OVL-114, OVL-119, OVL-120, OVL-123, OVL-126, OVL-127, OVL-172, OVL-182, OVL-183, OVL-185, OVL-189, OVL-193, OVL-194, OVL-196, OVL-202, OVL-203, OVL-259, OVL-266, OVL-272, OVL-288 |
| `platform/cache` | platform/cache/CACHE-DESIGN.md | OVL-101 |
| `platform/capabilities` | platform/capabilities/CAPABILITIES-DESIGN.md | OVL-106, OVL-114, OVL-141, OVL-185, OVL-206, OVL-209 |
| `platform/documents` | platform/documents/VIMBAI-DOCUMENTS-DESIGN.md | OVL-044, OVL-104 |
| `platform/events` | platform/events/PLATFORM-EVENTS-DESIGN.md | OVL-030, OVL-056, OVL-096, OVL-097, OVL-098, OVL-100, OVL-167, OVL-194 |
| `platform/identity` | platform/identity/PLATFORM-IDENTITY-DESIGN.md | OVL-001, OVL-087, OVL-088, OVL-094, OVL-102, OVL-113, OVL-128, OVL-139, OVL-140, OVL-141, OVL-142, OVL-143, OVL-145, OVL-146, OVL-147, OVL-175, OVL-176, OVL-177, OVL-179, OVL-180, OVL-183, OVL-209, OVL-258, OVL-288, OVL-290, OVL-291, OVL-294 |
| `platform/integrations` | platform/integrations/INTEGRATIONS-DESIGN.md | OVL-096, OVL-105, OVL-208, OVL-209 |
| `platform/intelligence` | platform/intelligence/INTELLIGENCE-DESIGN.md | OVL-045, OVL-194, OVL-203 |
| `platform/monetization` | platform/monetization/MONETIZATION-DESIGN.md | OVL-042, OVL-106, OVL-185, OVL-208 |
| `platform/notifications` | platform/notifications/NOTIFICATIONS-DESIGN.md | OVL-100, OVL-194 |
| `platform/offline-sync` | platform/offline-sync/OFFLINE-SYNC-DESIGN.md | OVL-095, OVL-102, OVL-103, OVL-172, OVL-182, OVL-183, OVL-189, OVL-249, OVL-256, OVL-257, OVL-258, OVL-259, OVL-260, OVL-261, OVL-262, OVL-263, OVL-264, OVL-265, OVL-266, OVL-267, OVL-269, OVL-274, OVL-276, OVL-285, OVL-287, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-293 |
| `platform/reference-data` | platform/reference-data/REFERENCE-DATA-DESIGN.md | OVL-107 |
| `platform/tenancy` | platform/tenancy/TENANCY-DESIGN.md | OVL-094, OVL-095, OVL-098, OVL-102, OVL-123, OVL-128, OVL-143, OVL-147, OVL-172, OVL-180, OVL-181, OVL-182, OVL-189, OVL-190, OVL-207, OVL-225, OVL-229, OVL-257, OVL-259, OVL-267, OVL-268, OVL-270, OVL-271, OVL-272, OVL-273, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-295 |
| `platform/webhooks` | platform/webhooks/WEBHOOKS-DESIGN.md | OVL-096 |
| `procurement` | domains/procurement/PROCUREMENT-DESIGN.md | OVL-004, OVL-046 |
| `projects` | domains/projects/PROJECTS-DESIGN.md | OVL-026, OVL-153 |
| `public_finance` | domains/public_finance/PUBLIC-FINANCE-DESIGN.md | OVL-022, OVL-023 |
| `purchases` | domains/purchases/PURCHASES-DESIGN.md | OVL-004, OVL-046 |
| `receivables` | domains/receivables/RECEIVABLES-DESIGN.md | OVL-040, OVL-041, OVL-042, OVL-043, OVL-077, OVL-084, OVL-085, OVL-092, OVL-093, OVL-150, OVL-153 |
| `reporting` | domains/reporting/REPORTING-DESIGN.md | OVL-028, OVL-059, OVL-061, OVL-062, OVL-071, OVL-072, OVL-073, OVL-074, OVL-078, OVL-084, OVL-154, OVL-191, OVL-194, OVL-200, OVL-201, OVL-203 |
| `risk` | domains/risk/RISK-DESIGN.md | OVL-019, OVL-029, OVL-041, OVL-047, OVL-050, OVL-052, OVL-062, OVL-077, OVL-100, OVL-129, OVL-150, OVL-152 |
| `runtime` | runtime/RUNTIME-DESIGN.md | OVL-030, OVL-036, OVL-037, OVL-045, OVL-053, OVL-097, OVL-098, OVL-099, OVL-101, OVL-108, OVL-109, OVL-110, OVL-111, OVL-112, OVL-113, OVL-114, OVL-115, OVL-117, OVL-118, OVL-120, OVL-125, OVL-133, OVL-134, OVL-135, OVL-137, OVL-142, OVL-146, OVL-155, OVL-161, OVL-165, OVL-167, OVL-169, OVL-170, OVL-198, OVL-201, OVL-202, OVL-205, OVL-206, OVL-221, OVL-231, OVL-246, OVL-251, OVL-261, OVL-271, OVL-283, OVL-284, OVL-285, OVL-287, OVL-293, OVL-297, OVL-298, OVL-299, OVL-300 |
| `sales` | domains/sales/SALES-DESIGN.md | OVL-032, OVL-043, OVL-046, OVL-153 |
| `security` | domains/security/SECURITY-DESIGN.md | OVL-021, OVL-087, OVL-088, OVL-089, OVL-094, OVL-101, OVL-103, OVL-104, OVL-117, OVL-123, OVL-128, OVL-132, OVL-140, OVL-141, OVL-142, OVL-143, OVL-144, OVL-145, OVL-146, OVL-147, OVL-166, OVL-177, OVL-179, OVL-180, OVL-181, OVL-183, OVL-185, OVL-190, OVL-233, OVL-256, OVL-257, OVL-258, OVL-264, OVL-266, OVL-267, OVL-268, OVL-269, OVL-270, OVL-271, OVL-272, OVL-282, OVL-286, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-294, OVL-295, OVL-296, OVL-297 |
| `taxation` | domains/taxation/TAXATION-DESIGN.md | OVL-003, OVL-031, OVL-043, OVL-046, OVL-061, OVL-062, OVL-074, OVL-075, OVL-078, OVL-092, OVL-129, OVL-152, OVL-154 |
| `trade` | domains/trade/TRADE-DESIGN.md | OVL-046, OVL-047 |
| `transport` | domains/transport/TRANSPORT-DESIGN.md | OVL-005 |
| `treasury` | domains/treasury/TREASURY-DESIGN.md | OVL-011, OVL-013, OVL-015, OVL-022, OVL-029, OVL-050, OVL-052, OVL-065, OVL-068, OVL-116, OVL-200 |
| `workflow` | domains/workflow/WORKFLOW-DESIGN.md | OVL-030, OVL-037, OVL-087, OVL-099, OVL-100, OVL-111, OVL-118, OVL-178 |
| `workflows` | .github/workflows/WORKFLOWS-DESIGN.md | OVL-162, OVL-168, OVL-204 |
| `xtask` | rust/xtask/XTASK-DESIGN.md | OVL-155, OVL-156, OVL-157, OVL-158, OVL-159, OVL-160, OVL-161, OVL-162, OVL-164, OVL-168, OVL-170, OVL-171, OVL-173, OVL-174, OVL-175, OVL-176, OVL-179, OVL-192, OVL-193, OVL-197, OVL-204, OVL-205, OVL-206, OVL-207, OVL-210 |

## 5. Cross-cutting acceptance gates

1. Every capability and authoritative record has one explicit owner and mutation contract; legitimate independent assurance and distinct calculations are retained.
2. Every financial writer uses exact Money and Ledger Core invariants; database execution proves atomicity, consistency, isolation, durability, immutability enforcement, determinism, idempotency, traceability and recoverability.
3. Accounting supports statements at any valid instant or period without requiring period closure. Reporting consumes authoritative financial facts.
4. Identity, tenancy, RBAC, ABAC and Zero Trust supply authoritative evidence; mandatory obligations cannot be bypassed by a permissive component.
5. Offline replication acceptance, event delivery, workflow state and financial commitment are distinct outcomes. No false success or fabricated financial data.
6. Migration preserves identifiers, historical records, audit evidence, encrypted data and valid compatibility contracts. Correct defects explicitly; do not silently rewrite history.
7. Design revisions specify nested structure, contracts, invariants, failure modes, resource budgets, migration, tests and acceptance evidence. No arbitrary hardcoded business limits.
8. Verify all cross-document references and dependency directions before approving D4 design readiness. Implementation readiness requires later executable evidence.

## 6. Outstanding discovery and decisions

Continue numbering at OVL-301. API scope constructors and device-store migration inspected; next router composition, ingress authentication, pagination middleware and generic mutation reachability. Sequence helper, Book bootstrap, membership update/accept/leave, device registration and pagination helper inspected; next API router/scope, invitation tail and migration concurrency.  Both four-step schema arrays, SQLite rollback and PostgreSQL connection/ordering helpers inspected; next verify sync sequence helper, API router/scope and migration concurrency.  Native shared backend CRUD, query and edge helpers inspected; next inspect schema constraints, sequence helper and API router enforcement.  SharedRecords and tenancy_gate complete files inspected; next inspect sequence helper, backend shared constraints, conflict tests, API router and scope_of enforcement. Offline push body and conflict planner inspected; next inspect sequence helper, SharedRecords and API middleware, conflict tests and native workspace. Assets depreciation and selected sync functions inspected; remaining push transaction tail, conflict planner and API middleware pending. Inspect actual sync push, Assets depreciation downstream and API middleware; targeted caller inspection recorded in section 30. Shared receipt validation and complete PostgreSQL restoration inspected as recorded in section 29; remaining schedule verifier body, production caller reachability, offline and automation commitment pending. Both create_family bodies and receipt commit tails, commit_payment bodies, close coordination, Records wrapper sanitisation and Accounting period functions inspected. Next inspect remaining receipt helper bodies, restoration, direct mutation reachability and offline/automation writers. Earlier pending statements about these inspected sections are superseded by section 27. Shared reversal helper, optional guard selectors, generic update/delete excerpts and partial receipt matches inspected; inspect complete receipt tails, commit_journal and wrapper sanitisation, period mutation coordination and production reachability. SQLite and PostgreSQL semantic journal transaction excerpts inspected; inspect shared helpers, full receipt application and commit tails, period mutation coordination and generic mutation guards. Draft and reversal orchestration and seven receipt dispatch branches inspected; backend guarantees pending. Inspect receipt persistence, reversal and draft promotion bodies, backend atomic preconditions and all production callers. ADR-002, ADR-007, ADR-009, ADR-010, ADR-011, ADR-012, ADR-013, ADR-014, ADR-015, ADR-016, ADR-017 and ADR-018 retrieved completely (latest six reviewed via extracted decision clauses); all 18 ADRs retrieved; six previously extracted ADRs still require full paragraph/amendment review; full design bodies pending. Eleven design introductions and complete MONEY.md compared; complete design bodies and remaining cross-document authority checks pending. Main workspace listed manifests retrieved; resolved graph, native workspace and unlisted package discovery remain pending. Complete remaining Runtime verification; complete Application verification; complete remaining Adapter verification; complete remaining Infrastructure verification, complete Platform security internals, remaining calculation families, workspace manifests and dependency graph, actual financial writer paths and backend conformance. Recheck exact source filenames where the preceding audit recorded only a module name. Reconcile applicable AGENTS.md, ADRs, roadmap, active work and current repository head before rewriting designs. Verify calculation and Common design filenames, and resolve whether duplicate Identity documents should be merged or retained as explicitly distinct historical documents. Verify production reachability and priority of all defects. No claim of exhaustive inspection or production readiness is made.

## 7. Execution order

Complete audit → extend this single register → resolve ownership and approve master → rewrite only indexed, verified design documents → cross-document verification → separate implementation authorisation → code migration and executable verification. Maintain independent design and implementation statuses for each OVL identifier. No source changes are authorised by this working draft.

## 8. Runtime audit evidence update

Pinned commit unchanged. Runtime inventory complete (one design file); workspace manifest read in full. Local-runtime, worker and sync-server inventories complete; API-server inventory first page only (145 total reported). Inspected runtime design opening and seven distinct Rust source files, with idempotency continuation; worker claim body, API router layering, tests and complete design bodies remain unverified. A larger batch exceeded connector output budget and was retried successfully with smaller reads. No repository edits or tests.

## 9. Application audit evidence update

Pinned commit unchanged. Complete recursive inventory (11 entries), both manifests and both top-level Rust source files read in full; first 4,000 characters of each Automation Hands source and both design documents inspected. Larger batch exceeded connector output budget and was retried. Remaining action bodies, scheduler ordering, authorisation and transaction boundaries, complete designs and tests remain unverified. No repository edits or tests.

## 10. Adapters audit evidence update

Pinned commit unchanged. Complete recursive Adapter inventory (43 entries). Inspected opening 2,600 characters of twelve source files (shorter files complete), plus opening 2,200 characters of migrations.rs, dump.rs, journal_append.rs and all three Adapter design documents. Full transaction implementations, Graph mutation reachability, Go gateway, backend selection in API records, conformance suite and actual tests remain unverified. No repository edits or tests.

## 11. Infrastructure audit evidence update

Pinned commit unchanged. Complete infrastructure inventory (51 entries); inspected 12 configuration or README files, ten in full and two partially (alert rules and larger dashboard). Five design filenames verified by inventory; design bodies, rendered overlays, CNI, live metrics, image builds and deployment tests not inspected or executed. Network impact is conditional on effective policies and external configuration. No repository edits or tests.

## 12. Detailed security audit evidence update

Pinned commit unchanged. Ten selected Rust files inspected: session, crypto, MFA, TOTP, password, accounts, RBAC assignment, ABAC rule and operator, and Zero Trust. Crypto read completely; remaining files inspected in opening sections only. Full session validation, persistent assignment store, policy decision composition, token verification, endpoint reachability and tests remain outstanding. OVL-140–147 are proposed design corrections; no source or existing design edits and no tests.

## 13. Additional calculation audit evidence update

Pinned commit unchanged. Five selected calculation files inspected: group_accounting impairment in full; IFRS instruments, provisions, revenue and tax_reporting provision opening 4,000 characters each. Larger request exceeded output budget and was retried. Documented legacy behaviour is distinguished from fully inspected execution bodies. Remaining calculations, production reachability, dependency graph, writer paths and tests remain outstanding. No repository edits or tests.

## 14. Dependency audit evidence update

Pinned commit unchanged. Complete xtask inventory (58 entries), workflow filenames, workspace manifest, workspace checker and library CI read; selected openings of boundaries, owners, reachability and dependency tests, plus R1–R9 and ADR-009 exception inspected. No resolved dependency graph or cycle scan executed; complete parser, store purity rule, feature configurations and CI results remain unverified. Proposed rules require approval. No repository edits or tests.

## 15. Financial commitment audit evidence update

Pinned commit `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Retrieved Database, Accounting and financial-integrity inventories. Read database/src/write.rs completely and first 6,000 characters each of database/tests/journal_append.rs, accounting/src/ledger_book.rs and financial-integrity/tests/invariants.rs. Corrected reference uniqueness count to 19 (stale introductory comment says six). Existing tests are evidence of intended guarantees, not executed results. Backend transaction bodies, production call graph, crash durability, security enforcement and full business operation atomicity remain unverified. Next: resolved dependency graph and cross-document consistency, then outstanding verification and master finalisation. No repository changes or tests executed.

## 16. Main workspace manifest evidence update

Pinned baseline unchanged. Retrieved rust/Cargo.toml and all 72 explicitly listed package manifests, with the API-server manifest completed in a second request. This is a direct manifest review, not a Cargo metadata execution or a full filesystem inventory. The existing ledger-core store-free direction and ADR-009 ledger-services exception remain intact. No direct domain-to-domain dependency was observed in the listed domain manifests. Local and sync app package coupling, NPO/Tenancy sync coupling, Wire dispatch and access-control typed values are refinements of existing findings, not independent proof of runtime defects. No tests or repository modifications performed. Next: cross-document consistency, complete resolved dependency verification and production writer reachability.

## 17. Cross-document consistency evidence update

Pinned commit `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Retrieved first 4,500 characters each of domains/identity/{IDENTITY-DESIGN.md,DOMAINS-IDENTITY-DESIGN.md}, platform/identity/PLATFORM-IDENTITY-DESIGN.md, domains/accounting/ACCOUNTING-DESIGN.md, kernel/ledger-core/LEDGER-DESIGN.md and kernel/ledger-services/LEDGER-SERVICES-DESIGN.md. All six reads partial. Findings distinguish confirmed document inconsistencies from proposed ownership clarifications; no full-document comparison, local contract inspection, test execution or repository modification. Continue with security/access-control/tenancy/Books and monetary policy cross-document comparison.

## 18. Security, Books and monetary cross-document evidence update

Pinned baseline unchanged. First 5,500 characters each of Security, Access Control, Tenancy, Books and Offline Sync designs retrieved; rust/MONEY.md retrieved completely. Historical ADR references are document evidence, not newly verified ADR bodies. Local security contract remains unavailable for inspection. Proposed boundaries refine earlier findings; full design bodies, Database design comparison, production enforcement and resolved graph remain outstanding. No repository edits or tests. Next: verify Database and Accounting commitment contracts and ADRs, then remaining design comparisons.

## 19. Accounting, Database and accepted ADR evidence update

Pinned baseline unchanged. ADR-002 and ADR-010 retrieved completely; Database design characters 1–6500, Accounting and Ledger Core designs characters 4501–11000 inspected. Accepted decisions distinguished from proposed refinements; no production reachability, backend transaction tests or full design comparison performed. Next: remaining ADRs and design authority comparisons. No repository changes or executable tests.

## 20. Accepted ADR evidence update

Complete directory inventory: 18 ADRs. ADR-009, ADR-014, ADR-015 and ADR-018 retrieved in full at pinned baseline. Together with ADR-002 and ADR-010, six ADR bodies directly verified. Historical implementation and test claims in ADRs are not fresh execution evidence. Remaining 12 ADRs, complete design bodies and current production posting reachability require verification. No repository files changed or tests executed.

## 21. Storage, currency, autonomy and measure ADR evidence update

Pinned commit `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Retrieved complete ADR-007, ADR-011, ADR-012, ADR-013, ADR-016 and ADR-017; reviewed extracted headings and numbered decision clauses, not every paragraph. Historical implementation statements are not current test evidence. Remaining six ADRs, full amendment details and implementation reachability require verification. No repository edits or executable tests.

## 22. Final ADR retrieval and index normalisation

Pinned commit unchanged. Complete ADR-001, ADR-003, ADR-004, ADR-005, ADR-006 and ADR-008 read. All 18 ADRs now retrieved; six from section 21 were reviewed through extracted clauses only. Historical claims are not current execution evidence. Normalised calc/ aliases to calculations/ and merged duplicate index rows, preserving references. Exact design filenames remain discovery gates. No repository edits or tests. Next: production writer reachability, resolved dependency graph and native workspace; continue cross-document checks.

## 23. Production posting evidence update

Pinned baseline unchanged. Retrieved ledger_book.rs in successive chunks and extracted matching writer references; separately inspected characters 19001–31500. Scanned database/src/write.rs and equity/src/lib.rs for selected writer identifiers; no matches is not proof of no writer. No executable tests or complete call graph. OVL-211–215 refine earlier findings, not five independently proven production defects.

## 24. Draft, reversal and receipt dispatch evidence update

Pinned commit `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Read ledger_book.rs offsets 35001 (11000 characters), 46001 and 29501 (6500 each). OVL-216–220 refine earlier posting findings; no backend transaction bodies or tests executed. Seven receipt variants: Expense, Prepayment, OpeningBalance, Depreciation, Accrual, PrepaymentRelease, AccrualReversal. Next inspect SQLite and PostgreSQL transaction implementations and generic mutation guards.

## 25. Backend transaction evidence update

Pinned baseline unchanged. Both backend files retrieved in chunks and searched for journal, period, draft and locking functions; targeted excerpts of check_journal_identity, create_family, store_append_journal and PostgreSQL consume_draft inspected. SQLite generic update excerpt inspected. Existing transactional period and reversal checks narrow earlier uncertainties; no claim of absent enforcement. Full bodies, shared helper delegation, caller reachability, receipt commit tails and executable concurrency/durability tests remain pending. No repository edits or tests executed.

## 26. Shared database validation evidence update

Pinned commit ed207525a2c1f32eebb9f021ac54d264f00c1562. Targeted extraction from database src/lib.rs, shared.rs, write.rs, sqlite.rs and postgres.rs. Exact reversal delegation confirmed; optional predecessor/date guards, generic mutation scope and string-based retry classification recorded. Receipt match excerpts confirm transaction reuse, not complete branch or crash guarantees. No executable tests or repository changes. OVL-226–231 refine earlier findings.

## 27. Receipt commitment and period evidence update

Pinned commit ed207525a2c1f32eebb9f021ac54d264f00c1562. Retrieved database sqlite.rs, postgres.rs, lib.rs and accounting periods.rs in chunks and examined targeted functions. Both create_family bodies commit all seven receipt variants atomically with journal and lines; both close paths coordinate with append. Records wrapper rejects scope fields and missing journal stamps. These refine earlier uncertainties, not proof of all production paths. Remaining receipt helpers, restore, direct Graph reachability, concurrent reopen, crash durability and executable conformance remain unverified. No repository edits or tests.

## 28. Specialised receipt and restoration evidence update

Pinned SQLite and PostgreSQL source retrieved; targeted excerpts of five helpers per backend inspected. Existing transactional guards preserved. PostgreSQL restoration tail and shared apply_prepayment_release and verify_prepayment_restore bodies remain pending, as do caller reachability and executable conformance. No tests or repository modifications. Next: OVL-242, shared receipt policy and restoration verification, then offline and automation writers.

## 29. Shared receipt validation and compatibility evidence update

Pinned baseline: Database lib.rs and postgres.rs retrieved in chunks; targeted excerpts of apply_prepayment_release, verify_prepayment_creation, verify_prepayment_restore, verify_accrual_journal, prepayment_release_receipt, prepayment_cash_amount, expense_cash_balance, journal_tip_from_candidates, default Graph::store_append_journal and complete PostgreSQL restoration inspected. Schedule verifier excerpt incomplete. OVL-242–247 refine earlier findings; section 28 PostgreSQL restoration limitation superseded. No tests executed, no repository files edited. Next inspect production callers and offline/automation financial commitment.

## 30. Production caller evidence update

Pinned commit ed207525a2c1f32eebb9f021ac54d264f00c1562. Inventoried API src (13 files), offline-sync src (3), automation-hands src (2). Retrieved Accounting HTTP source and inspected opening 6500 characters of it, sync.rs and automation-hands lib.rs. A wider extraction stopped at tool-call limit; records.rs, actual sync push and downstream Assets implementation remain pending. OVL-248–252 are proposed reconciliations, not proven bypasses. No tests or repository changes.

## 31. Assets and offline sync evidence update

Pinned baseline unchanged. Retrieved fixed_assets_register.rs and sync.rs in chunks; inspected targeted excerpts of list_assets, annual_percent, depreciate, Book deletion, push_entries, pull_entries, metadata functions and metadata test. Depreciate excerpt ends during receipt construction; no journal call visible in inspected path. Full push tail and conflict planner pending. OVL-253–259 refine earlier findings. No executable tests or repository edits.

## 32. Offline batch and conflict evidence update

Pinned baseline unchanged. Retrieved sync.rs and conflict.rs completely; inspected push_entries and conflict implementation before tests. OVL-260–266 record source-derived findings, not executed concurrency tests. Database constraints, caller reachability, sequence helper and conflict tests remain unverified. Preserve encrypted replication and distinguish it from authoritative financial execution.

## 33. Shared persistence and tenancy gate evidence update

At the pinned commit, complete adapters/database/src/shared.rs and rust/apps/api-server/src/tenancy_gate.rs were retrieved and inspected, including SharedRecords unit test source. Existing Book scope sanitisation and canonical tenancy delegation are preserved. OVL-267–272 refine earlier scope and gateway findings; backend shared constraints, sequence helper, route inventory, trusted ingress and downstream enforcement remain outstanding. No tests executed; no repository changes.

## 34. Native shared backend evidence update

Pinned commit `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Both database backend files retrieved; targeted shared CRUD and adjacent helper excerpts reviewed. OVL-273–278 distinguish observed implementation from conditional risks requiring schema and caller verification. No executable tests or repository changes.


## 35. Schema and connection evidence update

Pinned commit `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Retrieved first 14,000 characters of each backend file separately after combined request exceeded connector output budget. Both complete four-step SCHEMA arrays reviewed; SQLite open/apply/rollback and PostgreSQL connection, pool, insert and version helpers reviewed. No live schema introspection, external migration inventory, deployment transport verification or executable tests. OVL-279–286 are proposed reconciliations, not approved changes. Existing transactional journal checks remain necessary. No repository or design rewrite performed.

## 37. Offline sequence and membership evidence update

Pinned commit `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Read sync.rs characters 1–16000 and 17001–29000, targeted excerpts. OVL-287–293 extend prior sync findings; no executed tests or proof of upstream bypass. Invitation issuance tail, device authentication and router enforcement remain pending. No repository changes.

## 38. API scope and migration evidence update

Pinned commit `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Retrieved first 14,000 characters of `rust/apps/api-server/src/records.rs`; inspected scope constructors, fail, from_env and open_device_store. OVL-294–300 refine prior findings. Router coverage, trusted ingress, dump completeness and migration recovery execution remain unverified. No executable tests, repository changes or design rewrites.


## Cumulative design reconciliation update — Common batch 11

Original 300 findings retained unchanged above. Common: 60 direct findings screened, 200 indirect findings individually assessed, 40 indirect pending. Batch 11 covers OVL-215 through OVL-259 excluding direct Common findings; see Common root design for individual obligations and original acceptance. Ledger replacement candidate retained unchanged. All 16 original specialist designs remain unavailable; replacement approval and executable qualification blocked. This archive consolidates available designs only, not the full repository design corpus. No repository rescan or mutation.


## Common reconciliation status — Batch 12

All 300 findings have been screened: 60 direct rewrite destinations and 240 individually assessed indirect findings. The Common root working design contains the finding-specific dispositions; specialist working supplements contain applicable subsets. This is design-level coverage, not closure of implementation findings. Original specialist designs remain missing; replacement approval, physical inventory, duplication review, dependency qualification and executable conformance remain pending. Ledger-core candidate documents remain unchanged. No repository rescan or modification.


## Batch 13 — Collective ownership and duplication elimination

20 proposed ownership contracts (CO-01–CO-20) added to Common root and relevant specialist working documents. All 17 Common documents updated; all 17 ledger documents preserved. The 300 findings and prior dispositions remain intact. This is semantic allocation, not proof of physical deduplication. Original specialist designs, source verification and package approval remain outstanding.


## Batch 14 — Semantic duplication and alias disposition register

36 proposed semantic dispositions DA-01–DA-36 refine CO-01–CO-20. All Common working documents updated with applicable rows; ledger documents unchanged. No actual file aliases or deletions approved. Original specialist designs and source verification remain blockers. Next: canonical candidate inventory with traceability to these dispositions.


## Batch 15 — Common physical inventory tranche 1

Candidate paths are derived from the retained root tree and specialist semantic contracts. Root-internal placement is provisional; no repository rescan, source creation, Cargo change or physical deletion. Original specialist recovery remains blocked.

| Component | Candidate paths |
|---|---:|
| actuarial | 19 |
| calendar | 16 |
| classification | 17 |
| commodities | 17 |
| contracts | 14 |
| currency | 13 |
| economic_events | 17 |
| financial_instruments | 16 |
| financial_math | 21 |
| internationalisation | 17 |
| jurisdiction | 17 |
| market_data | 20 |
| root | 186 |
| standards | 17 |
| statistics | 22 |
| units | 13 |
| valuation | 22 |
| Total | 464 |

Next: reconcile physical aliases, expand missing DA module families, qualify supporting specifications, test harnesses, per-file responsibilities and dependency graph.


## Batch 16 — Common physical inventory correction

464 prior candidates; 20 path dispositions (including one semantic alias into an existing candidate), one empty module candidate retired, 25 new supporting candidates. Current unique candidate count: 487. No source-level deletion or implementation approval.

| Component | Candidates |
|---|---:|
| root | 195 |
| currency | 14 |
| financial_instruments | 17 |
| units | 14 |
| commodities | 18 |
| jurisdiction | 18 |
| calendar | 17 |
| classification | 18 |
| standards | 18 |
| market_data | 21 |
| valuation | 23 |
| financial_math | 20 |
| actuarial | 20 |
| economic_events | 18 |
| contracts | 15 |
| statistics | 23 |
| internationalisation | 18 |

Original specialist designs remain unavailable. Next: individual file contracts and semantic prerequisite qualification.


## Batch 17 — Common file contracts

41 numerical and monetary source candidates individually contracted in COMMON-DESIGN.md (FC-001–FC-041). Remaining 446 of 487. All 300 findings and earlier ownership decisions preserved. Original specialist design recovery and source qualification remain blocked; no repository rescan.


## Common reconciliation batch 18

Added 42 individual foundational file contracts FC-042–FC-083; cumulative 83/487. All prior findings retained. No source or ledger changes. Original specialist baselines remain unavailable.


## Common reconciliation batch 19

Added 27 file contracts FC-084–FC-110; cumulative 110/487. Wrote standalone `specifications/CANONICAL-ENCODING.md` into the master ZIP, fulfilling one existing planned specification candidate without increasing inventory. Prior content preserved; no repository rescan or source changes. Original specialist baselines unavailable.


## Common reconciliation batch 20

Added 46 module/facade contracts FC-111–FC-156; cumulative 156/487. Added two standalone numerical and monetary specifications; 3/21 written. No inventory expansion, source change or repository rescan. Original specialist designs and actual public symbol qualification remain outstanding.


## Common reconciliation — batch 21

Batch 21: FC-157–FC-192; 192/487 individually contracted; 295 pending. Three standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Common reconciliation — batch 22

Batch 22: FC-193–FC-252; 252/487 individually contracted; 235 pending. Four standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Common reconciliation — batch 23

Batch 23: FC-253–FC-308; 308/487 individually contracted; 179 pending. Four standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Common reconciliation — batch 24

Batch 24: FC-309–FC-362; 362/487 individually contracted; 125 pending. Three standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Common reconciliation — batch 25

Batch 25: FC-363–FC-400; 400/487 individually contracted; 87 pending. Two standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Batch 26 — Supporting file qualification

FC-401–FC-487 complete the initial 487-path responsibility register. All 21 planned standalone Common specifications are now present. PORTABLE-CONFORMANCE.md follows the canonical inventory under conformance/, not specifications/. Supporting test, vector, benchmark and package contracts are design-only; no executable artifacts or tests created. Original specialist designs remain unavailable; final replacement blocked. Next: requirement traceability and dependency qualification.


## Batch 27 — Common requirement traceability

Added `common/rust/crates/common/assurance/REQUIREMENT-TRACEABILITY.md`: 300 finding scopes, 487 reverse file entries, 85 extracted component contracts (83 literal family matches), ownership and duplication scope index, and 21 specification links. Exact semantic mapping remains pending; no source scan or implementation. All prior documents preserved.


## Batch 28 — Common semantic traceability

Added 50 component-qualified contract rows, two previously unmatched family dispositions and 40 collective control review anchors to Common requirement traceability. Exact semantic verification and independent executable oracles remain pending. No repository rescan or source modification.


## Batch 29 — Public interface qualification

FC-001–041 have individual proposed visibility and construction/operation boundaries in `assurance/PUBLIC-INTERFACE-CONTRACT.md`. 446 candidates remain. PI-01–08 control exports, validation, exactness, failures, ownership, historical compatibility and release evidence. This is an additional assurance document, not a change to the 487 implementation candidate inventory. Actual symbols and consumers remain unverified.


## Batch 30 — Foundational interface qualification

FC-042–110 receive individual exposure and semantic interface boundaries in `assurance/PUBLIC-INTERFACE-CONTRACT.md`. Cumulative 110/487; 377 pending. No inventory change or new standalone document. Existing source signatures and original specialist designs remain unverified.


## Batch 31 — Module hierarchy interface qualification

FC-111 through FC-156 receive individual exposure, boundary, input, output, failure and acceptance dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 33 internal namespace candidates, 12 compatibility facades and one reviewed root facade. Cumulative interface coverage 156/487; 331 remain. The 487 candidate inventory is unchanged. Source signatures and actual exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 32 — Universal monetary and temporal interface qualification

FC-157 through FC-192 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 11 Currency, 11 Units and 14 Calendar candidates. Cumulative coverage 192/487; 295 remain. 2 compatibility-only facade, 17 internal namespace, 17 reviewed public facade candidate. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 33 — Universal reference interface qualification

FC-193 through FC-252 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 15 each for Jurisdiction, Classification, Standards and Internationalisation candidates. Cumulative coverage 252/487; 235 remain. 27 reviewed public facade candidate, 31 internal namespace, 2 compatibility-only facade. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 34 — Economic and financial interface qualification

FC-253 through FC-308 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 15 Commodities, 12 Contracts, 14 Financial Instruments and 15 Economic Events candidates. Cumulative coverage 308/487; 179 remain. 26 internal namespace, 29 reviewed public facade candidate, 1 compatibility-only facade. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 35 — Mathematical and actuarial interface qualification

FC-309 through FC-362 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 17 Financial Mathematics, 20 Statistics and 17 Actuarial candidates. Cumulative coverage 362/487; 125 remain. 28 internal namespace, 26 reviewed public facade candidate. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 36 — Market Data and Valuation interface qualification

FC-363 through FC-400 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 18 Market Data and 20 Valuation candidates. Cumulative coverage 400/487; 87 remain. 18 internal namespace, 20 reviewed public facade candidate. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 37 — Supporting artifact interface qualification

FC-401–487 individually assigned proposed non-production exposure and validation boundaries; cumulative 487/487 design interface candidates. Fresh main-branch reads of workspace manifest, Common manifest and Common lib.rs recorded in public interface contract. No pinned snapshot, full source inventory, consumer verification or executable tests. Original specialist baselines remain unavailable. Next: actual symbol and dependency reconciliation; no D4 certification.


## Batch 38 — Source reconciliation

Batch 38: static review of money.rs, fx.rs and numbers.rs produced SRC-001–010; see Common assurance/SOURCE-RECONCILIATION.md. No source changes or tests. 487 proposed candidates unchanged; original specialist baselines still outstanding.

## Batch 39 — source ownership and migration

Nine additional module observations SRC-011–019 recorded in Common assurance/SOURCE-RECONCILIATION.md. Preserve legacy APIs until consumer inventory and replacement tests are complete. No authoritative replay, document transport parsing, clock acquisition or identifier minting in pure Common target. Proposed interface coverage unchanged; no D4 promotion.


## Batch 40 — consumer migration

See `common/rust/crates/common/assurance/CONSUMER-MIGRATION.md` for 14 observed consumer paths, migration gates and ADR-012 reconciliation. Source search snapshot a8b5ac33941a5a008718c45c6771f0d78de503d3; full graph and tests pending.


## Batch 41 - ADR reconciliation

See assurance/ADR-RECONCILIATION.md under Common for proposed successor policy boundaries and acceptance gates. ADR-012 remains accepted and unchanged; preserve legacy behavior until formal approval. ADR-013 and MONEY.md constraints remain mandatory. No D4 promotion.


## Batch 42 — boundary reconciliation
See `common/rust/crates/common/assurance/LEDGER-BOUNDARY-RECONCILIATION.md` for pinned source evidence, exact monetary ingress, scale enforcement, commitment ownership and qualification gates. Proposed only; no implementation certification.


## Batch 43 - Common-only specialist reconciliation

Currency, Units and Calendar original designs located at pinned baseline; opening sections reconciled in `assurance/SPECIALIST-ORIGINAL-RECONCILIATION.md` under Common. Original full requirement recovery pending. Ledger documents unchanged. No D4 promotion.


## Batch 44
Common-only baseline continuity verified; see Common assurance/BASELINE-CONTINUITY.md. No ledger document changes.


## Batch 45 - Collective reference and market infrastructure
Three standalone Common specifications added for classification crosswalks, standards adoption and market observation selection. Existing OVL/CO/DA/FC identifiers unchanged. Original specialist opening sections inspected at a8b5ac33941a5a008718c45c6771f0d78de503d3. No source changes, executable verification or D4 promotion.

## Batch 46 — collective mathematical interfaces

Four supplemental contracts cover valuation reproducibility, financial solvers and curves, statistical estimation and replay, and actuarial contingent projections. Original specialist design openings inspected at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Existing OVL/CO/DA/FC registers preserved without renumbering. Full specialist comparison and executable qualification remain pending.

## Batch 47 — contractual and economic foundations
Three supplemental contracts cover obligation lifecycle, occurrence evidence and instrument terms/settlement. Pinned original design openings inspected; full comparison pending. Existing registers unchanged. No source modification or D4 promotion.


## Batch 48 — international interoperability
Five supplemental specifications cover denomination history, authority claims, temporal replay, conversion evidence and presentation isolation. Pinned specialist opening sections inspected; full comparison and exact finding mapping pending. No source changes or D4 promotion.


## Batch 49 — interface register continuity correction
All 487 unique FC headings and paths match between COMMON-DESIGN.md and assurance/PUBLIC-INTERFACE-CONTRACT.md. The historical 400/487 figure is superseded as a coverage metric; this is structural design coverage, not executable qualification. See assurance/SUPPORTING-INTERFACE-QUALIFICATION.md. No source changes or D4 promotion.


## Batch 50 - workspace dependency qualification
See Common assurance/WORKSPACE-DEPENDENCY-QUALIFICATION.md for WD-01 through WD-06, pinned manifest and public interface evidence, migration sequence and acceptance gates. Resolved Cargo graph and consumer qualification remain pending. Original registers unchanged; no source changes or D4 promotion.


## Batch 51 — Consumer dependency evidence

Five direct Common consumer manifests verified at pinned commit. See `assurance/CONSUMER-DEPENDENCY-EVIDENCE.md` for CE-01–CE-05 and migration gates. Symbol inventory, resolved graph, executable qualification and exact finding links remain open. Original registers unchanged.


## Batch 52 — Monetary consumer qualification

See `common/rust/crates/common/assurance/MONETARY-CONSUMER-QUALIFICATION.md` for MC-01–MC-06, pinned source evidence, proposed OVL anchors and release gates. Existing registers retained; call-site inventory and executable qualification pending.


## Batch 53 — Foundational integrity

Batch 53 adds one Common assurance specification, FI-01–FI-08, and updates five Common documents plus this master. Ledger Core unchanged. Pinned evidence from preceding turn; no executable tests or D4 promotion.


## Batch 54 — Financial semantics reconciliation

See `common/rust/crates/common/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md` for pinned source evidence and FS-01–10. Strict monetary and party validation, deterministic indexed aggregation and explicit movement policy are required; preserve Ledger Core ownership. Existing registers remain unchanged; exact mappings and executable qualification pending.


## Batch 55 - Failure and resilience qualification

FR-01 through FR-10 define typed failures, checked arithmetic, numerical qualification, resource budgets, concurrency, cancellation, offline reference integrity, failure propagation, recovery isolation and scalability evidence. See `common/rust/crates/common/assurance/FAILURE-RESILIENCE-QUALIFICATION.md` (archive-relative). These are proposed supplementary contracts; original register IDs and dispositions remain unchanged. Exact OVL mappings and executable evidence remain pending. No fresh source retrieval or readiness promotion in this batch.


## Batch 56 — Security and trust qualification

ST-01–ST-10 are specified in `assurance/SECURITY-TRUST-QUALIFICATION.md` under Common. They supplement existing contracts without renumbering. Common validates values and consumes verified evidence; platform security owns trust roots and secrets, Runtime owns admission, Ledger Core owns authoritative replay. Consumer migration requires negative tests, historical parity and independent verification. Exact OVL mapping and executable evidence remain pending; no D4 promotion.


## Batch 57 — Testing and verification

TV-01–TV-12 in `common/rust/crates/common/assurance/TESTING-VERIFICATION-QUALIFICATION.md` extend PC-01–09 with concrete source-linked acceptance cases, evidence and ownership. Existing registers and historical fixtures remain controlling. No executable results or exact OVL/FC mapping are asserted.


## Batch 58: Implementation sequencing

See Common assurance/IMPLEMENTATION-SEQUENCING-QUALIFICATION.md for W00-W10, prerequisite gates, consumer compatibility and rollback. Commodities is included in W04. Wave ordering is proposed; resolved dependency graph, exact FC/OVL wave mapping and executable qualification remain pending. No source or Ledger Core design changes.


## Batch 59 - provisional file-wave index

See `assurance/FILE-WAVE-TRACEABILITY.md` under Common for all 487 candidate paths and 300 original findings. Path-family scheduling is provisional; exact OVL-to-FC links and resolved symbol dependencies remain open. No readiness promotion.


## Batch 60 — Explicit dependency reconciliation

195 unique path matches; 9 declared roots; 283 unresolved anchors; 0 cycles in matched subgraph; 93 candidates reachable from declared roots. See assurance/FILE-DEPENDENCY-RECONCILIATION.md for all 487 candidate rows, provisional planning layers and unresolved gates. No source or Cargo graph qualification performed.


## Batch 61 — Composite prerequisite reconciliation
See `COMPOSITE-PREREQUISITE-RECONCILIATION.md` under Common assurance. Of 283 unresolved anchors, 96 fully matched, 52 partially matched, 135 open. All matches remain provisional; broad semantic anchors require owner review. No source or D4 qualification performed.


## Batch 62 — Semantic prerequisite ownership
All 187 incomplete contracts classified in `SEMANTIC-PREREQUISITE-OWNERSHIP.md`: {'provider candidate': 135, 'owner review': 67, 'external boundary': 1, 'design evidence': 58, 'verification artifact candidate': 51}. Provider candidates require symbol-level review; non-import evidence is excluded from compile graph. Batch 61 graph and readiness status remain provisional.


## Batch 63 — canonical interface and ownership reconciliation

See `assurance/CANONICAL-INTERFACE-BINDING.md` (135 individual proposed bindings) and `assurance/EXPLICIT-OWNERSHIP-DECISIONS.md` (67 individual dispositions). Fresh pinned source inspection confirms legacy Money and hash exports, not target exports. No dependency graph promotion; exact signatures, feature configuration and consumer compilation remain pending. Signed allocation residual termination is a priority regression case.


## Batch 64 — Rust interface and allocation qualification
See assurance/RUST-PUBLIC-INTERFACE-QUALIFICATION.md and assurance/EXACT-ALLOCATION-CORRECTION.md under Common. All 135 PB bindings reviewed; exact exports remain pending. OR-005 proposes a shared integer apportionment kernel, subject to approval and path reconciliation. Allocation nontermination is production-blocking. No new compile edges or D4 promotion; existing source evidence reused.


## Batch 65 — collective numerical qualification
NC-01–12 in `assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md` extend existing exact numerical and monetary contracts with checked division, precision propagation, resource admission, specialist ownership and independent acceptance vectors. Existing Money remains canonical; legacy zero and float fallbacks require explicit migration. No implementation or D4 evidence; no new dependency edges.


## Batch 66

Added TEMPORAL-HISTORICAL-QUALIFICATION.md (TC-01 through TC-12), updated eight Common documents and this master. Prior source evidence only; no new dependency edges, implementation or D4 promotion. Ledger Core unchanged.


## Batch 67

Added Common reference-data lifecycle qualification RD-01 through RD-12 and reconciled eleven existing Common documents. No new FC entries, dependency edges or readiness promotion. Kernel documents unchanged.


## Batch 68 — Interoperability
Added IC-01–12 in Common assurance; updated six Common documents and this master. Existing registers and kernel documents retained. No fresh source inspection, implementation, dependency admission or executable qualification.


## Batch 69

Added scalability qualification SP-01 through SP-12; updated seven Common documents. No source changes, new dependency edges or measured readiness evidence.


## Batch 70 — concurrency and distributed correctness

Added CD-01–12, one standalone specification and six Common document updates. Fresh pinned source inspection of ids.rs, clock.rs and fx.rs. No implementation, new graph edges or D4 promotion. Ledger Core preserved.


## Batch 71
Added observability qualification OD-01 through OD-12; updated five Common documents. Fresh pinned source inspection of document_money.rs and numbers.rs. No implementation or D4 promotion.


## Batch 72
Common configuration qualification CP-01 through CP-12 added; seven Common documents updated. Fresh pinned currency and root source inspection. No implementation or D4 promotion.


## Batch 73

Common dependency governance DG-01 through DG-12; two pinned manifests freshly inspected. No source changes, resolved graph execution, new FC paths or D4 promotion. Ledger Core preserved.


## Batch 74

Added Common build/release qualification BR-01 through BR-12; seven Common documents updated. Pinned manifest and lockfile evidence recorded. No builds executed, no new FC paths or edges, no D4 promotion. Ledger Core unchanged.


## Batch 75 — Migration and legacy retirement

Added `common/rust/crates/common/assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` and updated seven Common documents. Fresh pinned source inspection of treasury_fx lib and Common ledger helper; MR-01–12 proposed. No source changes, tests, new FC entries or D4 promotion.


## Batch 76 closure review
Batch 76 adds architectural closure and gap reassessment; D4 not certified. No new file contracts or graph edges. See `assurance/ARCHITECTURAL-CLOSURE-GAP-REASSESSMENT.md` under Common.


## Batch 77 — Currency closure review
Seven existing currency-linked findings OVL-052/057/066/107/122/129/200 have proposed dispositions in `assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original heading inventory and static catalogue source reviewed; full clause comparison, FC binding and executable evidence pending. No register status or package allocation changed.


## Batch 78 — Units closure

Batch 78: Units original retrieved and initial section mapping completed; three existing findings reassessed, no new FC or dependency edges. Currency and Units initial reviews complete; 14 specialist reviews remain. Ledger Core unchanged.


## Batch 79 — Calendar closure

Batch 79: Calendar initial closure review, nine findings reassessed; 3/16 specialists reviewed. No new FC or edges. Ledger Core unchanged.


## Batch 80 — Jurisdiction closure review

See `assurance/JURISDICTION-ORIGINAL-CLOSURE-REVIEW.md` under Common. OVL-054, OVL-107 and OVL-154 have proposed dispositions, not closure. Fresh taxation rates source confirms default percentages, first-match selection, implicit active flag and string date comparisons. Jurisdiction supplies versioned scoped claims; Taxation and Accounting retain rule and recognition authority. 18 candidate contracts remain unbound individually; no new edges or package admission. Four of sixteen specialist initial reviews recorded; D4 unverified.


## Batch 81 — Standards closure review

See Common `assurance/STANDARDS-ORIGINAL-CLOSURE-REVIEW.md`. OVL-074, OVL-149, OVL-154 and OVL-187 receive proposed review dispositions, not closure. Fresh Accounting excerpts confirm embedded catalogue and replacement of previous assessment records; distinguish reference identity, implementation evidence and compliance. 18 candidate FCs remain individually unbound. Five of sixteen initial specialist reviews recorded. No new edges or D4 promotion.


## Batch 82 — Classification closure review

See `common/rust/crates/common/assurance/CLASSIFICATION-ORIGINAL-CLOSURE-REVIEW.md`. OVL-054, 081, 107, 193 and 197 have proposed dispositions and negative acceptance vectors; no formal closure or new dependency edges. Fresh original design opening sections inspected at pinned commit; consumer source confirmation and full clause comparison remain pending.


## Batch 83 — Commodities closure review

OVL-055 and OVL-107 reassessed; XO-47 retained. Commodity grade, quantity basis, quote basis and historical evidence are distinct from operational inventory and ledger commitment. See `assurance/COMMODITIES-ORIGINAL-CLOSURE-REVIEW.md` under Common for source evidence, acceptance vectors and unresolved gates. Initial specialist review 7/16; no formal closure or new dependencies.


## Batch 84 — Internationalisation closure supplement

See `common/rust/crates/common/assurance/INTERNATIONALISATION-ORIGINAL-CLOSURE-REVIEW.md`. OVL-057, OVL-107 and XO-59 retained; explicit locale and edition, exact parsing, presentation-only rounding, immutable canonical bytes and platform distribution separation. Original opening reviewed at pinned commit; full clauses, consumer inspection, FC bindings and executable evidence pending. No package or dependency approval. Initial specialist reviews 8/16; D4 unverified.


## Batch 85 — Financial Instruments initial closure review

See `common/rust/crates/common/assurance/FINANCIAL-INSTRUMENTS-ORIGINAL-CLOSURE-REVIEW.md`. Fresh original design evidence at pinned commit; XO-45 and OVL-058/149/151 retained. Exact terms, immutable revisions, explicit fixing and settlement evidence; no holdings, recognition, pricing or ledger execution in this foundation. Twelve proposed qualification contracts; no executable evidence, new FC or dependency edges. Initial specialist reviews: 9/16. Full original clause comparison and consumer verification pending.


## Batch 86 — Contracts original closure review

Fresh original design opening reviewed at pinned commit; blob 295e61934bf3f6b7f895f89fda4acac56a06d970. OVL-033 / XO-57 remain open. Common owns pure typed terms and revision evaluation; domain owns lifecycle and persistence. Economic Events supplies occurrence evidence, Accounting recognition, Ledger Core existing evidence binding. Twelve proposed acceptance vectors and migration gates are recorded in common/rust/crates/common/assurance/CONTRACTS-ORIGINAL-CLOSURE-REVIEW.md. No new FC or edges, no executable qualification. Initial specialist reviews 10/16; next Economic Events.


## Batch 87 — Economic Events initial closure review

See `assurance/ECONOMIC-EVENTS-ORIGINAL-CLOSURE-REVIEW.md` under Common. Fresh original design blob 20cd9052b778ea455d540bd00769872ce47399e0; opening 14,000 characters reviewed. EE-01–07 candidate bindings retained; twelve proposed acceptance vectors; distinguish occurrence, transport, recognition and commitment. No new FC or dependency edges, no register status changes, no executable qualification. Initial specialist reviews 11/16; next Market Data.


## Batch 88 — Market Data initial closure review

See `assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original blob bae53cddb130fea9e866167b79fc828ba6ac73ac; opening 15,000 characters reviewed. CO-18 / DA-33 and six OVL anchors retained; twelve proposed acceptance vectors; separate observation selection from accounting policy and transport. No new FC or edges, no executable qualification. Initial specialist reviews 12/16; next Valuation.


## Batch 89 — Valuation initial closure review

See `common/rust/crates/common/assurance/VALUATION-ORIGINAL-CLOSURE-REVIEW.md` (archive-root path). Existing FC-381–400 selected anchors and FC-467–469 retained; 23 candidate bindings pending. Measurement composition belongs to Valuation; generic mathematics, statistics, actuarial models, observations and accounting recognition remain separate. Twelve proposed acceptance vectors, no execution. Fresh original opening review only; consumer source and full clauses pending. No register status or dependency edge changed. Initial specialist reviews: 13 of 16. D4 unverified.


## Batch 90 — Financial Mathematics
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/FINANCIAL-MATHEMATICS-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and FMQ-01–12 proposed acceptance vectors. 14 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 91 — Statistics
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/STATISTICS-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and STQ-01–12 proposed acceptance vectors. 15 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 92 — Actuarial
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/ACTUARIAL-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and AQ-01–12 proposed acceptance vectors. 16 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 93 collective verification
All sixteen initial reviews present; 487 FC path pairs match. Literal specialist references cover 28 distinct OVL and 25 distinct FC identifiers, not semantic closure. See assurance/COLLECTIVE-COMMON-VERIFICATION.md for per-review counts and remaining gates. No readiness promotion or new edges.


## Batch 94 ownership audit
Sixteen specialist ownership dispositions proposed; fresh normal.rs evidence separates probability, option valuation and payload decoding. See assurance/CROSS-SPECIALIST-OWNERSHIP-AUDIT.md. Package placement, consumer inventory and executable qualification remain pending. No readiness promotion.


## Batch 95 — Canonical type reconciliation
See `assurance/CANONICAL-TYPE-RECONCILIATION.md` under Common: sixteen proposed semantic ownership pairs, fresh Money source evidence, checked construction and decoding, dimensionless rates, evidence identity and compatibility gates. Existing FC paths and statuses unchanged; concrete exports and package placement pending.


## Batch 96 — Individual prerequisite evidence audit

See `assurance/INDIVIDUAL-PREREQUISITE-EVIDENCE-AUDIT.md`: 187 incomplete contracts, 312 individual anchors, canonical consumer/provider path checks and evidence gates. FC-156 remains open against pinned root exports. No dependency or readiness promotion.


## Batch 97 — Dependency graph qualification
Reconstructed 573 provisional edges across 487 canonical contracts; 0 nodes remain after topological elimination. See Common assurance `DEPENDENCY-GRAPH-QUALIFICATION.md` for edge register and admission rules. Fresh workspace manifest confirms only root Common membership. No actual Cargo graph or executable verification; 187 incomplete contracts unchanged.


## Batch 98 - Consumer migration evidence
Fresh pinned Treasury FX exports, Ledger Core manifest and Wire manifest reviewed. See assurance/COLLECTIVE-CONSUMER-MIGRATION-REVIEW.md for consumer-specific migration gates and acceptance cases. Preserve canonical type identity and historical ledger bytes; no source changes, executable verification or prerequisite promotion.


## Batch 99 — Consolidated directory architecture
See `assurance/CONSOLIDATED-DIRECTORY-ARCHITECTURE.md` for all 487 matching logical paths, 400 source contracts, 0 candidate module assembly gaps and explicit package allocation gates. No path renumbering, new dependency admission or readiness promotion.


## Batch 100 - Common readiness reassessment
See `assurance/COMMON-D4-READINESS-REASSESSMENT.md` for sixteen specialist admission gates and ordered blockers. All 487 ID/path pairs retained; 187 incomplete contracts unchanged. D4 not demonstrated. No source changes or executable tests.


## Batch 101 numerical prerequisite refinement

See `assurance/NUMERICAL-PREREQUISITE-CLOSURE.md` under Common for 32 individual numerical anchor dispositions, concrete candidate providers, source evidence and counterexamples. No executable closure or dependency admission; FC-320 and FC-334 require additional algorithm ownership decisions. Existing statuses retained.


## Batch 102 monetary closure

See Common `assurance/MONETARY-ARITHMETIC-ALLOCATION-CLOSURE.md` for FC-024–041 refinements and 13776 independent Python reference allocation cases. Rust implementation remains unverified; no contract promotion or dependency admission.


## Batch 103 — Identity and evidence
29 existing file contracts received targeted dispositions in `assurance/CANONICAL-IDENTITY-EVIDENCE-CLOSURE.md`. No new FC identifiers or admitted edges; 187 incomplete contracts retain status. Reference streaming comparisons passed 36/36; Rust qualification pending.


## Batch 104 — Temporal and reference closure
22 existing FC contracts refined in `assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md` (Common root). Strict date/instant separation, explicit clock failure and immutable as-known reference selection required. 148800 Python calendar reference comparisons passed; no Rust conformance or readiness promotion. No new admitted edges.


## Batch 105 — Currency and dimensional semantics

See `common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md`. FC-157–178 individually refined; exact conversion, edition identity, explicit quantum, contextual evidence and shared allocation required. Reference algebra checks passed; no Rust conformance or status promotion.


## Batch 106 — Financial mathematical interfaces

FC-310–325 refined in `assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md` (Common-relative). 136 exact rational reference checks passed; no Rust tests. Explicit signed cash flows, zero-rate handling, multiple-root search coverage and typed failure required. No dependency or readiness promotion.


## Batch 107 — statistical and actuarial refinement
See `assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md` for 18 individual contract dispositions, source evidence and 194 reference checks. Preserve distinct probability and monetary types, stable tail interfaces, immutable assumption editions and explicit incomplete results. No Rust tests, new dependency edges or D4 promotion. Baseline 300 findings, 487 contracts, 573 provisional edges and 187 incomplete contracts retained.


## Batch 108
Added `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md`; refined 21 registered contracts; 5150 exact rational reference checks. Six existing documents updated including this master. No implementation or dependency admission.


## Batch 109 — Market Data and Valuation

Design-only. Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3; complete common/src/fx.rs blob dfbb3fe43bbfae3bdb6e67eb42d1edc1b658b18 freshly inspected. Rate fields from/to/rate/day/source lack recorded time and immutable revision identity. Constructor normalizes strings but does not validate rates. dated checks syntax only. in_force chooses max effective day, ties depend on order; latest has no freshness policy. gap fixes 5% and two decimals, checks zero not negative. Rates::for_item embeds accounting policy. Translated::balances subtracts its own computed residual, so cannot independently validate completeness. Preserve exact Money arithmetic and signed differences. Historical-cost versus fair-value translation policy belongs to Accounting; no universal official-rate rule.


See `common/rust/crates/common/assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md` for individual dispositions and 948 reference checks. No status promotion.

| FC-367 | `src/market_data/exchange_rates/authority.rs` | Require explicit source eligibility and authority policy; source labels alone do not prove authority. |
| FC-370 | `src/market_data/observations/identity.rs` | Bind observation identity to immutable content and namespace; changed content under same revision conflicts. |
| FC-372 | `src/market_data/observations/time.rs` | Require valid effective and recorded instants and explicit cutoff. |
| FC-373 | `src/market_data/quality/eligibility.rs` | Return stale, unavailable, invalid or eligible distinctly; never default to parity. |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Normalize quote direction and unit using exact rational arithmetic; reject incompatible denominations. |
| FC-377 | `src/market_data/selection/evidence.rs` | Return selected revision, rejected candidates and policy edition; equal-ranked conflicting values are ambiguous. |
| FC-380 | `src/market_data/series/revisions.rs` | Append revisions; preserve prior observations and replay cutoff. |
| FC-381 | `src/valuation/approaches/cost.rs` | Require evidenced replacement cost and depreciation assumptions; no default zero. |
| FC-382 | `src/valuation/approaches/income.rs` | Use Financial Mathematics discounting and signed cash flows; missing assumptions unavailable. |
| FC-383 | `src/valuation/approaches/market.rs` | Require comparable instrument, unit, market and date evidence. |
| FC-386 | `src/valuation/history/reproduction.rs` | Replay pinned inputs, model and precision editions; missing edition unavailable. |
| FC-387 | `src/valuation/inputs/evidence.rs` | Bind every material input to observation or explicit assumption evidence. |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Expose input observability and method evidence; Accounting decides applicable hierarchy policy. |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Compute recoverable amount only under supplied measurement policy; missing inputs not zero. |
| FC-393 | `src/valuation/methods/registry.rs` | Version method identity and supported input domains; unknown method rejected. |
| FC-396 | `src/valuation/pricing/options.rs` | Validate option domains; delegate distributions to Statistics; handle expiry and zero volatility explicitly. |
| FC-398 | `src/valuation/results/quantisation.rs` | Use shared quantisation and residual contract; preserve unrounded result. |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Report sensitivity method, perturbation units, uncertainty and numerical enclosure. |


## Batch 110 collective assessment

Archive-based assessment of Batch 109; no fresh repository fetch or Rust execution. Earlier pinned source evidence remains historical. All 487 canonical heading/path pairs agree between master and public interface register. The 196 reported activities correspond to 160 distinct registered contracts; 36 contracts recur. Of 187 incomplete prerequisite contracts, 77 received a targeted disposition and 110 did not. A disposition is not closure; all 187 retain their previous status. The 573 provisional edges are not promoted.

See `assurance/COLLECTIVE-ARCHITECTURAL-CLOSURE-ASSESSMENT.md` for the complete 487-row coverage matrix and remaining gates. No status promotion.


## Batch 111 — Jurisdiction authority refinement

Fresh full source: `rust/crates/domains/taxation/src/rates.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `e2312166f5f632813cfb632680fbef19cf6a16b9`. `default_rate` returns 20 for unknown tax types; `applicable` chooses first matching row; `flag_is_on` defaults malformed/missing to true; `covers` compares date prefixes with inclusive end; `split` rounds to two decimals; `percent_for` uses default table when absent. Preserve exact Money arithmetic and gross/net conservation, not silent defaults. No fresh jurisdiction Rust implementation inspected. These are design requirements, not legal conclusions or implemented fixes.

## Boundary
Jurisdiction owns scoped authority claims, territory relationships and applicability candidates. Taxation owns tax rules and rate choice; Standards owns adoption; Accounting owns recognition; Security verifies authority evidence; Storage persists immutable snapshots; Calendar owns date validation. No automatic legal precedence, geopolitical adjudication, tax rate invention or posting. Legacy inclusive date end must be converted explicitly to exclusive next day using Calendar; overflow or unknown convention fails. Missing active flag must not grant eligibility. Unknown jurisdiction is not global applicability. Multiple applicable authorities remain distinct until domain policy resolves them.


- FC-193: Return a sorted set of scoped candidate claims with reasons and unresolved evidence; overlapping authorities are not a precedence rule. Require subject, activity, territory, effective time and knowledge cutoff; missing required context is indeterminate.
- FC-194: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-195: Bind issuer identity, instrument revision, scope, source digest and effective/recorded intervals. Revocation is a new revision; authentication is external Security evidence, not inferred from a digest.
- FC-196: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-197: Resolve aliases by namespace, edition and effective time. Preserve leading zeros; ambiguous or missing mappings are typed outcomes, never a country fallback.
- FC-198: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-199: Use shared identity semantics FC-053–058 as candidates, not a new ID generator. Rename retains ID; succession is a relationship, not identity equality.
- FC-200: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-201: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-202: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-203: Validate all endpoints, unique revision bindings, interval order and containment acyclicity before publishing immutable snapshot. Distinct competing claims are valid data; contradictory same-revision bytes are conflict.
- FC-204: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-205: Distinguish containment, overlap, succession and claimed authority edges. Only strict containment must be acyclic at a common effective/knowledge slice; do not erase disputed claims.
- FC-206: Use validated Calendar dates and shared temporal primitives; half-open effective and recorded intervals with explicit open end. Select by both cutoffs; equal-ranked conflicting revisions are ambiguous, never input-order selected.
- FC-207: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

See `assurance/JURISDICTION-AUTHORITY-INTERFACE-CLOSURE.md`. 144 synthetic assertions passed; no Rust tests, no new edges, no D4 promotion.

## Batch 112 — Classification and crosswalk interface closure

Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.

### Individual contract refinements

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-208 | `src/classification/codes/mod.rs` | Expose typed code validation only; no implicit integer coercion. |
| FC-209 | `src/classification/codes/validation.rs` | Validate scheme edition and lexical code; preserve leading zeros and case policy. |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Validate directed acyclic broader/narrower edges; allow multiple parents; return cycle witness and bounded traversal failure. |
| FC-211 | `src/classification/concepts/mod.rs` | Expose concept identity and graph queries without domain consequences. |
| FC-212 | `src/classification/extensions/mod.rs` | Expose extension contracts without modifying published schemes. |
| FC-213 | `src/classification/extensions/namespaces.rs` | Require namespace authority and collision checks; extensions cannot impersonate official editions. |
| FC-214 | `src/classification/history/mod.rs` | Expose immutable edition history and explicit historical lookup. |
| FC-215 | `src/classification/history/retirement.rs` | Retirement preserves old identity; successor relations may be many-to-many and never silently rewrite history. |
| FC-216 | `src/classification/labels/localisation.rs` | Resolve labels by explicit locale edition; missing label is not missing concept; delegate linguistic fallback. |
| FC-217 | `src/classification/labels/mod.rs` | Expose label references, not canonical identity derived from display text. |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Return directional typed exact/broader/narrower/related mappings with provenance; one-to-many remains ambiguous absent approved allocation policy. |
| FC-219 | `src/classification/mappings/mod.rs` | Expose mapping validation and lookup; no automatic transitive equivalence. |
| FC-220 | `src/classification/mod.rs` | Publish stable facade; no accounting, tax or security policy. |
| FC-221 | `src/classification/schemes/identity.rs` | Identity comprises namespace, scheme, edition and lexical code; same code across editions is not automatically equivalent. |
| FC-222 | `src/classification/schemes/mod.rs` | Expose scheme metadata and validation; no persistence or remote acquisition. |

### Crosswalk and failure contract

Mappings bind immutable source and target editions, direction, relation, evidence revision and validity. A split into two targets is not a monetary allocation. No inferred inverse or transitive exactness without explicit evidence. Distinguish missing, retired, ambiguous, invalid, unauthorized and resource-incomplete results. Historical selection uses effective time and recorded cutoff; offline missing editions remain unavailable. Security verifies authority; Storage persists snapshots; Internationalisation owns linguistic presentation; domains own consequences; Ledger Core commits records.

### Acceptance and reference verification

Executed 64 exhaustive directed graphs on three vertices: Kahn elimination compared with exhaustive topological permutation existence, all passed. This is a Python reference check, not Rust conformance. Pending vectors: leading-zero preservation; edition collision; diamond hierarchy; cycle witness; one-to-many mapping; missing translation; retired code historical replay; unauthorized extension; cutoff exclusion; bounded traversal failure. No new dependency edges or status promotions. All 187 incomplete contracts remain incomplete pending evidence.

## Batch 113 — Standards and adoption interface closure

Fresh evidence: `rust/crates/domains/accounting/src/standards.rs`, blob `e9d3c383d375815a9db61c4bd7807cfec0b557d6`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, first 19,000 characters. Embedded catalogue, empty unknown requirements, IFRS/USD defaults, 1,000-row retrieval, default asset category, delete/create configuration and policy replacement observed. Module documentation describes default-pass checks and replacement history; check body not inspected in this batch. Transaction atomicity not established. Preserve Book scope and separate metadata from accounting decisions.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Bind adoption to jurisdiction, authority instrument, entity scope and edition; conflicting claims remain candidates. |
| FC-224 | `src/standards/adoption/mod.rs` | Expose adoption queries without asserting legal applicability. |
| FC-225 | `src/standards/editions/mod.rs` | Expose immutable editions and amendment references. |
| FC-226 | `src/standards/editions/validity.rs` | Separate publication, effective and recorded times; reject invalid intervals. |
| FC-227 | `src/standards/identity/issuers.rs` | Identify issuer by namespace and authority evidence, not display name. |
| FC-228 | `src/standards/identity/mod.rs` | Expose issuer and standard identity types; no implicit alias equivalence. |
| FC-229 | `src/standards/mod.rs` | Facade exposes metadata and evidence only, not accounting policy execution. |
| FC-230 | `src/standards/policy/evidence.rs` | Bind capability evidence to requirement revision, implementation version and scope; absence is unknown. |
| FC-231 | `src/standards/policy/mod.rs` | Expose evidence contracts without issuing compliance verdicts. |
| FC-232 | `src/standards/provisions/mod.rs` | Expose provision references and amendment granularity. |
| FC-233 | `src/standards/provisions/references.rs` | Preserve stable provision identity across editions only with explicit mapping. |
| FC-234 | `src/standards/registry/mod.rs` | Expose snapshot validation and lookup, not persistence. |
| FC-235 | `src/standards/registry/validation.rs` | Reject duplicate conflicting identities, dangling references and invalid dates; preserve unknown fields explicitly. |
| FC-236 | `src/standards/relationships/mod.rs` | Expose typed relationships without assuming equivalence. |
| FC-237 | `src/standards/relationships/supersession.rs` | Supersede only explicitly targeted provisions and intervals; preserve unaffected provisions. |

### Semantic and ownership contract

Publication, adoption, effectiveness, entity applicability, implementation capability and demonstrated compliance are independent. Standards owns issuer/edition/provision identity and adoption evidence; Jurisdiction owns authority claims; Calendar validates time; Security authenticates evidence; Storage persists snapshots; Accounting owns recognition and policy; Compliance assesses evidence; Audit independently assures; Ledger Core commits records. Unknown or unavailable requirements must not produce a passing assessment. Preserve historical configurations and assessments; atomic migration belongs to consuming services. Reference content licensing and redistribution permission must be tracked independently of metadata. No new dependency edges or status promotions.

### Reference verification and pending acceptance

Executed 144 synthetic Python comparisons: 24 permutations of four provision revisions across six effective/recorded cutoff scenarios, compared with explicit expected revision pairs. All passed. The model assumes monotonically numbered revisions and no competing claims; it is not a general adoption engine or Rust test. Pending: partial supersession, conflicting adoption, unknown issuer, missing offline edition, unauthorized evidence, unsupported capability, empty versus unknown requirements, invalid intervals, resource exhaustion, historical replay. All 187 incomplete contracts retain status.

## Batch 114 — Commodities and contextual measurement interface closure

Fresh evidence: `rust/crates/common/commodities/COMMODITIES-DESIGN.md`, blob `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters. Original design reports historical inventory Purchase/Sale f64 quantities and prices without independent commodity, grade or unit fields, at historical commit `f54657152668fa897240979147a642a45b78ade8`. No fresh inventory implementation inspection. Preserve inventory ownership and use typed references.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-253 | `src/commodities/delivery/mod.rs` | Expose delivery reference types only; no logistics execution. |
| FC-254 | `src/commodities/delivery/reference.rs` | Bind location, delivery window, specification and terms revision; distinguish location from jurisdiction. |
| FC-255 | `src/commodities/grades/mod.rs` | Expose grade and specification references without fixed grade enumeration. |
| FC-256 | `src/commodities/grades/specifications.rs` | Validate typed property constraints, measurement basis and inclusive/exclusive boundaries; missing required property is unknown. |
| FC-257 | `src/commodities/history/mapping.rs` | Map historical specifications directionally with evidence; never infer equivalence from labels. |
| FC-258 | `src/commodities/history/mod.rs` | Expose immutable revision and mapping contracts. |
| FC-259 | `src/commodities/identity/mod.rs` | Expose namespaced commodity identity independent of grade, lot and instrument. |
| FC-260 | `src/commodities/identity/registry.rs` | Validate registry identity collisions and immutable revisions; no storage ownership. |
| FC-261 | `src/commodities/mod.rs` | Facade exposes reference semantics, not holdings, prices or valuation. |
| FC-262 | `src/commodities/pricing/mod.rs` | Expose quotation compatibility contracts, not market acquisition. |
| FC-263 | `src/commodities/pricing/reference.rs` | Bind quote reference to grade, delivery basis, currency and denominator unit; reject incompatible references. |
| FC-264 | `src/commodities/quality/evidence.rs` | Bind assay evidence to lot, sample, method, uncertainty and recorded cutoff; distinguish missing from failed quality. |
| FC-265 | `src/commodities/quality/mod.rs` | Expose quality evidence and assessment types; no laboratory execution. |
| FC-266 | `src/commodities/quantity/basis.rs` | Define wet/dry and purity bases with typed contextual evidence; delegate arithmetic to Units/numerical foundation. |
| FC-267 | `src/commodities/quantity/mod.rs` | Expose quantity basis contracts without duplicating Units conversions. |

### Contextual measurement contract

Commodity identity is distinct from lot identity, grade, specification revision, quantity, quote and valuation. For wet-basis moisture fraction w in [0,1], dry mass = wet mass × (1-w). Inverse requires w < 1; dry-basis moisture is a different ratio and must not be substituted. Purity requires a specified denominator and assay method. For 1000 kg wet at 12% wet-basis moisture, dry mass is 880 kg; at 10% target moisture, equivalent wet mass is 880/0.9 kg assuming unchanged dry matter. This is a measurement equivalence, not an inventory movement or commercial settlement. No assumed density, moisture, purity or grade. Preserve uncertainty, sample representativeness, time and source; uncertain grade boundary returns indeterminate. Quote compatibility requires commodity/specification, unit, currency, delivery basis, location and time; conversion requires qualified evidence. Classification owns generic taxonomy; Units owns quantity arithmetic; Market Data owns observations; Valuation owns measurement models; Inventory owns holdings; Accounting owns recognition; Ledger Core commits records. No new dependency edges.

### Verification and pending acceptance

Executed 2,020 exact Fraction reference cases: 101 nonnegative integer wet masses (0–100), 20 moisture fractions (0–95% in steps of 5%). Each verifies conservation and inverse recovery. All passed; not Rust tests, assay validation or commercial equivalence verification. Pending acceptance: reject invalid fractions, inverse at 100%, missing basis, incompatible dimensions, conflicting grades, uncertain boundary, stale assay, missing historical specification, unsupported quote basis, unauthorized update, resource exhaustion. Preserve all 187 incomplete prerequisite statuses. FC-449–451 remain registered specification/vector/test anchors, not executed production tests.

## Batch 115 — Internationalisation interface closure

Fresh complete source: `rust/crates/common/src/numbers.rs`, blob `527a3822d8574b88cd0b90a815371336839bcd29`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. `round_dp` uses f64 formatting and parsing, passes nonfinite values through and returns original on parse failure; `money` fixes two places; `python_float` is legacy narrative formatting. Preserve consolidated helpers during migration; do not use them as canonical exact presentation or monetary policy.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-238 | `src/internationalisation/compatibility/mod.rs` | Expose compatibility contracts without implicit locale defaults. |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | Pin locale data, Unicode and formatting algorithm editions; missing edition prevents exact reproduction. |
| FC-240 | `src/internationalisation/currency/mod.rs` | Expose currency presentation only; no exchange or arithmetic. |
| FC-241 | `src/internationalisation/currency/presentation.rs` | Use qualified currency identity and display quantum; distinguish display rounding from stored value; disambiguate symbols. |
| FC-242 | `src/internationalisation/dates/mod.rs` | Expose calendar presentation only. |
| FC-243 | `src/internationalisation/dates/presentation.rs` | Format typed dates with explicit calendar, zone and locale; never infer ambiguous dates. |
| FC-244 | `src/internationalisation/locale/identity.rs` | Preserve canonical locale identity and explicit fallback chain; unsupported locale typed failure. |
| FC-245 | `src/internationalisation/locale/mod.rs` | Expose immutable locale context and data references. |
| FC-246 | `src/internationalisation/mod.rs` | Facade excludes canonical wire encoding, accounting policy and monetary arithmetic. |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Format exact decimals with explicit digit set, grouping and precision; no float coercion. |
| FC-248 | `src/internationalisation/numbers/mod.rs` | Expose separate display and parse interfaces with typed errors. |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Validate grouping, sign, digits and decimal separator against selected grammar; ambiguous input requires explicit locale; return exact decimal. |
| FC-250 | `src/internationalisation/text/direction.rs` | Isolate interpolated text for bidirectional rendering; never change canonical identifier bytes. |
| FC-251 | `src/internationalisation/text/messages.rs` | Use versioned message templates, typed placeholders and locale plural rules; no silent missing placeholder. |
| FC-252 | `src/internationalisation/text/mod.rs` | Expose text presentation contracts; UI owns rendering and accessibility. |

### Presentation isolation

Locale context pins language, script, region, numbering system, calendar, data edition and fallback policy. Canonical decimal, currency identity, instant and identifier remain unchanged. Display rounding is explicitly lossy and must never be parsed back as the authoritative value. Exact input parsing uses explicit locale grammar and returns a typed decimal or ambiguity/error. For example 1,234 can mean 1234 or 1.234 depending on grammar; never guess. Currency symbols are not unique identities. Unicode normalization of display text must not normalize canonical IDs without identity-owner policy. Bidirectional isolation belongs to presentation; reject prohibited controls in identifier input according to the authoritative identity contract. Messages use typed placeholders, plural rules and explicit fallback; no fabricated translation. Historical replay pins linguistic resources and formatter edition. Missing offline resources return unavailable or explicitly labelled fallback; no network dependency for installed resources. Currency owns denomination, Calendar owns time semantics, numerical foundation owns arithmetic, Wire owns canonical encoding, UI owns accessibility, Ledger Core owns commitment. No new edges.

### Verification and pending acceptance

Executed 1,206 Python Decimal round trips for signed integers -100..100 scaled by 0, 2 or 6 decimal places, with dot or comma decimal separators and no grouping. All passed. This is a restricted reference arithmetic/presentation check, not a production locale parser, Unicode, plural, bidi or Rust test. Pending acceptance: invalid grouping, mixed scripts, ambiguous locale, missing currency, unsupported locale, historical edition missing, ambiguous civil date, bidi isolation, plural categories, missing placeholders, resource exhaustion. FC-485–487 remain specification/vector/test anchors; no readiness promotion. All 16 specialist foundations now have targeted second-pass review documents; this is coverage, not closure. All 187 incomplete prerequisite statuses retained.


## Batch 116 — Generic numerical ownership

Differentiation request binds function/model revision, ordered variables, domain, derivative order, method, precision, step policy and budget. Return value or enclosure, error estimate qualification and evaluation count. Exact symbolic/automatic differentiation where supported; finite differences are approximations, not proof. Reject undefined or nonsmooth points unless a separately typed directional/subgradient contract is requested. Gradient length n; Jacobian m by n; Hessian n by n with symmetry only under appropriate smoothness. Never infer a zero derivative from failed evaluation.

Matrix request binds shape, scalar representation, layout, precision and units supplied by consumer. Checked shape products and allocation; zero-sized shapes explicitly specified. Solve Ax=b with rank, residual, conditioning evidence and method version; distinguish inconsistent, underdetermined, singular, ill-conditioned and exhausted. Do not form inverse by default. LU with pivoting for general square systems, QR for least squares, SVD/rank-revealing methods for rank deficiency, Cholesky only for verified positive definite matrices. Deterministic tie rules and reduction order; no silent regularisation. Regression owns model assumptions and inference, not generic decomposition.

Optimisation request binds objective, feasible domain, constraints, starting point, tolerance and budget. Return feasible candidate with residual and termination reason; distinguish local convergence, global certificate, infeasible, unbounded, invalid and budget exhausted. No claim of global optimality from local stationarity. Preserve exact money at domain boundaries; approximations require explicit quantisation and uncertainty.

## Existing contract refinements
- FC-004 `src/numeric/decimal/arithmetic.rs`: Checked scalar arithmetic; no matrix-specific duplicate arithmetic.
- FC-008 `src/numeric/fractions/rational.rs`: Exact rational reference arithmetic; not mandatory production matrix scalar.
- FC-011 `src/numeric/precision/context.rs`: Precision context includes derivative step and conditioning policy references.
- FC-018 `src/numeric/approximation/error_bounds.rs`: Error bounds distinguish certified enclosure from heuristic estimate.
- FC-019 `src/numeric/approximation/finite.rs`: Reject nonfinite intermediate results explicitly.
- FC-020 `src/numeric/approximation/tolerance.rs`: Separate residual, step, feasibility and conditioning tolerances.
- FC-022 `src/numeric/approximation/solvers.rs`: Scalar root solving remains distinct from linear systems and optimisation.
- FC-320 `src/financial_math/sensitivity/derivatives.rs`: Financial derivative semantics consume proposed generic derivative mechanism; provider unresolved.
- FC-334 `src/statistics/estimation/regression.rs`: Regression consumes proposed matrix mechanisms; inference and model diagnostics remain Statistics-owned.


See assurance/GENERIC-NUMERICAL-OWNERSHIP-QUALIFICATION.md for evidence, proposed unregistered paths and reference checks. No status promotion or new edges.


## Batch 117 — Remaining prerequisite reconciliation

Reviewed all 187 incomplete consumers and 312 anchors; 97 consumers had no targeted review in Batches 101–116. See assurance/REMAINING-PREREQUISITE-RECONCILIATION.md for individual qualification gates. No status promotion or new edges.


## Batch 118 — Dependency graph reassessment

Reconstructed 573 provisional edges across 487 nodes; matched Batch 97 exactly. Two cycle checks passed for baseline only. See assurance/CANONICAL-DEPENDENCY-GRAPH-REASSESSMENT.md for individual screening and candidate cycle risks. No new edges or status promotion.


## Batch 119 — Consumer migration qualification

See `assurance/COLLECTIVE-CONSUMER-MIGRATION-QUALIFICATION.md` relative to Common root. Nine evidence-labelled consumer cohorts; fresh document_money source confirms lossy numeric rate decoding and malformed-as-absent behaviour. Require exact lexeme, qualified currency pair, historical schema, read-only shadow comparison, explicit cutover and rollback without rewriting commitments. 604 reference assertions passed; no Rust or consumer cutover qualification. Existing registers and Ledger Core unchanged.


## Batch 120 — Readiness decision

See `assurance/COMMON-ARCHITECTURAL-READINESS-DECISION.md` for 487 individual dispositions and seven open admission gates. Review cycle complete; D4 not demonstrated. 187 incomplete contracts, 312 anchors, 573 provisional edges, 14 proposed paths and zero of nine consumer cohorts qualified for cutover. No source change or status promotion.


## Batch 121 — Package allocation proposal

See `assurance/CANONICAL-PACKAGE-ALLOCATION.md` for all 487 path allocations and fourteen unregistered numerical proposals. Retain one vimbai_common package with internal modules pending explicit approval; no new Cargo dependencies, canonical IDs or edges. G1 remains open.

## Batch 122 — Exact Money correctness qualification

Fresh source: `rust/crates/common/src/money.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`, opening 23,000 characters including all arithmetic implementations and most tests. Preserve BigDecimal-backed Money and exact string serialization. Existing tests were read, not run.

### Concrete counterexamples

- Weighted allocation of 2 minor units across three equal weights: each share 2/3 rounds to 1; sum 3, leftover -1. The loop adds 1 to a part and subtracts 1 from leftover, moving away from zero indefinitely. Do not execute this unbounded loop. Negative 1 across three equal weights similarly starts with leftover -1.
- All-zero weights: 3 minor units across two recipients yields rounded base 2, spare -1; the bounded loop increments both parts, yielding 3+3=6 instead of 3. Negative weights are silently clamped and empty weights return empty even for nonzero amount.
- `over` and `ratio_pct` return zero on zero denominator; `Div` directly delegates to BigDecimal with no local guard. Exact dependency failure behaviour not tested. `over` rounds to 34 decimal places, not 34 significant digits; upstream division precision must also be qualified.
- `from_json` and `amount_of` use `as_f64().unwrap_or(0.0)`; null and missing become zero. Deserialize takes a different numeric path; exact lexical preservation depends on parser configuration. Preserve strict strings, isolate legacy input, do not silently reinterpret persisted records.
- `round` clamps negative scale to zero; `pow10` loops by scale; exponent and precision resource limits require explicit caller budgets, checked arithmetic and typed failure. Arbitrary precision is not infinite memory.

### Proposed checked allocation contract

Quantise once under explicit currency quantum and rounding policy, return quantisation residual separately. Convert target to integer quantum count. Reject negative weights, duplicate recipient IDs, empty nonzero allocation and all-zero weights unless an explicit equal-weight policy is selected. Use absolute target, exact rational quotas, integer floors, and distribute the bounded remainder by descending fractional remainder with stable recipient identity tie-break. Restore sign. Zero-weight recipients receive zero. Complexity O(n log n) comparisons, O(n) storage, subject to operand size and budget. No loop proportional to monetary magnitude. Require exact sum, sign symmetry, quota error less than one quantum and deterministic ordering. Reference test uses positional keys only; stable-ID permutation and resource failures remain pending.

### Interface and failure semantics

Checked arithmetic returns typed errors for invalid scale, undefined operation, budget exhaustion and incompatible currency context. Nonterminating division returns exact rational or explicitly rounded result with residual/enclosure; no implicit 34-place policy. Currency owns denomination, numerical foundation owns generic arithmetic, Money owns amount semantics, Wire owns lexical decoding, Accounting owns recognition, Ledger Core owns commitment. Preserve historical encoding and migrate call sites before retiring unchecked operators. No new edges or status promotions.

### Registered Money contract scope

| ID | Path | Qualification |
|---|---|---|
| FC-024 | `src/monetary/representation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-031 | `src/monetary/arithmetic/division.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-032 | `src/monetary/conversion/exact.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-035 | `src/monetary/allocation/proportional.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-036 | `src/monetary/allocation/weighted.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-037 | `src/monetary/allocation/remainder.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-039 | `src/monetary/validation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-041 | `src/monetary/validation/scale.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |

Executed 13776 exact Fraction allocation cases (1–4 recipients, weights 0–3 excluding all-zero, targets −20…20), four invariant assertions per case plus internal remainder bound. All passed. This is a synthetic reference algorithm, not a Rust test or proof of arbitrary resource behaviour. All 187 incomplete contracts retain status.

## Batch 123 — Lossless Wire representation qualification

Fresh complete source: `rust/crates/common/src/document_money.rs`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`. Numeric exchange rates pass through as_f64 and to_string; unsupported types and empty strings become absent. Null and missing are also absent. Positive-rate validation exists and must be preserved. Currency normalization is trim/uppercase, not identity validation. This is a Common boundary helper, not a fresh inspection of Wire itself. Batch 122 money.rs evidence remains applicable.

### Normative proposal

Wire owns schema-specific decoding and canonical external bytes; Common owns reusable decimal/integer/text primitives and Money semantics. Preserve exact numeric lexemes before generic JSON conversion, or require decimal strings on new authoritative schemas. Reject malformed types, duplicate object keys, nonfinite tokens and unsupported schema editions. Distinguish missing, null, invalid and explicit zero; optional null policy must be schema-defined. Preserve six-place boundary where explicitly required, never silently truncate higher precision: reject or explicitly quantise under approved policy with residual evidence. Rate precision is independently specified. Preserve original committed bytes and schema edition; canonicalization of new records must not rewrite historical commitments. Canonical decimal rules must define sign, zero, exponent, trailing zeros and scale semantics; numeric equality does not imply byte equality. Require explicit field ordering, UTF-8 and normalization policy, framing and version binding. Never normalize identifiers merely because presentation text can be normalized. Unknown fields must follow edition-specific reject/preserve rules. Bound input bytes, nesting, exponent and coefficient work through caller budgets before expansion; return typed failure without partial authoritative result. Offline replay uses original schema and reference editions. No reverse dependency from Common to Wire or Ledger Core. No new graph edges or status promotion.

### Acceptance gates

Exact large integer and fractional input; tiny and huge exponents under qualified budgets; negative zero policy; malformed and absent fields distinct; duplicate keys rejected before map collapse; unknown edition rejected; stable canonical bytes across targets; historical commitment unchanged; interrupted decoding no partial posting; resource exhaustion typed; compatibility adapters preserve original evidence. Actual Rust parser features, Wire call sites, canonical byte vectors and offline migration remain unverified.

| Contract | Registered path | Required qualification |
|---|---|---|
| FC-005 | `src/numeric/decimal/canonical.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-032 | `src/monetary/conversion/exact.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-092 | `src/encoding/canonical/decimal.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-093 | `src/encoding/canonical/integer.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-094 | `src/encoding/canonical/ordering.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-095 | `src/encoding/canonical/text.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-096 | `src/encoding/structured/extraction.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-097 | `src/encoding/structured/presence.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-098 | `src/encoding/structured/validation.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-117 | `src/encoding/canonical/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-118 | `src/encoding/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-119 | `src/encoding/structured/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-431 | `tests/encoding/cases.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |

Executed 1210 Python Decimal/JSON assertions: 201 signed values × three scales × two decoding routes, plus four large/exponent lexemes. All passed. This is a restricted reference model, not Rust or canonical byte conformance.

## Batch 124 — Individual interface signatures: numerical and monetary core

Scope: FC-001–041 only. Source evidence reused from Batch 122 money.rs and Batch 123 document_money.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. No fresh repository fetch or Rust compilation. All signatures below are proposed except the existing Money::parse signature. Names are not verified exports. Preserve root Money identity; SignedAmount must be an alias or validated view, not another arithmetic engine. BigInt is a provisional integer abstraction, not an approved dependency. Ratio and Percentage must specify units and conversion exactly. WorkBudget is caller-owned, monotonically consumed, and must cover coefficient sizes, allocation and intermediate work; no partial authoritative result on exhaustion. Borrowed inputs do not escape calls; outputs own their data. Error enums must distinguish invalid input, zero denominator, currency mismatch, unsupported policy, inexactness and resource exhaustion. No implicit f64 monetary conversion. Comparison may require budget qualification for large scales; the proposed compare_money signature must be revisited if its implementation cannot bound work. Quantized results carry residual and policy identity. DivisionEvidence must distinguish exact rational from explicitly rounded output. Allocation uses stable unique recipient identities and exact integer quotas, no residual loop proportional to amount. Existing unbudgeted Money::parse is compatibility only; strict callers use parse_money_exact. No new edges admitted; all existing prerequisite statuses retained.

| Contract | Canonical path | Proposed signature |
|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | `Decimal::from_parts(coefficient: BigInt, scale: Scale, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-002 | `src/numeric/decimal/parsing.rs` | `parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-003 | `src/numeric/decimal/comparison.rs` | `compare_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Ordering, NumericError>` |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | `add_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-005 | `src/numeric/decimal/canonical.rs` | `canonical_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, NumericError>` |
| FC-006 | `src/numeric/integer/checked.rs` | `checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, NumericError>` |
| FC-007 | `src/numeric/integer/conversion.rs` | `to_i64(value: &BigInt) -> Result<i64, NumericError>` |
| FC-008 | `src/numeric/fractions/rational.rs` | `Rational::new(numerator: BigInt, denominator: BigInt, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-009 | `src/numeric/fractions/ratio.rs` | `Ratio::new(value: Rational) -> Ratio` |
| FC-010 | `src/numeric/fractions/percentage.rs` | `Percentage::from_ratio(value: &Ratio, budget: &mut WorkBudget) -> Result<Percentage, NumericError>` |
| FC-011 | `src/numeric/precision/context.rs` | `PrecisionContext::validate(&self) -> Result<(), NumericError>` |
| FC-012 | `src/numeric/precision/exactness.rs` | `Exactness::is_exact(&self) -> bool` |
| FC-013 | `src/numeric/precision/representability.rs` | `is_representable(value: &Rational, scale: Scale, budget: &mut WorkBudget) -> Result<bool, NumericError>` |
| FC-014 | `src/numeric/precision/scale.rs` | `Scale::try_from_i64(value: i64) -> Result<Scale, NumericError>` |
| FC-015 | `src/numeric/rounding/modes.rs` | `RoundingMode::validate_for(&self, policy: &QuantizationPolicy) -> Result<(), NumericError>` |
| FC-016 | `src/numeric/rounding/quantization.rs` | `quantize(value: &Rational, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Decimal>, NumericError>` |
| FC-017 | `src/numeric/rounding/residual.rs` | `residual(original: &Rational, rounded: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | `Enclosure::new(lower: Decimal, upper: Decimal) -> Result<Enclosure, NumericError>` |
| FC-019 | `src/numeric/approximation/finite.rs` | `Finite::try_from_f64(value: f64) -> Result<Finite, NumericError>` |
| FC-020 | `src/numeric/approximation/tolerance.rs` | `Tolerance::validate(&self) -> Result<(), NumericError>` |
| FC-021 | `src/numeric/approximation/interpolation.rs` | `interpolate(points: &[Point], x: &Decimal, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-022 | `src/numeric/approximation/solvers.rs` | `solve_root<F: ScalarFunction>(f: &F, bracket: &Interval, policy: &SolverPolicy, budget: &mut WorkBudget) -> Result<RootEvidence, NumericError>` |
| FC-023 | `src/numeric/approximation/transcendental.rs` | `evaluate_transcendental(op: TranscendentalOp, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-024 | `src/monetary/representation/amount.rs` | `Money::parse(text: &str) -> Result<Money, MoneyError>` |
| FC-025 | `src/monetary/representation/currency_amount.rs` | `CurrencyAmount::new(amount: Money, currency: CurrencyId) -> CurrencyAmount` |
| FC-026 | `src/monetary/representation/signed_amount.rs` | `SignedAmount::new(amount: Money) -> SignedAmount` |
| FC-027 | `src/monetary/arithmetic/addition.rs` | `add_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | `subtract_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | `compare_money(a: &CurrencyAmount, b: &CurrencyAmount) -> Result<Ordering, MoneyError>` |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | `multiply_money(a: &Money, factor: &Decimal, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-031 | `src/monetary/arithmetic/division.rs` | `divide_checked(a: &Money, b: &Money, policy: &DivisionPolicy, budget: &mut WorkBudget) -> Result<DivisionEvidence, MoneyError>` |
| FC-032 | `src/monetary/conversion/exact.rs` | `parse_money_exact(text: &str, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | `detect_loss(original: &Decimal, converted: &Decimal, budget: &mut WorkBudget) -> Result<LossEvidence, MoneyError>` |
| FC-034 | `src/monetary/conversion/quantized.rs` | `quantize_money(value: &Money, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, MoneyError>` |
| FC-035 | `src/monetary/allocation/proportional.rs` | `allocate_proportional(total: &Money, recipients: &[RecipientId], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-036 | `src/monetary/allocation/weighted.rs` | `allocate_checked(total: &Money, shares: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-037 | `src/monetary/allocation/remainder.rs` | `rank_remainders(shares: &[ExactQuota], budget: &mut WorkBudget) -> Result<Vec<RecipientId>, AllocationError>` |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | `reconcile_allocation(target: &Money, result: &AllocationResult, budget: &mut WorkBudget) -> Result<(), AllocationError>` |
| FC-039 | `src/monetary/validation/amount.rs` | `validate_amount(value: &Money, policy: &AmountPolicy) -> Result<(), MoneyError>` |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | `require_same_currency(a: &CurrencyId, b: &CurrencyId) -> Result<(), MoneyError>` |
| FC-041 | `src/monetary/validation/scale.rs` | `validate_scale(value: &Money, policy: &ScalePolicy) -> Result<(), MoneyError>` |

Acceptance: compile each signature against the actual provider and consumer, verify type identity and visibility, check all supported feature/target combinations, exercise typed failures and resource budgets, verify historical canonical bytes unchanged. Remaining FC-042–487 require subsequent signature review; no claim of full interface closure.

## Batch 125 — Foundational interface signature reconciliation

Scope FC-042–103 (62 paths); FC-104–156 compatibility and assembly deferred, specialist reference data FC-157 onward deferred. Archive-based review using prior ids.rs, clock.rs, dates.rs, hash.rs and money.rs evidence; no fresh source fetch. All names are proposed, not compiled exports. Generic type declarations and error conversion bindings remain to be specified. No new edges or status promotions.

| Contract | Canonical path | Proposed interface |
|---|---|---|
| FC-042 | `src/foundation/types.rs` | `validate_type_identity(value: &TypeDescriptor, expected: &TypeDescriptor) -> Result<(), CompatibilityError>` |
| FC-043 | `src/foundation/semantics.rs` | `validate_semantics(actual: &SemanticEdition, required: &SemanticEdition) -> Result<(), CompatibilityError>` |
| FC-044 | `src/foundation/invariants.rs` | `check_invariant(value: &InvariantEvidence) -> Result<(), ValidationError>` |
| FC-045 | `src/foundation/capabilities.rs` | `require_capability(set: &CapabilitySet, required: &CapabilityId) -> Result<(), CompatibilityError>` |
| FC-046 | `src/errors/arithmetic.rs` | `ArithmeticError enum: ZeroDenominator, Unrepresentable, BudgetExceeded` |
| FC-047 | `src/errors/compatibility.rs` | `CompatibilityError enum: IncompatibleEdition, CurrencyMismatch, UnsupportedCapability` |
| FC-048 | `src/errors/conversion.rs` | `ConversionError enum: Inexact, InvalidSource, Unrepresentable` |
| FC-049 | `src/errors/representation.rs` | `RepresentationError enum: Malformed, UnsupportedEncoding, NonCanonical` |
| FC-050 | `src/errors/resource.rs` | `ResourceError enum: BudgetExceeded, AllocationFailed, Cancelled` |
| FC-051 | `src/errors/temporal.rs` | `TemporalError enum: InvalidDate, InvalidOffset, OutOfRange, Ambiguous` |
| FC-052 | `src/errors/validation.rs` | `ValidationError enum: Missing, Malformed, Conflict, OutOfRange` |
| FC-053 | `src/primitives/identifiers/representation.rs` | `Identifier::from_parts(namespace: NamespaceId, local: LocalId) -> Result<Identifier, ValidationError>` |
| FC-054 | `src/primitives/identifiers/namespace.rs` | `NamespaceId::parse(text: &str, budget: &mut WorkBudget) -> Result<NamespaceId, ValidationError>` |
| FC-055 | `src/primitives/identifiers/parsing.rs` | `parse_identifier(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Identifier, ValidationError>` |
| FC-056 | `src/primitives/identifiers/validation.rs` | `validate_identifier(id: &Identifier, policy: &IdentifierPolicy) -> Result<(), ValidationError>` |
| FC-057 | `src/primitives/identifiers/generation.rs` | `generate_identifier(source: &mut impl IdentifierSource, namespace: &NamespaceId, budget: &mut WorkBudget) -> Result<Identifier, ResourceError>` |
| FC-058 | `src/primitives/versions/representation.rs` | `VersionId::parse(text: &str, budget: &mut WorkBudget) -> Result<VersionId, ValidationError>` |
| FC-059 | `src/primitives/versions/comparison.rs` | `compare_versions(a: &VersionId, b: &VersionId, policy: &VersionPolicy) -> Result<Ordering, CompatibilityError>` |
| FC-060 | `src/primitives/versions/progression.rs` | `next_version(current: &VersionId, policy: &VersionPolicy) -> Result<VersionId, ValidationError>` |
| FC-061 | `src/primitives/sequences/representation.rs` | `Sequence::new(value: u64) -> Sequence` |
| FC-062 | `src/primitives/sequences/progression.rs` | `Sequence::next(self) -> Result<Sequence, SequenceError>` |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | `SequenceError enum: Exhausted` |
| FC-064 | `src/primitives/ranges/bounds.rs` | `Bounds::new(lower: Bound<T>, upper: Bound<T>) -> Result<Bounds<T>, ValidationError> where T: Ord` |
| FC-065 | `src/primitives/ranges/intervals.rs` | `Interval::new(start: T, end: T) -> Result<Interval<T>, ValidationError> where T: Ord` |
| FC-066 | `src/primitives/values/comparison.rs` | `compare_values(a: &TypedValue, b: &TypedValue, budget: &mut WorkBudget) -> Result<Ordering, CompatibilityError>` |
| FC-067 | `src/primitives/values/presence.rs` | `Presence<T> enum: Missing, Null, Present(T)` |
| FC-068 | `src/primitives/values/typed_value.rs` | `TypedValue::validate(&self, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-069 | `src/accumulation/sum.rs` | `sum_exact(values: impl Iterator<Item = Money>, budget: &mut WorkBudget) -> Result<Money, ArithmeticError>` |
| FC-070 | `src/accumulation/incremental.rs` | `Accumulator::push(&mut self, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` |
| FC-071 | `src/accumulation/keyed.rs` | `KeyedAccumulator::push(&mut self, key: &Identifier, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` |
| FC-072 | `src/accumulation/merge.rs` | `merge_accumulators(a: &Accumulator, b: &Accumulator, budget: &mut WorkBudget) -> Result<Accumulator, ArithmeticError>` |
| FC-073 | `src/accumulation/ordered.rs` | `accumulate_ordered(items: &[SequencedAmount], budget: &mut WorkBudget) -> Result<Money, ValidationError>` |
| FC-074 | `src/accumulation/signed_movement.rs` | `signed_movement(amount: &Money, direction: MovementDirection) -> Result<Money, ValidationError>` |
| FC-075 | `src/temporal/civil_date.rs` | `CivilDate::new(year: i64, month: u8, day: u8) -> Result<CivilDate, TemporalError>` |
| FC-076 | `src/temporal/instant.rs` | `Instant::from_parts(seconds: i64, nanos: u32) -> Result<Instant, TemporalError>` |
| FC-077 | `src/temporal/duration.rs` | `Duration::from_parts(seconds: i64, nanos: i32) -> Result<Duration, TemporalError>` |
| FC-078 | `src/temporal/offset.rs` | `Offset::from_seconds(seconds: i32) -> Result<Offset, TemporalError>` |
| FC-079 | `src/temporal/interval.rs` | `TemporalInterval::new(start: Instant, end: Instant) -> Result<TemporalInterval, TemporalError>` |
| FC-080 | `src/temporal/parsing.rs` | `parse_instant(text: &str, edition: &TemporalEdition, budget: &mut WorkBudget) -> Result<Instant, TemporalError>` |
| FC-081 | `src/temporal/clocks/contract.rs` | `trait Clock { fn now(&self) -> Result<Instant, TemporalError>; }` |
| FC-082 | `src/temporal/clocks/supplied.rs` | `SuppliedClock::new(instant: Instant) -> SuppliedClock` |
| FC-083 | `src/temporal/clocks/system.rs` | `SystemClock::now(&self) -> Result<Instant, TemporalError>` |
| FC-084 | `src/cryptography/digest/algorithm.rs` | `DigestAlgorithm::resolve(id: &AlgorithmId) -> Result<DigestAlgorithm, CompatibilityError>` |
| FC-085 | `src/cryptography/digest/representation.rs` | `Digest::new(algorithm: DigestAlgorithm, bytes: Vec<u8>) -> Result<Digest, ValidationError>` |
| FC-086 | `src/cryptography/digest/validation.rs` | `validate_digest(value: &Digest) -> Result<(), ValidationError>` |
| FC-087 | `src/cryptography/hashing/sha256.rs` | `sha256(bytes: &[u8], budget: &mut WorkBudget) -> Result<Digest, ResourceError>` |
| FC-088 | `src/cryptography/hashing/streaming.rs` | `trait DigestStream { fn update(&mut self, bytes: &[u8], budget: &mut WorkBudget) -> Result<(), ResourceError>; fn finish(self) -> Result<Digest, ResourceError>; }` |
| FC-089 | `src/cryptography/hashing/verification.rs` | `verify_digest(expected: &Digest, actual: &Digest) -> Result<bool, CompatibilityError>` |
| FC-090 | `src/encoding/binary/base64.rs` | `decode_base64(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | `decode_hex(text: &str, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-092 | `src/encoding/canonical/decimal.rs` | `encode_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` |
| FC-093 | `src/encoding/canonical/integer.rs` | `encode_integer(value: &BigInt, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` |
| FC-094 | `src/encoding/canonical/ordering.rs` | `compare_canonical_keys(a: &str, b: &str, edition: &EncodingEdition) -> Result<Ordering, RepresentationError>` |
| FC-095 | `src/encoding/canonical/text.rs` | `encode_text(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-096 | `src/encoding/structured/extraction.rs` | `extract_field<'a>(object: &'a StructuredValue, key: &str) -> Result<Presence<&'a StructuredValue>, ValidationError>` |
| FC-097 | `src/encoding/structured/presence.rs` | `require_present<T>(value: Presence<T>) -> Result<T, ValidationError>` |
| FC-098 | `src/encoding/structured/validation.rs` | `validate_structure(value: &StructuredValue, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-099 | `src/validation/numeric.rs` | `validate_numeric(value: &Decimal, policy: &NumericPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-100 | `src/validation/presence.rs` | `validate_presence<T>(value: &Presence<T>, policy: &PresencePolicy) -> Result<(), ValidationError>` |
| FC-101 | `src/validation/range.rs` | `validate_range<T: Ord>(value: &T, bounds: &Bounds<T>) -> Result<(), ValidationError>` |
| FC-102 | `src/validation/resource_budget.rs` | `WorkBudget::charge(&mut self, cost: WorkCost) -> Result<(), ResourceError>` |
| FC-103 | `src/validation/text.rs` | `validate_text(text: &str, policy: &TextPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` |

### Qualification rules
Identity generation consumes supplied entropy or authoritative identity source; no claim of uniqueness from local counters. Version comparison requires a declared scheme; sequence exhaustion never wraps. Bounds and intervals explicitly define endpoint inclusion; temporal intervals use half-open semantics and reject reversed endpoints. CivilDate validates month lengths and leap years; instant nanoseconds are normalized and checked; duration and offset policies need explicit ranges. SystemClock is a compatibility adapter, not a scheduling authority; wall clock is not monotonic. Accumulation accepts already qualified currency and movement semantics; no ledger replay or accounting policy. Merge must reject incompatible scopes and duplicate evidence where applicable. Digest equality is not authentication; Security owns signatures and trust. Streaming hashing must use reviewed implementation and reject updates after finalization. Canonical decimal encoding delegates to FC-005, not a second formatter; structured extraction borrows from its input only. Reject duplicate keys before map construction at Wire boundary. Missing/null/present are distinct; malformed is a typed error, not a fourth successful value. WorkBudget charges must be checked before allocation; no fixed business-size limits. Error enums above are illustrative minimum variants; all budgeted functions must preserve resource failure via explicit variants or a shared error wrapper. Generic comparison and validation need budget qualification for unbounded operands. No partial authoritative output on failure.

Acceptance: compile exact signatures and type identities, test exhaustion, malformed input, historical replay, duplicate identities, leap-day boundaries, digest chunk equivalence, and budget failures. No Rust tests executed. Cumulative detailed pass 103/487.

## Batch 126 — Compatibility and module assembly

Fresh complete lib.rs, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 73ad8040a697df04af553b24bb660f5b624d1a4a. Twelve public modules and three root reexports observed. Root py_round/py_round2 are binary float parity helpers; favorable_adverse classifies zero as adverse; with_id overwrites existing id on objects and silently ignores nonobjects; secret_from_environment reads process environment, secret_from selects first nonblank trimmed VIMBAI_JWT_SECRET then JWT_SECRET. Proposed migration: presentation parity adapters only; variance policy belongs to consuming domain; structured stamping requires explicit collision policy; secret resolution belongs to Security/deployment integration, preserving compatibility until callers migrate. No current call sites verified.

| Contract | Canonical path | Proposed assembly or adapter contract |
|---|---|---|
| FC-104 | `src/compatibility/deprecated_exports.rs` | Inventory deprecated exports by exact old path and signature; retain only qualified aliases; attach migration edition and consumer evidence. |
| FC-105 | `src/compatibility/legacy_decimal.rs` | adapt_legacy_decimal(value: f64) -> Result<Lossy<Money>, ConversionError>; never recover claimed original precision. |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | parse_legacy_decimal_text(text: &str, budget: &mut WorkBudget) -> Result<Money, ConversionError>; preserve lexical evidence separately. |
| FC-107 | `src/compatibility/legacy_identifier.rs` | adapt_legacy_identifier(text: &str, namespace: &NamespaceId) -> Result<Identifier, ValidationError>; no uniqueness claim. |
| FC-108 | `src/compatibility/legacy_payload.rs` | extract_legacy_payload(value: &StructuredValue, key: &str) -> Result<Presence<&StructuredValue>, ValidationError>; explicit input lifetime on return. |
| FC-109 | `src/compatibility/legacy_rounding.rs` | legacy_round(value: f64, places: usize) -> f64; preserve only qualified presentation parity; authoritative rounding delegates to FC-016. |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | adapt_legacy_timestamp(value: f64, policy: &TemporalEdition) -> Result<Lossy<Instant>, TemporalError>; reject nonfinite and out-of-range. |
| FC-111 | `src/accumulation/mod.rs` | Declare direct children: incremental, keyed, merge, ordered, signed_movement, sum. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-112 | `src/compatibility/mod.rs` | Declare direct children: deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-113 | `src/cryptography/digest/mod.rs` | Declare direct children: algorithm, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-114 | `src/cryptography/hashing/mod.rs` | Declare direct children: sha256, streaming, verification. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-115 | `src/cryptography/mod.rs` | Declare direct children: digest, hashing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-116 | `src/encoding/binary/mod.rs` | Declare direct children: base64, hexadecimal. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-117 | `src/encoding/canonical/mod.rs` | Declare direct children: decimal, integer, ordering, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-118 | `src/encoding/mod.rs` | Declare direct children: binary, canonical, structured. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-119 | `src/encoding/structured/mod.rs` | Declare direct children: extraction, presence, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-120 | `src/errors/mod.rs` | Declare direct children: arithmetic, compatibility, conversion, representation, resource, temporal, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-121 | `src/foundation/mod.rs` | Declare direct children: capabilities, invariants, semantics, types. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-122 | `src/monetary/allocation/mod.rs` | Declare direct children: proportional, reconciliation, remainder, weighted. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-123 | `src/monetary/arithmetic/mod.rs` | Declare direct children: addition, comparison, division, multiplication, subtraction. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-124 | `src/monetary/conversion/mod.rs` | Declare direct children: exact, loss_detection, quantized. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-125 | `src/monetary/mod.rs` | Declare direct children: allocation, arithmetic, conversion, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-126 | `src/monetary/representation/mod.rs` | Declare direct children: amount, currency_amount, signed_amount. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-127 | `src/monetary/validation/mod.rs` | Declare direct children: amount, currency_compatibility, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-128 | `src/numeric/approximation/mod.rs` | Declare direct children: error_bounds, finite, interpolation, solvers, tolerance, transcendental. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-129 | `src/numeric/decimal/mod.rs` | Declare direct children: arithmetic, canonical, comparison, parsing, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-130 | `src/numeric/fractions/mod.rs` | Declare direct children: percentage, ratio, rational. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-131 | `src/numeric/integer/mod.rs` | Declare direct children: checked, conversion. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-132 | `src/numeric/mod.rs` | Declare direct children: approximation, decimal, fractions, integer, precision, rounding. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-133 | `src/numeric/precision/mod.rs` | Declare direct children: context, exactness, representability, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-134 | `src/numeric/rounding/mod.rs` | Declare direct children: modes, quantization, residual. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-135 | `src/primitives/identifiers/mod.rs` | Declare direct children: generation, namespace, parsing, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-136 | `src/primitives/mod.rs` | Declare direct children: identifiers, ranges, sequences, values, versions. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-137 | `src/primitives/ranges/mod.rs` | Declare direct children: bounds, intervals. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-138 | `src/primitives/sequences/mod.rs` | Declare direct children: exhaustion, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-139 | `src/primitives/values/mod.rs` | Declare direct children: comparison, presence, typed_value. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-140 | `src/primitives/versions/mod.rs` | Declare direct children: comparison, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-141 | `src/temporal/clocks/mod.rs` | Declare direct children: contract, supplied, system. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-142 | `src/temporal/mod.rs` | Declare direct children: civil_date, clocks, duration, instant, interval, offset, parsing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-143 | `src/validation/mod.rs` | Declare direct children: numeric, presence, range, resource_budget, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-144 | `src/clock.rs` | Preserve existing clock exports pending migration; delegate to qualified Clock (FC-081); distinguish clock failure from epoch. |
| FC-145 | `src/currencies.rs` | Preserve currency helpers as adapters to specialist currency registry; unknown code must not silently acquire denomination. |
| FC-146 | `src/iso_currencies.rs` | Retain ISO catalogue compatibility view; provenance and edition owned by Currency; no second registry. |
| FC-147 | `src/dates.rs` | Legacy date functions delegate to validated temporal/calendar primitives; reject impossible dates and invalid offsets. |
| FC-148 | `src/document_money.rs` | Retain document-money adapter; exact lexical decoding and presence semantics; positive rates; no new FX engine. |
| FC-149 | `src/fx.rs` | Legacy FX facade delegates to qualified currency and market-data providers; Accounting owns rate selection policy. |
| FC-150 | `src/hash.rs` | Legacy digest facade delegates to FC-084–089; preserve historical digest bytes; no Ledger Core chain logic. |
| FC-151 | `src/ids.rs` | Retain service_id compatibility export; qualify namespace and entropy before authoritative use; no distributed uniqueness claim. |
| FC-152 | `src/ledger.rs` | Legacy projection only; migrate exact amounts and explicit movement semantics; never authoritative ledger replay. |
| FC-153 | `src/money.rs` | Preserve Money and MoneyError identity at crate root; one implementation; migrate checked division and allocation under qualified contracts. |
| FC-154 | `src/normal.rs` | Route normal distribution functions to Statistics, option pricing to Valuation, payload extraction to encoding; preserve qualified aliases. |
| FC-155 | `src/numbers.rs` | Legacy float presentation only; route exact rounding to FC-016 and locale presentation to Internationalisation. |
| FC-156 | `src/lib.rs` | Keep forbid(unsafe_code), twelve legacy module paths and Money/MoneyError/service_id exports until consumer migration; no new business policy or secret lookup in Common. |

Acceptance: compile old import paths against migration fixtures; check public type identity, no duplicate algorithms, no reverse dependencies, feature combinations, exact historical replay, explicit loss and error propagation. Proposed signatures and assembly are not compiled. No source changes or dependency admissions. Detailed pass 156/487, including assembly contracts rather than artificial function signatures.


## Batch 127 — Reference foundation interfaces

FC-157–207 individually specified in `assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md`: 51 contracts, cumulative detailed pass 207/487. Fresh currency source evidence; remaining evidence inherited. Proposed signatures and assembly boundaries require compilation and dependency qualification; no status promotion.


## Batch 128 — specialist signature pass
FC-208–267: 60 individual proposals (29 functions, 31 assembly), cumulative 267/487. See `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md`. Fresh numbers.rs evidence confirms legacy float and fixed two-place presentation; no authoritative use. All bindings and compilation pending; baseline 573 provisional edges and 187 incomplete contracts unchanged.


## Batch 129 — specialist signatures
FC-268–308: 41 contracts (23 functions, 18 assembly); cumulative 308/487. See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-SIGNATURE-RECONCILIATION.md`. Fresh ledger.rs evidence confirms lossy parsing and silent defaults. No new edges or readiness promotion; type binding and compilation pending.


## Batch 130 — specialist signatures
FC-309–362: 54 contracts (26 functions, 28 assembly); cumulative 362/487. See `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md`. Prior-turn normal.rs evidence confirms tail cancellation risk and unchecked model inputs. No new edges or readiness promotion; type binding and compilation pending.


## Batch 131 — specialist signatures
FC-363–400: 38 contracts (20 functions, 18 assembly); cumulative 400/487. See `common/rust/crates/common/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md`. Fresh fx.rs evidence confirms missing recorded cutoff and order-dependent ties. No new edges or readiness promotion; type binding and compilation pending.


## Batch 132 — supporting artifact qualification
FC-401–487 individually specified in `assurance/SUPPORTING-ARTIFACT-QUALIFICATION.md` (Common-relative). Cumulative detailed design coverage 487/487; no implementation or test execution. Fresh pinned Common manifest confirms three workspace dependencies. All seven readiness gates remain open; 573 provisional edges unchanged.


## Batch 133 — collective structural qualification
Detailed document path matches 487/487; baseline 573 edges, combined hypothetical 708 edges, blocked nodes 0. See assurance/COLLECTIVE-INTERFACE-DEPENDENCY-QUALIFICATION.md. No new edges or readiness promotion; semantic type binding and compilation remain open.


## Batch 134 — Numerical extension proposals

14 proposed paths individually specified in `assurance/NUMERICAL-EXTENSION-CONTRACT-QUALIFICATION.md` (11 function contracts, 3 assembly contracts). No canonical path collisions detected; no new IDs or edges admitted. Optimisation search-driver ownership remains open. Fresh root module evidence; no compilation or test execution. Canonical register remains 487.


## Batch 135 — Type binding inventory

246 extracted declaration rows, 359 distinct uppercase candidate tokens. All 487 canonical paths and 14 proposed paths reviewed by inventory; unparsed rows explicitly pending. See `assurance/COLLECTIVE-AUTHORITATIVE-TYPE-BINDING.md`. No semantic closure or compilation claimed.


## Batch 136 — Shared error propagation

Indexed 27 extracted error-family tokens with their referencing contracts and proposed ownership; see `assurance/SHARED-ERROR-PROPAGATION-QUALIFICATION.md`. Typed causes, explicit mathematical outcomes, resource exhaustion and compatibility mapping required. No semantic admission or compilation.


## Batch 137 — Precision and resource propagation

Indexed 15 candidate tokens from the lexical type inventory; proposed shared precision, enclosure, quantization and budget rules in `assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md`. 18225 Python reference assertions passed; no Rust execution or readiness promotion.


## Batch 138 — Module visibility and exports

See `assurance/MODULE-VISIBILITY-EXPORT-QUALIFICATION.md` for all 487 file-level dispositions and fourteen pending extensions. Fresh root source verified; preserve legacy exports, selective facade reexports, private implementation defaults and validated construction. No compile or readiness promotion.


## Batch 139 — Candidate dependency admission review

All 135 additional pairs individually screened; see `assurance/CANDIDATE-DEPENDENCY-ADMISSION-REVIEW.md`. No admission pending exact symbol binding, semantic evidence and compilation. Baseline 573 edges unchanged.


## Batch 140 — Prerequisite reassessment

All 312 anchors across 187 consumers retained and routed to later candidate evidence and outstanding acceptance gates in `assurance/COLLECTIVE-PREREQUISITE-CLOSURE-REASSESSMENT.md`. Category-level review only; individual semantic closure not established. No status promotion.


## Batch 141 — Consumer compatibility

Fresh Ledger Core manifest confirms direct Common dependency and lib/cdylib targets; actual imports and ABI remain unverified. Nine cohort-specific stop conditions and recovery requirements recorded in `assurance/CONSUMER-COMPATIBILITY-CUTOVER-QUALIFICATION.md`. Zero cutovers admitted. No changes to Ledger Core, canonical register or dependency status.


## Batch 142 — Collective implementation sequencing

See `assurance/COLLECTIVE-IMPLEMENTATION-SEQUENCING.md` for all 487 paths, 9 baseline waves and 28 hypothetical waves, plus 14 conditional extension sequences. No admission or readiness promotion.


## Batch 143 — Collective readiness reassessment

See `assurance/COLLECTIVE-READINESS-REASSESSMENT.md` for seven open gates, sixteen specialist release blockers and 487 individual inherited dispositions. No production readiness or implementation admission promoted. Archive-only review; no fresh source or Rust tests.


## Batch 144 — Fresh Money audit

See `assurance/MONEY-SOURCE-CORRECTIVE-CONTRACTS.md` for 11 corrective contract groups grounded in the complete pinned Money source, including bounded allocation, strict decoding, checked division and resource policy. No Rust tests or source changes; G2 remains open.


## Batch 145 — Signed allocation

See `assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md` for exact quota algorithm, proof, policy, complexity and 13776 executed Python reference cases. Rust and consumer qualification pending; G2 open.


## Batch 146 — Monetary Wire boundary

See `assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md` for fresh document_money.rs evidence, exact decoding, schema-specific quantisation, canonical encoding proposal and 1210 Python reference assertions plus two negative checks. Wire implementation and historical compatibility remain unverified; G2 open.


## Batch 147 — Undefined arithmetic and fallback elimination

Twelve interface groups reconciled in `assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md`; fresh currencies.rs evidence and inherited source findings separated. Strict failure and optional absence contracts, migration and acceptance vectors proposed. No implementation or readiness promotion.


## Batch 148 — Numerical type binding decisions

Sixteen binding groups and sixteen specialist consumption boundaries documented in `assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md`. Fresh root export evidence. Scale proposed at FC-014; Enclosure preferred; Quantity and Probability assembly ownership blockers explicitly retained. No new IDs, edges, implementation or gate closure.


## Batch 149 — Numerical extension admission decisions

Fourteen existing candidate paths conditionally retained; none admitted. Proposed fifteenth candidate `src/numeric/optimisation/search.rs` owns generic search, distinct from FC-022 root solving, FC-322 IRR and FC-334 regression. See `assurance/NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md`. Canonical register remains 487; no new edges or gate closure. Archive-based evidence only.


## Batch 150 — Shared error and resource contracts

Ten canonical anchors refined in `assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md`; proposed single budget owner FC-102, checked reservations and joins, explicit cancellation and typed causes. Python integer model: 1771 conservation cases and 105 refusal predicate checks passed. No Rust or fresh source verification; no gate closure or new edges.


## Batch 151 — Individual numerical prerequisites

Ten original anchors individually refined in `assurance/INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`; proposed leaf providers FC-001, FC-004, FC-008. All remain open; no graph admission. 2020 rational cases, 6060 assertions passed in independent Python reference model. No fresh source or Rust execution.


## Batch 152 — Identity and temporal prerequisites

Ten additional original anchors assessed in `assurance/INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md`. Cumulative 20/312; no closure or edge admission. 148800 Python date validity comparisons passed; no Rust execution or fresh source.


## Batch 153 — Jurisdiction, classification and standards prerequisites

Seven original anchors individually assessed in `assurance/INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`; cumulative 27/312, all open. 1386 synthetic selection comparisons passed. No fresh source, Rust execution or dependency admission.


## Batch 154 — Internationalisation and commodities

12 original anchors assessed in `assurance/INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`; cumulative 39/312. 20200 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 155 — Contracts, instruments and occurrences

13 original anchors assessed in `assurance/INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`; cumulative 52/312. 2646 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 156 — Remaining instrument and occurrence prerequisites

12 original anchors assessed in `assurance/INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`; cumulative 64/312. 5043 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 157 — Financial mathematics prerequisites

12 original anchors assessed in `assurance/INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`; cumulative 76/312. 14432 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 158 — Statistical prerequisites

8 original anchors assessed in `assurance/INDIVIDUAL-STATISTICAL-PREREQUISITES.md`; cumulative 84/312. 9604 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 159 — Actuarial prerequisites

7 original anchors assessed in `assurance/INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`; cumulative 91/312. 4375 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 160 — Market data prerequisites

10 original anchors assessed in `assurance/INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`; cumulative 101/312. 1920 synthetic reference comparisons passed. No fresh source, Rust execution or dependency admission.


## Batch 161 — Valuation prerequisites

21 original anchors assessed in `assurance/INDIVIDUAL-VALUATION-PREREQUISITES.md`; cumulative 122/312. 3528 reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 162 — Numerical assurance prerequisites

10 original anchors assessed in `assurance/INDIVIDUAL-NUMERICAL-ASSURANCE-PREREQUISITES.md`; cumulative 132/312. 34371 reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 163 — Compatibility, encoding and cryptography

19 original anchors assessed in `assurance/INDIVIDUAL-COMPATIBILITY-ENCODING-CRYPTOGRAPHY-PREREQUISITES.md`; cumulative 151/312. Fresh hash.rs evidence; 2056 Python streaming comparisons passed. No Rust execution or dependency admission.


## Batch 164 — Legacy foundational validation

11 original anchors assessed in `assurance/INDIVIDUAL-LEGACY-FOUNDATIONAL-VALIDATION-PREREQUISITES.md`; cumulative 162/312. 27216 fixed-offset reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 165 — Portable conformance

14 original anchors assessed in `assurance/INDIVIDUAL-PORTABLE-CONFORMANCE-PREREQUISITES.md`; cumulative 176/312. 6050 rational reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 166 — Specialist reference conformance

30 original anchors assessed in `assurance/INDIVIDUAL-SPECIALIST-REFERENCE-CONFORMANCE-PREREQUISITES.md`; cumulative 206/312. 1600 Gregorian reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 167 — Specialist semantic conformance

36 original anchors assessed in `assurance/INDIVIDUAL-SPECIALIST-SEMANTIC-CONFORMANCE-PREREQUISITES.md`; cumulative 242/312. Archive-based; no fresh source, reference calculation, Rust execution or dependency admission.


## Batch 168 — Quantitative specialist conformance

30 original anchors assessed in `assurance/INDIVIDUAL-QUANTITATIVE-SPECIALIST-CONFORMANCE-PREREQUISITES.md`; cumulative 272/312. Archive-based; no fresh source, reference calculation, Rust execution or dependency admission.


## Batch 169 — Final individual prerequisite assessment

40 previously unmatched original rows assessed in `assurance/INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Exact text coverage across individual documents: 312/312; 0 rows occur more than once. Coverage is not semantic closure; all original prerequisites remain open. No fresh source, Rust execution or dependency admission.


## Batch 170 — Collective consistency

See `assurance/COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md` for twelve proposed precedence decisions, implementation entry sequence and evidence record contract. Exact original row coverage 312/312; no closure, dependency admission or source changes. All seven gates remain open.


## Batch 171 — G1 qualification

See `assurance/G1-NUMERICAL-PACKAGE-QUALIFICATION.md`. Fresh pinned Cargo manifest; 15 distinct candidate paths checked against 487 canonical paths. Proposed type and package decisions; G1 remains open. No source changes or dependency admission.


## Batch 172 — G2 qualification

See `assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md`. Fresh pinned money.rs source; ten corrective groups and explicit Rust acceptance requirements. G2 remains open; no Rust execution or source modification.


## Batch 173 — G3 binding routing

See `assurance/G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md`: all 312 original rows linked to unique individual assessment documents; canonical consumer and candidate provider paths checked. All remain open; no actual symbol or dependency admission.


## Batch 174 — G4 specialist qualification

See `assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md`: 16 specialist triplets (48 canonical paths), 96 original prerequisite rows and 48 proposed positive/negative/metamorphic cases. All not run; G4 open. No fresh source inspection or dependency admission.


## Batch 175 — G5 migration qualification

See `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md`. Fresh pinned Common lib.rs confirms twelve public modules, three reexported symbols and seven root functions. Nine inherited consumer cohorts remain unqualified. Preserve Money identity, historical bytes and legacy adapters until approved cutover. No source changes, Rust execution, dependency admission or gate closure.


## Batch 176 — G6 operational assurance

See `common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md`. Ten existing contracts qualified for proposed Rust acceptance; fresh pinned hash.rs confirms full input copying and unchecked bit length. Reuse FC-102 and RFM-01–08. No execution, dependency admission or gate closure.


## Batch 177 — G7 handover
See `common/rust/crates/common/assurance/G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md` for the digest-bound six-gate evidence index, rejection criteria and implementation handover. All seven gates remain open. Independent review and explicit implementation authorisation are outstanding. No source or dependency admission; 487 canonical paths and 312 assessed prerequisites retain prior status.


## Batch 178 — Implementation work-package routing

See `common/rust/crates/common/assurance/FILE-LEVEL-IMPLEMENTATION-WORK-PACKAGES.md`. All 487 canonical identifier/path pairs match the inherited schedule; each work item retains its original acceptance counterexample. Twelve inherited conflict decisions remain proposed; no supersession or approval inferred. Nine baseline waves and 28 hypothetical waves remain provisional. No fresh source or Rust execution; all gates open.


## Batch 179 — Numerical and monetary work-package enrichment

See `common/rust/crates/common/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` for FC-001–041: individual implementation changes, inherited signatures, canonical acceptance and dependency routing. All proposed; no fresh source or Rust execution, no admission or gate closure.


## Batch 180 — Shared foundational work-package enrichment

See `common/rust/crates/common/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` for FC-042–103: individual implementation changes, inherited signatures, canonical acceptance and dependency routing. All proposed; no fresh source or Rust execution, no admission or gate closure.


## Batch 181 — Compatibility and assembly enrichment

See `common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` for FC-104–156: 7 adapters, 33 assembly contracts and 13 legacy/root contracts. Direct children checked against canonical paths. Cumulative 156/487 enriched; no fresh source, Rust execution or admission.


## Batch 182 — Reference foundation enrichment

See `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` for FC-157–207, 51 contracts (25 assembly, 26 functional). Cumulative 207/487 enriched. No fresh source or Rust execution; all admissions pending.


## Batch 183 — Classification, standards, locale and commodities enrichment

See `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` for FC-208–267, 60 contracts (31 assembly, 29 functional). Cumulative 267/487 enriched. No fresh source or Rust execution; all admissions pending.


## Batch 184 — Contracts, financial instruments and economic events enrichment

See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` for FC-268–308, 41 contracts (18 assembly, 23 functional). Cumulative 308/487 enriched. Pinned ledger.rs inspected; no Rust execution; all admissions pending.


## Batch 185 — Financial mathematics, statistics and actuarial enrichment

See `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` for FC-309–362, 54 contracts (28 assembly, 26 functional). Cumulative 362/487 enriched. Pinned normal.rs inspected; no Rust execution; all admissions pending.


## Batch 186 — Market Data and Valuation enrichment

See `common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` for FC-363–400, 38 contracts (18 assembly, 20 functional). Cumulative 400/487 enriched. Pinned fx.rs inspected; no Rust execution; all admissions pending.


## Batch 187 — Supporting artifact enrichment

See `common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` for FC-401–487, 87 contracts. Cumulative planned enrichment 487/487; actual execution and admission pending. Nested Rust test files require explicit harness registration and discovery evidence. No fresh repository retrieval or Rust execution.


## Batch 188 — Conditional extension work packages

See `common/rust/crates/common/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md` for 15 individually prepared conditional paths. 487 canonical packages remain unchanged in scope; 502 combined paths are proposed, not admitted. No fresh source or Rust execution; all seven gates remain open.


## Batch 189 — Collective implementation handover

See `common/rust/crates/common/assurance/COLLECTIVE-IMPLEMENTATION-HANDOVER.md` for digest-bound index of nine canonical enrichment documents and one conditional extension document, exact 487 canonical identifier/path matches and 15 disjoint candidate paths. Structural verification only; no fresh repository retrieval, Rust execution or admission.


## Batch 190 — Repository baseline

See `common/rust/crates/common/assurance/REPOSITORY-BASELINE-IMPLEMENTATION-ENTRY.md`. Refreshed HEAD 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; Common manifest and root blobs unchanged from prior pinned baseline. Complete tree, resolved graph, consumer inventory and Rust baseline execution remain outstanding. No admission or source edits.


## Batch 191 — Tree reconciliation

See `assurance/COMPLETE-REPOSITORY-TREE-RECONCILIATION.md` under Common. Complete pinned tree: 32 files, 18 directories; 16/487 canonical paths present, 471 absent; 16 additional existing specialist design documents preserved by proposed policy. All 15 numerical candidates absent and conditional. Tree evidence supersedes Batch 190 path-presence uncertainty, not source or readiness qualification. No source edits or gate closure.


## Batch 192 — Static workspace baseline

See `common/rust/crates/common/assurance/WORKSPACE-LOCKFILE-CONSUMER-BASELINE.md` for fresh pinned manifest and lockfile evidence, 452 package records and 63 direct lockfile reverse references. FC-402 and G1/G3/G5 remain open pending resolved Cargo metadata, consumer manifests/imports and executed Rust verification. No dependency admission or source change.


## Batch 193 — consumer manifest qualification

19 of 63 lockfile consumer records matched to retrieved manifests; 44 remain. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-01.md` for pinned blobs, proposed migration reviews and acceptance evidence. Source imports, Cargo resolution and Rust execution remain pending. No admission.


## Batch 194 - business consumer manifests

Eight additional pinned manifests inspected; cumulative 27/63, 36 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-02.md` for individual evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 195 - business consumer manifests

Eight additional pinned manifests inspected; cumulative 35/63, 28 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-03.md` for blob evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 196 - business consumer manifests

Seven additional pinned manifests inspected; cumulative 42/63, 21 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-04.md` for blob evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 197 — Platform consumer manifests

Seven additional pinned manifests inspected and matched to lockfile identities; cumulative 49/63, 14 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-05.md` for individual blob evidence, ownership and acceptance specifications. No source import qualification, Cargo execution, migration or gate closure.


## Batch 198 — additional consumer qualification

Seven manifests matched to lockfile package identities; cumulative 56/63. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-06.md`. Documents and Automation Hands paths corrected using workspace evidence; Common alias `common` must be included in import inventory. Source and runtime qualification remain open.


## Batch 199 — final consumer manifests

Seven remaining consumer manifests inspected at pinned commit; see `common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-07.md`. Financial Integrity uses a development dependency; API, Sync and Worker use alias `common`. Source imports, Cargo resolution and migration remain open. No gate closure.


## Batch 200 - Collective consumer identity reconciliation

All 63 archived manifest records match the lockfile identity register exactly once after heading normalization. Three fresh crate roots inspected; no explicit Common token matches in those roots. Source-level qualification remains open. See assurance/COLLECTIVE-CONSUMER-IDENTITY-SOURCE-INVENTORY.md. No gate closed.


## Batch 201 — Ledger Core consumer source qualification

Four pinned module files inspected; observed Common interfaces and proposed regression requirements are recorded in `assurance/LEDGER-CORE-COMMON-SOURCE-QUALIFICATION.md`. Preserve Money identity, legacy rounding/date/identifier compatibility and kernel hash-chain ownership. No source changes, executed Rust evidence or gate closure.


## Batch 202 - Ledger Services source qualification

Five declared modules retrieved at pinned commit. Money references in three modules; generic SHA-256 in integrity. Control account variance fallback at line 226 requires strict error qualification. See assurance/LEDGER-SERVICES-COMMON-SOURCE-QUALIFICATION.md. No gate closed.


## Batch 203 — Accounting source qualification I

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`. Receivables lines 340–341 convert parse errors to zero during sorting; qualify payable fallbacks separately. Preserve Money, date and currency interfaces. Bad-debt import scope remains unverified. Cumulative source files retrieved since Batch 200: 20. All gates remain open; no source changes or Rust execution.


## Batch 204 — Accounting source qualification II

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`. Cash flow lines 22 and 151 convert JSON through f64; departments line 273 defaults invalid percentages to zero. Qualify schedule padding separately. Preserve Money and currency interfaces. Cumulative source files retrieved since Batch 200: 28. All gates remain open; no source changes or Rust execution.


## Batch 205 — Accounting source qualification III

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`. FX balances lines 328 and 331 substitute zero on read errors; FX revaluation line 42 delegates difference to Common. Expenses and Find reference scopes remain unverified. Preserve Money and currency interfaces. Cumulative source files retrieved since Batch 200: 36. All gates remain open; no source changes or Rust execution.


## Batch 206 — Accounting source qualification IV

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`. Measures lines 344 and 350 substitute zero on parse errors; periods line 22 publicly re-exports month_of. Preserve Money and date interfaces. Cumulative source files retrieved since Batch 200: 44; Accounting modules 32/43. All gates remain open; no source changes or Rust execution.


## Batch 207 — Accounting consumer reconciliation under Common design freeze

See `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`. Eight additional pinned modules; 40/43 Accounting modules, 52 cumulative consumer source files. All existing Common and Ledger Core documents preserved byte-for-byte. Consumer adaptations only; provider gaps require separate approval. No gates closed.


## Batch 208 — Accounting module inventory complete under design freeze

See `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-06.md`. Three additional pinned files; 43/43 declared modules matched exactly once across six documents, 55 cumulative consumer source files. Existing Common and Ledger Core documents unchanged. Collective semantic reconciliation and executable verification pending. No gates closed.


## Batch 209
43 unique Accounting module records consolidated in `common/rust/crates/common/assurance/ACCOUNTING-COLLECTIVE-CONSUMER-RECONCILIATION.md`. Routes: {'E': 22, 'A': 5, 'C': 4, 'B': 8, 'D': 4}. Existing Common and Ledger Core documents preserved byte-for-byte. Archive-based review; all implementation and readiness gates remain open.


## Batch 210
43 Accounting records bound to existing Common design targets in `common/rust/crates/common/assurance/ACCOUNTING-AUTHORITATIVE-COMMON-CONTRACT-BINDING.md`; five provider files freshly inspected. All existing Common and Ledger Core documents preserved. No admission or Rust execution.


## Batch 211 — Accounting corrective specifications

See `common/rust/crates/common/assurance/ACCOUNTING-CONSUMER-CORRECTIVE-SPECIFICATIONS.md` for five fresh contextual source assessments and proposed Rust acceptance criteria. Common and Ledger Core documents preserved; no implementation or gate closure.


## Batch 212 — independent Accounting scope
Accounting reconciliation is separated from Common. See `accounting/rust/crates/domains/accounting/assurance/INDEPENDENT-RECONCILIATION-BOUNDARY.md`. All previous architecture documents preserved; no fresh source or execution evidence.


## Batch 213 — Common-only implementation entry checkpoint
See `common/rust/crates/common/assurance/COMMON-ONLY-IMPLEMENTATION-ENTRY-CHECKPOINT.md`. Two pinned provider files freshly inspected; six entry checkpoints open. Accounting independent; no architectural redesign or source edits.


## Batch 214 — Common numerical implementation prerequisites
See `common/rust/crates/common/assurance/COMMON-NUMERICAL-IMPLEMENTATION-PREREQUISITE-QUALIFICATION.md`. Three pinned source files inspected; existing numerical contracts preserved; no gate closure.


## Batch 215 — Common temporal and currency qualification
See `common/rust/crates/common/assurance/COMMON-TEMPORAL-CURRENCY-REFERENCE-QUALIFICATION.md`. Five pinned source files inspected; existing contracts preserved; no gate closure.


## Batch 216 — Common identity, hash, FX and legacy projection qualification
See `common/rust/crates/common/assurance/COMMON-IDENTITY-HASH-FX-LEGACY-PROJECTION-QUALIFICATION.md`. Four pinned source files inspected; existing contracts preserved; no gate closure.


## Batch 217 — Collective foundational implementation qualification
See `common/rust/crates/common/assurance/COMMON-COLLECTIVE-FOUNDATIONAL-IMPLEMENTATION-QUALIFICATION.md`. Consolidates 13 source providers and manifest from Batches 213–216; no new graph edges or gate closure.


## Batch 218 — Collective specialist implementation entry
See `common/rust/crates/common/assurance/COMMON-COLLECTIVE-SPECIALIST-IMPLEMENTATION-ENTRY.md`. All 16 specialist triplets FC-440–487 reconciled against existing G4 evidence. No new architecture or gate closure.


## Batch 219 — Specialist prerequisite routing qualification
See `common/rust/crates/common/assurance/COMMON-SPECIALIST-PREREQUISITE-ROUTING-QUALIFICATION.md`. 16 specialist triplets mapped to 126 existing G3 route rows and sequencing evidence. Archive-only; no new edges, source edits, execution or gate closure.


## Batch 220 — Specialist provider interface evidence qualification
See `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-INTERFACE-EVIDENCE-QUALIFICATION.md`. Sixteen pinned candidate root paths queried; all returned file_missing. Existing route and triplet bindings preserved; actual symbol discovery and admission remain open. No source edits or execution.


## Batch 221 — Specialist provider discovery
See `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-DISCOVERY-QUALIFICATION.md`. Complete pinned Common tree and two files inspected; 16 design-only specialist directories and 13 source files identified. Candidate mappings only; no admission or gate closure.


## Batch 222 — Specialist provider symbol qualification, tranche 1
See `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-01.md`. Four complete pinned provider files inspected; legacy compatibility and admission conditions recorded. Consumer call sites and remaining symbols open. No architecture change, source edits, execution or gate closure.


## Batch 223 — Specialist provider symbol qualification, tranche 2
See `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-02.md`. Three complete pinned provider files inspected; nine public symbols assessed. Numerical, digest and legacy projection qualification recorded; no architecture change, source edits, execution or gate closure.


## Batch 224 — Specialist provider symbol qualification, tranche 3
See `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-03.md`. Two complete pinned source files, fourteen public symbols assessed; existing Batch 215 evidence refined. Nine of thirteen providers assessed in current tranches. No architecture change, source edits, execution or gate closure.


## Batch 225 — Specialist provider symbol qualification, tranche 4
See `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-04.md`. Two complete pinned source files; 22 public symbols/types/constants assessed. Eleven of thirteen providers assessed in current tranches. Existing contracts refined; no source edits, new dependency edges, execution or gate closure.


## Batch 226 — Exact Money and public interface qualification
See `common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-05.md`. Two complete pinned source files inspected; current provider inspection 13/13. Allocation termination and conservation, division and wire semantics qualified by static review. Consumer evidence and executable assurance open. No architecture change, source edits, new edges or gate closure.


## Batch 227 — Collective Common provider consolidation
See `common/rust/crates/common/assurance/COMMON-COLLECTIVE-PROVIDER-CONSOLIDATION.md`. Nine proposed corrective work packages, sixteen specialist traceability rows. Archive-only synthesis; no new edges, source edits or gate closure. Consumer call-site qualification next.


## Batch 228 - Consumer call-site qualification
See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-01.md`. One verified Costing consumer; workspace search incomplete. No source changes or admission.


## Batch 229 — Store decoding and Costing compatibility
See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-02.md`. Full Store amounts source and remaining Costing test source inspected at pinned commit. WP01/WP02 compatibility obligations; no new edges or gate closure.


## Batch 230 — Costing division and field policy
See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-03.md`. Seven search matches, two partial source inspections; no gate closure.


## Batch 231 — CVP persistence and exact field migration
See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-04.md`. Absorption inspection completed; CVP production routes inspected, test tail pending; no gate closure.


## Batch 232 — Cost calculations and overhead absorption
See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-05.md`. Two additional consumer source ranges inspected; both tails pending; no gate closure.


## Batch 233 — Aggregation and dimensional consistency
See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-06.md`. Two source files completed across B232–233; legacy tests inspected but not executed; no gate closure.


## Batch 234 — Price reduction and statement consumers
See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-07.md`. Two source prefixes inspected; remaining tails pending; tests not executed; no gate closure.


## Batch 235 — Costing monetary consumer consolidation
See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-08.md`. All seven Costing division candidates have complete source coverage; Store reader production inspected, test tail pending. No gate closure or source edits.


## Batch 236 — Cross-consumer decoder qualification

See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-09.md`. Store read.rs source coverage completed; amounts.rs reread. Checked integer and exact decimal migration specified, not implemented. Common frozen; Accounting independent; Ledger Core unchanged. No new edges or gate closures.


## Batch 237 — Non-Accounting consumer discovery

See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-10.md`. Three complete scoped searches; four Invoicing candidates, no source bodies read. Proposed migration sequence only; no new edges, source edits or gate closures.


## Batch 238 - Invoicing monetary interface qualification

Fresh pinned source prefixes of billing.rs and discounts.rs inspected; both tails pending. Added COMMON-CONSUMER-CALL-SITE-QUALIFICATION-11.md with checked decoding, plan pricing, calendar and discount eligibility acceptance specifications. Design only; canonical contracts and routes unchanged; no tests or admission.


## Batch 239 — Billing completion and discount ordering qualification

See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-12.md`. Billing complete; discounts through character 18000. Design only; no new edges or gate closures.


## Batch 240 — Invoicing consumer qualification
Completed discounts source inspection and began invoices.rs qualification. See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-13.md`. Design only; no tests executed or gates closed.


## Batch 241 — Invoice creation and update integrity

See `common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-14.md`. Pinned source inspection through character 18000 of invoices.rs; no source changes or admission.


## Batch 242 — Consumer-independent Common assurance

See `common/rust/crates/common/assurance/COMMON-CONSUMER-INDEPENDENCE-CONTRACT.md`. Owner-directed scope refinement separates independent Common readiness from consumer migration and legacy retirement. Existing gate evidence preserved; all gates open. No new edges, source edits or execution.


## Batch 243 — Common design freeze qualification

See `common/rust/crates/common/assurance/COMMON-DESIGN-FREEZE-QUALIFICATION.md`. Fresh complete manifest and facade inspection; legacy compatibility isolated in design, freeze checklist established. No final freeze or gate closure.


## Batch 244 — Foundational specialist freeze review

See `common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-01.md`. Partial archive-based review of Currency, Units, Calendar and Jurisdiction; proposed consumer-independent boundaries, original design retrieval and FX ownership remain open. No source changes, new edges or gate closure.


## Batch 245 — reference and observation specialist freeze review

See `common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-02.md`. Preliminary coverage 8/16; no final freeze or implementation admission. Canonical registers and dependency graph unchanged.


## Batch 246 — mathematical and measurement specialist freeze review

See `common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-03.md`. Preliminary review 12/16; original designs and final dispositions pending. No new edges, source changes or gate closures.


## Batch 247 — final four specialist preliminary freeze reviews

See `common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-04.md`. Economic Events, Contracts, Statistics and Internationalisation reviewed against retained specifications. Preliminary coverage 16/16; final freeze pending original recovery and collective dispositions. No source changes, new edges or gate closure.


## Batch 248 — Original design discovery

See `common/rust/crates/common/assurance/COMMON-ORIGINAL-DESIGN-RECOVERY-INDEX.md`. All 17 original Markdown paths located at pinned commit; content recovery and semantic comparison pending. No canonical contract or graph changes.


## B249–B250 — Original master recovery
See `common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-01.md`. Source characters 1–18000/77963 inspected; next 18001. Freeze pending; no graph or implementation admission changes.


## Batch 251 — original master recovery 02

common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-02.md

Pinned original characters 18001–27000 inspected; foundational invariants, Money precision, parsing, rounding, allocation and checked integer requirements retained. No new dependency edges or gate closures. Next offset 27001.


### Batch 252 — Original master recovery 03

Repository-backed partial review at offset 27001 through next offset 36001. See `common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-03.md` for precision, identifiers, sequences, temporal and hashing dispositions. No implementation admission or graph changes.


## Batch 253 — original master recovery 04

See `common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-04.md`. Repository evidence offsets 36001–45000; next 45001. Canonical encoding, accumulation, errors and initial specialist boundaries reconciled provisionally. No implementation admission.


## Batch 254 — Original Common master recovery 05

Repository offsets 45001–54000 inspected; collective specialist boundaries and conceptual prerequisites recorded in `common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-05.md`. No new dependency admission, implementation or freeze approval. Next offset 54001.


## Batch 255 — original Common master recovery 06

common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-06.md records repository offsets 54001–63000: integration boundaries, packaging, concurrency, scalability, resource budgets, offline sovereignty, resilience and partial compatibility. Proposed single-package baseline remains unapproved. No canonical contracts, routes or implementation gates changed. Resume at 63001.


## Batch 256: Original Common master inspection complete

See `common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-07.md`. All 77,963 reported characters inspected; specialist recovery and freeze approval pending. No implementation admission or canonical contract changes.


### B257 — Currency original specialist recovery
Inspected characters 1–15000/63400 at pinned commit; see `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-01.md`. Semantic digest only. Next offset 15001. No new dependency edges or implementation admission.


### B258 - Currency original recovery 02
Inspected characters 15001-30000 of 63400 at pinned blob. Directory responsibilities, identity, coverage, immutable definitions and overlap dispositions recorded in `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-02.md`. No new edges or implementation admission. Next offset 30001.


### B259 — Currency original recovery
Inspected characters 30001–45000/63400; precision, history, redenomination, registry, integrity and offline update requirements recorded in `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-03.md`. Proposed dispositions only; all seven implementation gates remain open.


### Batch 260 — Currency original recovery 04

See `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-04.md`. Original specialist inspected through character 60000/63400. Package-direction conflict identified; internal specialist proposed, no new edges admitted.

## Batch 261
Currency original inspection complete (63400/63400); final acceptance checklist retained. Units original inspection started (9000/98095). See assurance/CURRENCY-ORIGINAL-RECOVERY-05.md and assurance/UNITS-ORIGINAL-RECOVERY-01.md under common/rust/crates/common/. No canonical contract changes or new dependency edges; all implementation gates remain open.

### Batch 262 — Units original recovery 02
See `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-02.md`. Source characters 9001–24000 inspected; proposed ownership only, no new edges or implementation admission.


## Batch 263 — Units original recovery 03
Inspected 24001–39000 of 98095 characters at pinned commit. See common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-03.md for directory reconciliation and consumer-independent compatibility disposition. Next offset 39001. No implementation admission.


## Batch 264 — Units original recovery 04
Inspected 39001–54000 of 98095 characters at pinned commit. See `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-04.md`. Canonical identities, dimensional algebra, exact quantities, conversion semantics, packaging and standards recovered. No implementation admission or dependency changes. Next offset 54001.


## Batch 265
Units original recovery 05: characters 54001-69000 of 98095 inspected; measurement semantics, uncertainty, registry and conversion contracts. See common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-05.md. Proposed orthogonal exactness/context/rounding/uncertainty semantics pending approval. No canonical contract or dependency changes. Next offset 69001.


## Batch 266 — Units original recovery 06

See `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-06.md`. Source inspected through character 84000/98095; security, updates, resource budgets, typed errors and migration boundaries reconciled as proposals. No canonical contract or dependency changes. Next offset 84001.


## Batch 267
Units original inspection complete (98095 characters, 52 sections). See UNITS-ORIGINAL-RECOVERY-07.md for invariants, verification, acceptance and ownership reconciliation. No implementation admission. Next: Calendar.


## B268 — Calendar original recovery 01

Inspected characters 1–15000 of 104705 at pinned commit; historical temporal defects and proposed root/Calendar ownership recorded in `CALENDAR-ORIGINAL-RECOVERY-01.md`. Next offset 15001. No implementation admission or consumer dependency.


### B269 - Calendar original recovery 02
Inspected characters 15001-30000/104705 at pinned commit; recovered ownership, 27 calendar categories, 17 temporal concepts and proposed directories through business_days. See common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-02.md. Root/Calendar ownership candidates remain unapproved; no new dependency edges or implementation admission. Next offset 30001.


## B270 — Calendar original recovery 03

common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-03.md records characters 30001–45000, conventions, fiscal, recurrence, schedules, remaining architecture and candidate temporal interfaces. Proposed consolidation only; no implementation or dependency admission. Next offset 45001.


## Batch 271 — Calendar original recovery 04
Source range 45001–60000 of 104705; next 60001. See `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-04.md`. Consumer-independent design reconciliation only; no implementation admission or dependency changes.


## B272 — Calendar original recovery 05
Reviewed characters 60001–75000/104705. See `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-05.md`. Consumer-independent interval, recurrence, schedule, historical and interoperability requirements retained. No implementation admission. Next offset 75001.

## Batch 273 — Calendar recovery 06
See `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-06.md`. Original inspection 90000/104705; next offset 90001. Consumer-independent registry, governance, security and migration dispositions proposed; no implementation admission.

## Batch 274 — Calendar original recovery complete

See `common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-07.md`. All 104705 characters and 63 sections inspected; 37 original criteria preserved with proposed 29 independent / 8 external classification. No freeze or implementation admission. Next Jurisdiction.


## B275 — Jurisdiction original recovery 01
Inspected characters 1–15000 of 103860 at pinned commit; see `common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-01.md`. Historical findings preserved as external migration evidence. Consumer independence maintained; no new dependency edges or implementation admission. Next offset 15001.


## B276 — Jurisdiction original recovery 02

Inspected characters 15001–30000/103860 at pinned commit; ownership, geographic coverage and partial source hierarchy recovered. See `common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-02.md`. Proposed generic classification reuse and relationship-specific constraints; no new dependency admission or implementation changes. Next offset 30001.


### B277 — Jurisdiction recovery 03
See `common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-03.md`. Source 30001–45000; next 45001. Semantic recovery only; no implementation admission.

## B278 - Jurisdiction original recovery 04
Source characters 45001–60000 inspected. See common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-04.md. Next offset 60001. No implementation admission.


## B279 — Jurisdiction original recovery 05
Recovered characters 60001–75000: context, resolver, recognition, bitemporal history, treaties, spatial evidence and external boundaries. See `common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-05.md`. Next offset 75001. No new edges or implementation admission.


### B280 — Jurisdiction recovery 06
Recovered characters 75001–90000/103860: registry, updates, security, scalability, errors and migration. See assurance/JURISDICTION-ORIGINAL-RECOVERY-06.md. Next offset 90001. No new edges or implementation admission.

## B282 - ZIP-first Jurisdiction consolidation
B281 final confirmation restored; authoritative design candidate assembled from existing evidence and FC-193-207,452-454. No new edges or implementation admission. Full file mapping, exact type binding and approval remain open. Accounting and Ledger Core unchanged.

## B283 — Jurisdiction feature allocation
Updated authoritative Jurisdiction candidate in place with proposed feature ownership, semantic signatures, precedence, validation algorithms and negative vectors. Reused B282 evidence; no new repository scan, file admission or dependency edge. Shared bindings, detailed file contracts, dataset rights and freeze remain open.

## B284 — Jurisdiction file contracts and type binding
Consolidated seven leaf and eight facade specifications in authoritative Jurisdiction design; WorkBudget naming reconciled with FC-102; existing PB-036–038 remain open. No new paths or dependency edges admitted. Exact exports, encoding, dataset rights, exhaustive original feature disposition and approval remain pending.

## Batch 285
Jurisdiction authoritative design refined with candidate facade allowlists, semantic representation, external Wire boundary and reference-data artifact requirements. No new routes or admissions; provider qualification, dataset rights and freeze remain open.

## B286 — Jurisdiction feature disposition
Updated authoritative Jurisdiction design directly with 41 recovered source-tree group rows, canonical ownership disposition, omitted relationship identity and definition field preservation, and existing provider qualification handoff. No new files or edges; original recovery digests are evidence, not verbatim completeness proof. Freeze and dataset rights remain open.


## B287 — Jurisdiction collective alignment
Updated authoritative Jurisdiction design directly; retained seven canonical signatures, reconciled snapshot/cutoff/budget terminology and corrected PB route semantics. Specialist candidate moves to collective review with explicit unresolved provider, schema and approval decisions. No new edges or admissions. Next Classification, ZIP-first.

## Batch 288 - Classification consolidation
Authoritative candidate classification/CLASSIFICATION-DESIGN.md consolidates FC-208-222 and existing semantic contracts; repository confirmation 16001-31000 identifies additional feature families and unresolved search/rules ownership. No new dependency edges or implementation admissions. Original confirmation and collective freeze pending.


## B289 — Classification semantic gap closure
Updated authoritative Classification design in place: assignment/facet semantics, rule and search boundaries, hierarchy/rollup and crosswalk algorithms, twelve verification vectors. No new edges or admissions. Original confirmation remains partial; collective provider decisions pending.


### B290 — Classification acceptance closure
Consolidated original 36 acceptance criteria, 25 verification suites, 16 measurable targets and 21 file specification headings directly into Classification design. Targeted repository confirmation 85001–98909; middle range remains unconfirmed. No new edges or implementation admission.


### B291 — Classification targeted feature confirmation
Updated authoritative Classification design with repository-confirmed discovery, lifecycle, registry, interoperability, identity, data and benchmark obligations (31001–46000). Existing contracts retained; remaining confirmation 46001–85000. No implementation admission.


## B292 — Classification semantic gap closure
Targeted confirmation 46001–61000 at pinned commit; consolidated resolution outcomes, assignment methods, relationship semantics, crosswalk evidence, exact weights, temporal metadata and localization in authoritative Classification design. Remaining 61001–85000. Existing contracts and gates preserved; no implementation admission.


## B293 — Classification collective handoff
Confirmed remaining source range 61001–85000; consolidated registry layers, source inventory, offline/update contracts, boundaries, resource/threat obligations, 43 error meanings and migration/verification requirements directly in Classification design. Existing contracts retained. Collective qualification and freeze pending; next Standards. No implementation admission.

## Batch 294
Standards authoritative candidate consolidates FC-223-237 and existing adoption, edition, policy evidence and registry contracts. Original feature confirmation partial; no new edges or implementation admissions. Accounting and Ledger Core unchanged.

## B295 — Standards targeted confirmation
Updated authoritative Standards design with original feature dispositions for source range 14001–29000; existing FC-223–237 retained, no new edges or admissions. Remaining confirmation starts 29001.


### B296
Standards profile, capability, registry and data feature disposition consolidated directly into STANDARDS-DESIGN.md; source confirmation 29001–44000. No new admissions; all gates remain open.


### B297 — Standards targeted confirmation
Updated authoritative Standards design with identity, normative references, structural locators, amendments, bitemporal applicability and adoption requirements from pinned source range 44001–59000. No new admissions; all gates remain open.


### B298 Standards remaining feature reconciliation
 pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed. Visible source ranges 59001–89000 and 104001–114009, plus visible latter portion of 89001–104000. Earlier multi-read output truncated part of 89001–104000; recover that portion before declaring complete source confirmation. Existing FCs and approved interfaces prevail.
Consolidated capability states, precedence, mapping, licensing, provenance, offline updates, impact analysis, original verification and acceptance obligations into authoritative Standards design. No new contracts or edges. Source gap and collective freeze remain open.


## B299 — Standards confirmation closure
Recovered source range 89001–104000 at pinned commit; consolidated 50 error meanings, 14 security threats, resource constraints and legacy catalogue ownership into authoritative Standards design. No new FCs, paths or edges; Accounting and Ledger Core unchanged. Standards handed to collective review, not frozen. Next Commodities.

## Batch 300 — Commodities authoritative consolidation

Consolidated retained FC-253–267 signatures, work packages, prerequisites, original closure and contextual measurement evidence into `common/rust/crates/common/commodities/COMMODITIES-DESIGN.md`. Original source confirmation remains pending. No new canonical contracts, dependency edges, Rust files or gate promotions. Accounting and Ledger Core unchanged.

## Batch 301 — Commodities source confirmation
Original characters 1–15000 confirmed; institutional scope, eleven families, migration evidence and eight proposed vectors incorporated. No new contracts or edges. Remaining confirmation pending.

Batch 302: Commodities source characters 15001-30000 confirmed; specialist material coverage, attributes and physical/instrument boundaries incorporated in authoritative design. Existing FCs and edges unchanged; collective qualification pending.


## B303 — Commodities recovery and confirmation
Recovered interrupted B303 findings and confirmed original range 45001–60000; consolidated directly in common/rust/crates/common/commodities/COMMODITIES-DESIGN.md. Existing contracts and gates unchanged. Next source offset 60001. No implementation admission.


### B304 - Commodities confirmation
Original source characters 60001-75000 reconciled in authoritative COMMODITIES-DESIGN.md: equivalence, origin, certification, commercial references, consumer-independent migration evidence and 16 proposed regression obligations. No new canonical contracts or edges. Next offset 75001.


### B305 - Commodities historical, registry, security and error confirmation
Source 75001-90000 reconciled; next 90001. No new contracts or edges.


### B306 — Commodities source confirmation complete
All 101925 characters inspected; final 13 invariants, 21 suites, five coverage and nine zero targets, 37 acceptance criteria and 16 documentation headings consolidated in authoritative Commodities design. No new canonical contracts, edges or implementation admission. Collective qualification, licensing, physical placement and independent freeze pending. Contracts next.


## Batch 307 — Contracts authoritative consolidation initiated

Created common/rust/crates/common/contracts/CONTRACTS-DESIGN.md from existing archive evidence. FC-268–279: seven functional contracts and five facades, inherited signatures and routes unchanged. Consumer independence preserved; original source confirmation pending. No new FC, graph edges, Rust implementation or admission. All previous entries retained except master and regenerated manifest.


### B308 — Contracts source confirmation
Original blob 295e61934bf3f6b7f895f89fda4acac56a06d970, characters 1–15000/125993. Institutional semantics, sixteen objectives, historical migration findings and twelve proposed regression obligations consolidated in authoritative Contracts design. Existing canonical contracts and all gates retained. Next offset 15001.


### B309 — Contracts feature confirmation
Original source 15001–30000 inspected; 26 logical groups and eight family groups mapped to existing FC268–279. Sixteen proposed regression obligations. No new canonical files, edges, consumer registrations or implementation admission. Next offset 30001.


### B310 — Contracts
Confirmed original characters 30001–45000; consolidated 16 additional families (24 total), lifecycle, relationships, execution, evidence, registry and interoperability semantics into authoritative Contracts design. Existing FC268–279 unchanged; 16 proposed regression obligations, not executed. Next offset 45001. No new edges or implementation admission.


## B311 — Contracts canonical model confirmation
Source confirmed through 60000/125993 characters. Consolidated identity, party/formation, terms, obligations, pricing, schedules, logical data and verification inventory in authoritative CONTRACTS-DESIGN.md. Sixteen proposed regression obligations, no executed Rust tests. Existing contracts, routes and gates preserved; next offset 60001.


### B312 — Contracts detailed semantics
Confirmed original characters 60001–75000/125993 (59.53%). Consolidated seven condition outcomes, covenant and performance semantics, guarantees and exposure, family profiles and 18 proposed regression obligations directly in authoritative Contracts design. No new contracts or edges; all admission gates remain open. Next source offset 75001.


### B313 — Contracts source confirmation
Confirmed original characters 75001–90000/125993 (sections 38–56, partial 57). Consolidated lifecycle, transfers, historical reconstruction, evidence, declarative registry and evaluation into authoritative CONTRACTS-DESIGN.md; 22 proposed regression obligations. No new canonical contracts, dependency edges, implementation admission, Accounting or Ledger Core changes. Next offset 90001.


### B314 — Contracts source confirmation
Recovered original characters 90001–105000 of 125993 (83.34%). Consolidated standards, offline/federation, security/privacy, resilience, generic diagnostics, 44 error meanings and 18 proposed regression obligations directly in authoritative Contracts design. No canonical contract or graph changes. Next offset 105001.


## B315 — Contracts handoff
Complete original source confirmation (125993 characters, 83 sections). Consolidated final migration boundaries, 16 invariants, 23 regression obligations, 12 verification suites, seven verification levels, CT01–60, 20 acceptance targets, 24 file specification headings and 40 D4 obligations into authoritative Contracts design. Ready for collective review only. No new contracts or edges; no implementation admission; Accounting and Ledger Core unchanged. Next Economic Events.


## Batch 316 - Economic Events consolidation

Created authoritative design candidate at common/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md from existing archive evidence. FC-294-308 and existing signature candidates retained, no new edges or admissions. Original feature confirmation pending. Accounting and Ledger Core unchanged.


## B317 — Economic Events original feature confirmation
Confirmed characters 1–15000 of 112942; preserved occurrence taxonomy, nineteen objectives, historical migration evidence and twelve proposed regression obligations. No new contracts or edges. Next offset 15001.


### B318 — Economic Events taxonomy confirmation
Pinned original characters 15001–30000 reconciled into authoritative Economic Events design. Preserved 29 event families, 13 effect categories, eight structural groups, 13 non-duplication exclusions and 18 proposed regression obligations. Existing canonical contracts and graph unchanged. Next cursor 30001. No implementation or test execution.


### B319 — Economic Events remaining directory and identity confirmation
Original characters 30001–45000 reconciled; 19 structural groups, canonical model, eight identities, ten benchmark families and 16 proposed regression obligations retained. Next cursor 45001. No implementation admission.


### B320 — Economic Events semantic confirmation
Confirmed source characters 45001–60000; consolidated REA, 15 resource categories, 23 roles, 13 effect meanings, eight consideration categories, 14 taxonomy dimensions, occurrence and specialist boundaries, and 18 proposed regression obligations into the authoritative Economic Events design. No new contracts, edges or implementation admission. Next offset 60001.


### B321 — Economic Events temporal and evidence confirmation
Confirmed characters 60001–75000; public/environmental/biological/digital occurrences, eight time dimensions, historical correction, lifecycle, composition, perspectives, evidence, provenance and declarative registry definitions. 18 proposed regression obligations. Next offset 75001. No new contracts or edges.


### B322 — Economic Events operational assurance
Confirmed characters 75001–90000; precision, eleven validation categories, twelve mapping families, continuous processing, offline/federation, idempotency, resilience, security, privacy and diagnostics. Twenty proposed regression obligations. Next offset 90001. No new contracts or edges.


### B323 — Economic Events migration and acceptance
Pinned original characters 90001–105000 confirmed. Authoritative design updated with eight migration mappings, 39 diagnostic meanings, 15 invariants, 21 regression obligations, 11 verification families, 46 historical phases and 19 future acceptance targets. Consumer migration external; no new canonical contracts or graph edges. Remaining 7942 characters pending; no Rust tests or admission.


## B324 — Economic Events handoff
Complete original source confirmation: 112942 characters, 73 sections, pinned blob 20cd9052b778ea455d540bd00769872ce47399e0. Authoritative design updated with 23 file headings and disposition of all 35 original acceptance criteria (31 independent, 3 external, 1 final). Specialist ready for collective review, not frozen or admitted. FC294–308 and FC476–478 unchanged; no new edges; Accounting and Ledger Core untouched. Next Financial Instruments.


## Batch 325 — Financial Instruments consolidation
Created `common/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md` from retained archive evidence. FC-280–293 unchanged (9 functional, 5 assembly). 16 proposed regression obligations. Original feature confirmation pending; no repository read this batch, no new edges or contracts, no Accounting or Ledger Core changes. Collective qualification and freeze remain pending.


## B326 — Financial Instruments original confirmation


## B326 — Original feature confirmation, characters 1–15000

Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; source blob e72ed406ace20b4fbe4012841a8c694b2fe944f4; total 94495 characters. Historical source inspection e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c is evidence, not a fresh audit. Standalone package proposal and D4 target are not approvals. Preserve the root Common package pending collective packaging decision.

### Objectives and exclusions
Universal coverage, extensibility, global applicability, historical preservation (matured, redeemed, delisted), offline operation, sovereignty, determinism, exactness, interoperability, modularity, scalability, security, resilience, compatibility and subscription-independent recognition. No mandatory provider. Failed imports cannot alter active immutable snapshots. No journal posting, ledger balances/hash chains, reporting, portfolios/holdings, trading/brokerage, payment or settlement execution, custody, valuation, ECL, taxation, generic contract execution, organisation/user management, database, cryptographic primitives or market retrieval. Historical operational ownership examples are migration evidence, not dependency edges or consumer registrations.

### Historical migration evidence
Unknown coupon frequency defaulted to monthly; reject or explicitly resolve rather than fabricate. Flat 20% interest tax belongs outside definitions. Caller outstanding quantity is not authoritative position evidence. Three voting-right categories must not close the rights vocabulary. Missing company association requires explicit issuer reference. Fixed 2000-record retrieval belongs to owning domain remediation. Missing denomination must not default to USD. String categories require versioned mappings preserving originals. Exact contractual rates differ from approximate risk/model inputs. No current defect claim or source modification.

### Debt taxonomy (partial original section 4.1)
Government, sovereign, municipal, corporate, supranational, treasury bonds, treasury bills, treasury notes, debentures, commercial paper, medium-term notes, zero-coupon, fixed-rate, floating-rate, inflation-linked, callable, puttable, convertible, perpetual, subordinated, secured, unsecured, covered and green bonds. These are extensible definitions, not closed enums. Combine issuer, denomination, seniority, security, coupon, optionality, maturity and purpose attributes independently; green label is not proof of certification. Preserve historical terms and unsupported extensions. FC280 classification evidence, FC285 identity, FC283 revisions, FC287 cash flows and FC290 debt terms retain canonical ownership; no new signatures or edges.

### Proposed regression obligations (not executed)
1. Unknown coupon frequency does not become monthly.
2. Missing denomination does not become USD.
3. Tax assumption cannot enter contractual coupon semantics.
4. Caller quantity does not establish holdings.
5. New voting-right definition requires no closed enum change.
6. Identical class labels across issuers remain distinct.
7. Exact contractual rate is not silently converted to approximate model input.
8. Failed registry import leaves active snapshot unchanged.
9. Matured or delisted identity remains historically resolvable.
10. Recognition is independent of subscription.
11. Callable floating-rate secured instrument retains all attributes.
12. Green label alone does not establish certification.

Next source offset 15001; section 4.1 continues. Collective qualification and freeze remain pending.


## B327 — Financial Instruments taxonomy confirmation
Confirmed original characters 15001–30000 (blob e72ed406ace20b4fbe4012841a8c694b2fe944f4); 29 debt categories, 13 additional logical family groups, identifier/reference groups, eight registry indexes, initial contractual terms and 16 proposed regression obligations consolidated directly into common/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md. No new canonical contracts or dependency edges. Existing consumer-independent architecture retained. Next offset 30001; no tests executed or implementation admission.


### B328 — Financial Instruments contractual architecture
Confirmed original characters 30001–45000, remaining directory inventory and sections 6–8.1 partial. Preserved 14 standards references, nine identity concepts, original definition fields, six benchmark families and 18 proposed regression obligations in authoritative Financial Instruments design. No new contracts, edges or implementation admission. Next offset 45001/94495.


### REC-329 — Financial Instruments contractual confirmation
Confirmed original characters 45001–60000/94495 at pinned commit; consolidated composition, debt, cash flows, exact terms, rights, collateral, covenants, underlying, derivatives, equity, structured terms, parties, listings and lifecycle into authoritative design. Added 22 proposed regression obligations, unexecuted. FC-001–487, prerequisite routes, graph, Accounting and Ledger Core unchanged. Next offset 60001.


### REC-330 — Financial Instruments registry confirmation
Original characters 60001–75000/94495 confirmed; corporate actions, temporal revisions, registry scopes, provenance, updates, offline, security, scalability and migration boundaries consolidated. 18 proposed regression obligations, unexecuted. FC-001–487 and graph unchanged. Next offset 75001.


### REC-331 — Financial Instruments integration and verification
Original characters 75001–90000/94495 confirmed. Error meanings, migration disposition, verification targets, suites and file contracts consolidated. 18 proposed regression obligations unexecuted. Canonical contracts and graph unchanged. Next offset 90001.


### REC-332 — Financial Instruments handoff
Original 94495/94495 characters confirmed, all 46 sections inspected. All 24 original acceptance criteria retained: 15 independent, 3 shared, 4 external, 1 collective, 1 final. Specialist consolidated for collective review; no implementation acceptance or freeze. Canonical contracts and graph unchanged. Next Financial Mathematics.


## Batch 333 — Financial Mathematics consolidation baseline
Six retained documents consolidated into common/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md. FC-309–325 and FC-470–472 preserved. No new contracts or edges. Original repository comparison pending; all readiness gates open.


## Batch 334 — Financial Mathematics original confirmation
Original blob aaf25aab10e376d01c374a42d373fae98a836e86, characters 1–15000 of 112078 inspected. Authoritative design updated with 18 historical finding dispositions, 18 objectives and 16 proposed regression obligations. Historical pricing ownership wording explicitly superseded. No new contracts, dependency edges, implementation admission or tests. Next offset 15001.


## B335 — Financial Mathematics feature confirmation
Original characters 15001–30000 inspected at pinned commit. Responsibility boundaries and partial directory inventory reconciled directly into authoritative design, including 22 proposed regression obligations. Existing canonical contracts and routes unchanged; no implementation admission. Next offset 30001.


## B336 — Financial Mathematics feature confirmation
Confirmed original characters 30001–45000/112078; remaining logical structure, thirteen primitives, illustrative calculation interfaces, nine precision layers, five exactness states, rounding and conservation, twenty proposed regression obligations. Existing FC309–325 unchanged; no new graph edges. Original source confirmation 40.15%; collective qualification and implementation gates open.


### B337 — Financial Mathematics formula confirmation
Original characters 45001–60000 inspected; sections 10–25 and partial 26. Rates, interest, temporal integration, signed flows, discounting, annuities, perpetuities, amortisation, EIR, NPV/IRR/XIRR/MIRR and capital budgeting reconciled directly into authoritative design. 24 proposed regression obligations, unexecuted. Existing contracts and graph unchanged. Next offset 60001.


### REC B338 — Financial Mathematics
Confirmed original characters 60001–75000/112078 (sections 26–42 partial), debt/returns/growth/inflation/FX/allocation/ratios/capital cost/fees/curves/expectations/depreciation/alternative finance, solver safety and historical manifest. 26 proposed regression obligations, not executed. Authoritative design updated; no new contracts or edges, no Accounting or Ledger Core changes. Next offset 75001.


### REC B339 — Financial Mathematics
Confirmed original characters 75001–90000/112078, method governance, execution, offline, resilience, security, integration and OCR boundaries. 22 proposed regression obligations, not executed. No new contracts or edges; Accounting and Ledger Core unchanged. Next offset 90001.


### REC B340 — Financial Mathematics
Confirmed original characters 90001–105000/112078, errors, migration, 15 regression cases and invariants, 18 verification families, FM1–40 and acceptance targets. No new contracts or edges; no Rust tests. Next offset 105001.


### B341 — Financial Mathematics specialist handoff
Original 70 sections / 112078 characters confirmed at pinned commit; 31 original D4 criteria dispositioned and 25 file headings preserved. Consolidated for collective review only. No new contracts, edges, implementation admission or consumer migration. Accounting and Ledger Core untouched. Next: Statistics.


## Batch 342 — Statistics archive-first consolidation

Created `common/rust/crates/common/statistics/STATISTICS-DESIGN.md` from six retained archive documents and fourteen existing G3 routes. Ten functional contracts preserved. No new edges, signatures, implementation admission or consumer obligations. Original repository feature confirmation pending. Financial Mathematics handoff unchanged.


### Batch 343 — Statistics original confirmation
Opened pinned original characters 1–15000/131287; appended capability retention, historical source dispositions, sixteen engineering objectives and sixteen proposed regression obligations to authoritative Statistics design. Existing FC contracts, 126 G3 routes and graph unchanged. Historical consumer findings not freshly reverified; no implementation admission. Next offset 15001.


### Batch 344 — Statistics directory confirmation
Pinned original characters 15001–30000/131287; retained logical inventory, 49 distribution families/methods and 22 proposed verification obligations. Existing canonical contracts and graph unchanged. Next offset 30001.


### Batch 345 — Statistics advanced directory confirmation
Pinned original characters 30001–45000/131287; advanced statistical inventory and 27 proposed verification obligations retained. No new contracts or edges. Next offset 45001.


### Batch 346 — Statistics model and precision confirmation
Pinned original characters 45001–60000/131287; directory inventory completed, model, precision and observation semantics confirmed; 18 proposed verification obligations. No new contracts or edges. Next offset 60001.


### B347 — Statistics source confirmation
Characters 60001–75000 of 131287 inspected at pinned commit; distribution, inference, dependence, sampling, regression, forecasting, Bayesian, multivariate, stochastic, simulation and survival requirements reconciled in authoritative Statistics design. 28 proposed regression obligations, unexecuted. No new canonical contracts or edges; all gates remain open. Next offset 75001.

## B348 — Statistics original feature confirmation
Characters 75001–90000 of 131287 inspected (68.55%). Advanced mathematics, ownership, covariance, optimisation, streaming, distributed merge and approximation requirements incorporated in authoritative Statistics design; 28 proposed regression obligations. No new canonical contracts, dependency edges, consumer registrations or implementation admission. Accounting and Ledger Core unchanged. Next offset 90001.

## B349 — Statistics original feature confirmation
Characters 90001–105000 of 131287 inspected (79.98%). Resource, reproducibility, evidence, security, privacy, offline, registry and interoperability requirements consolidated; 28 proposed regression obligations. No new contracts, dependency edges or implementation admission. Accounting and Ledger Core unchanged. Next offset 105001.


## B350 — Statistics original feature confirmation and archive correction
Characters 105001–120000 of 131287 inspected. Removed identical repeated B349 supplement from both documents (not B348); original delivered B348 checksum remains unverified. Preserved 42 error meanings, 18 invariants, 25 regression obligations, 13 verification families and ST01–75 historical sequence. Consumer migration separate; no new contracts or edges; all gates open. Next offset 120001.

## B351 — Statistics specialist handoff
Original Statistics source fully inspected (131287 characters, 75 sections, pinned blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3). Retained seven 100% and thirteen zero targets, 29 file specification headings, 35 D4 criteria classified P23/C9/M2/F1. Historical fifteen-design coverage is superseded by verified root plus sixteen specialist inventory. Nine of seventeen authoritative design consolidations complete; Statistics ready for collective qualification, not frozen or implementation-admitted. No new canonical contracts or graph edges; Accounting and Ledger Core unchanged. Next Market Data. Original B348 byte identity remains unverified.


## B352 — Market Data consolidation baseline
Created common/rust/crates/common/market_data/MARKET-DATA-DESIGN.md from six retained documents plus Market Data-only FC-363–380 signature and work-package extracts. Nine functional contracts and nine assembly contracts; ten prerequisite routes remain open. Historical 948 Fraction checks are not Rust tests. Original repository feature confirmation pending. No new FC, graph edge, package or implementation admission. All prior entries except master and manifest unchanged.


## B353 - Market Data original confirmation
Confirmed characters 1-15000/125483 at pinned blob bae53cddb130fea9e866167b79fc828ba6ac73ac. Ten historical findings, twenty objectives and sixteen proposed regression obligations retained in authoritative Market Data design. No new contracts or edges; no consumer changes. Next offset 15001.


## B354 — Market Data feature confirmation

Confirmed original characters 15001–30000/125483 at pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Added 22 market categories, 27 logical capability groups and 24 proposed regression obligations to authoritative Market Data design. Canonical contracts and prerequisite routes unchanged; no implementation or consumer changes. Next offset 30001.


## B355 — Market Data directory and identity confirmation

Original characters 30001–45000 inspected at pinned commit; remaining 24 logical groups, data/docs/test inventory, eleven benchmark subjects, eleven identity concepts and illustrative 10/5/3 field observation contracts reconciled in authoritative Market Data design. 24 proposed regressions unexecuted. No new files or edges admitted; FC363–380 and all existing authorities retained. Next offset 45001.


## B356 — Market Data quotation and observation semantics

Original characters 45001–60000 inspected. Thirteen dimensions, eight numeric value types plus missing, fifteen FX categories, sixteen instrument examples, eight fixed-income quotation meanings, seven benchmark metadata groups, ten commodity and ten economic indicator profiles reconciled. 24 proposed regression obligations unexecuted. No new contracts or edges. Next offset 60001.


## Batch 357 — Market Data
Original characters 60001–75000 confirmed at pinned commit; authoritative design updated with quotation semantics, observational aggregation, corporate action lineage, eleven source families, provider extension, twelve streaming failure dispositions, eight temporal concepts, thirteen quality meanings, nine resolution outcomes and 29 proposed regression obligations. Existing contracts and gates unchanged. Next offset 75001.


### B358 — Market Data offline, snapshot, provenance and licensing confirmation
## B358 — Original feature confirmation: offline, snapshots, rights and integration boundaries

Source: rust/crates/common/market_data/MARKET-DATA-DESIGN.md, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bae53cddb130fea9e866167b79fc828ba6ac73ac, characters 75001–90000 of 125483. Completes section 35, sections 36–47, begins 48. Existing canonical contracts and controlling precedence unchanged.
Nine offline and nine storage capabilities, eleven manual fields, eleven provenance elements, eight rights categories and 28 proposed regression obligations incorporated in authoritative Market Data design. External use cases retained as migration evidence only. Source coverage 90000/125483. No new canonical contracts or edges; Accounting and Ledger Core untouched. Next offset 90001.


### B359 Market Data confirmation
Original characters 90001–105000 verified; 13 interoperability references, 13 threats, five deployment profiles, eight resource categories, 52 error meanings and 28 proposed regressions incorporated into authoritative design. Consumer examples migration-only. No new edges/contracts; all gates open. Next offset 105001.


## B360 — Market Data migration and acceptance
Confirmed original characters 105001–120000, 38 phases, 16 invariants, 27 suites, 18 targets, 24 file headings, 32 checklist criteria and 18 proposed regression obligations. Consumer migration external; historical packaging/progress superseded by controlling architecture. No new contracts, edges, or admission. Final 5483 characters pending.


## B361 — Market Data individual consolidation complete



## B361 — Final original feature confirmation and collective handoff

Source: `rust/crates/common/market_data/MARKET-DATA-DESIGN.md`, repository Benwellonedge28/Vimbai, commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `bae53cddb130fea9e866167b79fc828ba6ac73ac`, characters 120001–125483, EOF confirmed. Sections 70–72 complete. Cumulative source confirmation B353–B361 covers 125483 characters and 72 numbered sections. This is design reconciliation, not implementation verification.

All 72 sections reviewed through EOF. Nine functional and nine assembly contracts retained; ten prerequisite routes open. No new canonical contracts or dependency edges. Historical audit caveats retained. Consumer-neutral readiness separate from migration. Next: Valuation individual consolidation; collective Common qualification and freeze remain pending.


## B362 — Valuation consolidation baseline
Created common/rust/crates/common/valuation/VALUATION-DESIGN.md from six retained documents and FC-381–400 signature and work-package extracts. Eleven functional and nine assembly contracts; 21 prerequisite routes remain open. FC-467–469 preserved. Historical 3528 rational assertions are not Rust tests; half are definitional. Original feature confirmation pending. No new contract, graph edge, package or admission. All prior entries except master and manifest unchanged.


### B363 — Valuation original confirmation
 — Original feature confirmation: characters 1–15000

Source: pinned repository 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/valuation/VALUATION-DESIGN.md, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36, 131076 characters. Historical audit commit 2d4283792939acf402b082a0fed00fa8eceb96db. Original section 1 through partial section 4.1. Historical findings are not fresh implementation audits. Existing FC381–400 and FC467–469 control; no new contracts or edges. ADR-003/R1 controls packaging, not the original proposed vimbai_valuation package. Consumer-independent readiness is separate from migration.


Historical sixteen-file capital valuation inventory, thirteen findings, nine measurement questions and nineteen objectives confirmed; nineteen proposed regression obligations. Original coverage 15000/131076. Authoritative design updated directly; all existing contracts, routes and gates preserved. No Rust tests executed.


### B364 — Valuation original confirmation
Characters 15001–30000 of 131076; 29 subject profiles, ownership boundaries and partial original directory inventory reconciled directly into authoritative design. Twenty-five proposed regression obligations, unexecuted. All existing contracts and gates preserved.

### B365 — Valuation specialised measurement inventory

Confirmed original characters 30001–45000 at pinned commit. Consolidated specialised instrument, business, tangible/intangible, commodity, biological, natural resource, environmental, public-sector, obligation, actuarial, recoverability, credit and fair-value capabilities and 17 cross-cutting groups (validation partial). Added 27 proposed regression obligations. No new contracts or edges; all gates remain open. Accounting and Ledger Core unchanged. Next offset 45001.


### B366 — Valuation feature confirmation
Reviewed original characters 45001–60000 at pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Completed logical directory inventory; preserved eleven identities, eight outcomes, seventeen measurement bases, twelve benchmark subjects and market/income/partial cost semantics. Added 27 proposed regression obligations to authoritative Valuation design. No new canonical contracts or dependency edges; all 21 prerequisite routes open. Original DCF first-year input absent; inferred example not verified. Next offset 60001.


### B367 Valuation confirmation
Original characters 60001–75000 reviewed; composite, discounting, calibration, instruments, business and specialised resources, public sector, obligations and actuarial composition preserved. 28 proposed regressions; incomplete educational bond and gold examples not verified. No new edges/contracts; gates open. Next offset 75001.


## B368 — Valuation feature confirmation
Original characters 75001–90000 inspected; recoverability, NRV, credit, hierarchy, numerical controls, assumptions, scenarios, sensitivity, uncertainty, registry, history, 21-field manifest and execution reconciled in authoritative Valuation design. Thirty proposed regression obligations, unexecuted. No new contracts or edges; 21 Valuation routes open. Next offset 90001.


## B369 — Valuation integration and operational confirmation
Original characters 90001–105000 reviewed; sections 46–59 and partial 60. Integration, standards, offline, security, resilience and dependency evidence consolidated. 24 proposed regression obligations; no new contracts or edges. Next offset 105001.


### B370 — Valuation original confirmation
Storage, error vocabulary, migration, 18 invariants, 27 suites, V1–43 and partial acceptance targets confirmed. Coverage 120000/131076. 25 proposed regression obligations, not executed. No new contracts or edges; all gates preserved.


## B371 — Valuation individual consolidation closure
Original source EOF confirmed (131076 characters, 74 sections, pinned blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36). Authoritative Valuation design incorporates original acceptance targets (7 full coverage, 11 zero), 25 file headings and 32 D4 criteria (P21/C6/M4/F1). Historical progress and standalone package proposal superseded by controlling reconciliation. Individual consolidation 11/17; collective qualification and freeze remain open. All 21 Valuation prerequisite routes open. No implementation admission, new edges, contracts, Accounting or Ledger Core changes. Next Actuarial.


## Batch 372 - Actuarial archive consolidation
Created authoritative consolidation candidate actuarial/ACTUARIAL-DESIGN.md from six retained documents and FC-346-362 signature/work-package extracts. Eight functional and nine assembly contracts; seven individually assessed routes open. Original repository feature confirmation pending. No new canonical contracts, edges, implementation admission, Accounting or Ledger Core changes. Eleven of seventeen designs individually consolidated; Actuarial in progress.


### B373 — Actuarial original feature confirmation


## B373 — Original Actuarial feature confirmation (1–15000)

Source: rust/crates/common/actuarial/ACTUARIAL-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, 124389 characters, next offset 15001. Historical audit ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3 is evidence, not a fresh source audit. Original proposed standalone package is subordinate to ADR-003/R1; root internal module remains default. No new edges or contracts admitted.

Preserved 13 historical findings, 16 capability profiles, 19 objectives and 20 proposed regressions in authoritative Actuarial design. Existing 487 FC, 300 OVL, 20 CO, 36 DA and 126 G3 routes unchanged. Accounting and Ledger Core unchanged. Next offset 15001.


### B374 — Actuarial original feature confirmation


## B374 — Original feature confirmation, characters 15001–30000
Evidence: repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/actuarial/ACTUARIAL-DESIGN.md, blob 123943ac36d3c75931b5ebe23c74d00effa22137, total 124389 characters. This is a logical capability inventory subordinate to FC346–362 and ADR003/R1, not new package or file admission. Original dependency illustration is not a new graph. No reverse dependencies on consumers; external observations supplied as immutable snapshots. Contracts, Market Data, Valuation, Risk, Standards, Jurisdiction, Accounting, Ledger Core, storage/runtime and Security retain their authorities. Policy/claims/pension administration and enrolment remain external.

Confirmed 20 complete logical groups and partial credibility, 30 proposed regression obligations. See authoritative Actuarial design. All existing canonical authorities and gates retained. Next offset 30001.


## B375 — Actuarial original feature confirmation
Confirmed characters 30001–45000 of 124389 at pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Consolidated 29 logical groups (including completion of credibility), data and documentation inventory, and 34 proposed regression obligations directly into ACTUARIAL-DESIGN.md. Tests inventory continues. Existing 487 FC, 300 OVL, 20 CO, 36 DA and 126 G3 routes unchanged; no new edges or implementation admission.


### REC B376 — Actuarial mathematical contracts
Original characters 45001–60000 confirmed (60000/124389). Fourteen benchmark subjects, fourteen primitive concepts, nine assumption categories, fifteen assumption fields, ten population coverage profiles, eight source families, eight life-table families, survival and longevity mathematics, morbidity, transition constraints, contingent payments and partial commutation. 32 proposed regression obligations. Canonical contracts and seven open prerequisite routes unchanged; no implementation admission. See authoritative ACTUARIAL-DESIGN.md.


### REC B377 — Actuarial contingent benefits and insurance mathematics
Original characters 60001–75000 confirmed (75000/124389). Ten annuity profiles, life assurance, aggregate loss, coverage, premiums, signed reserves, claims development, credibility, reinsurance, pension cost and funding, experience attribution, employee benefits and initial demographic conservation. 32 proposed regression obligations. Canonical contracts and seven open prerequisite routes unchanged; no implementation admission. See authoritative ACTUARIAL-DESIGN.md.


### B378 — Actuarial original confirmation
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137. Sections 33 remainder, 34–48 and beginning of 49. Existing canonical contracts and ADR003/R1 control physical placement; no new edges or consumer registration.

- Demography: age structures, workforce, retirement and dependant populations; distinguish observed counts from projections. Population balance P_next=P+B-D+M, signed net migration; compatible cohort/time basis and nonnegative resulting populations. Public profiles: national pensions, social security, public healthcare, disability, unemployment, survivor benefits, public employee pensions, social insurance. PAYG c=E/W with explicit compatible contribution base; zero denominator undefined; no policy authority.
- Mutual, community, cooperative, microinsurance and Takaful: contributions, expected losses, pool funding, expense allocation, surplus, deficit and benefit distributions; no legal or religious compliance determination.
- Experience: mortality, morbidity, claims, lapse, retirement, withdrawal, expenses. Actual/expected ratio requires compatible exposures and nonzero expected events; preserve missingness, censoring, observation periods and uncertainty. No automatic assumption replacement. Calibration defines actuarial objective, population, constraints and exposure; generic estimation belongs to approved mathematical owners. Preserve parameters, uncertainty, fit diagnostics, datasets, validation and limitations; historical fit not future suitability.
- Stochastic: mortality paths, claim paths, aggregate losses, pension funding paths, demographic scenarios, reserve distributions. Pin RNG algorithm edition, seed/stream, partition strategy, scenario, model edition, execution policy and convergence evidence. No duplicate RNG; parallelism must respect declared replay guarantees. Original chart lacks numeric series, not a verified vector.
- Six uncertainty classes: process, parameter, model, data, scenario, numerical. Confidence/prediction intervals, scenario ranges and deterministic stresses distinct. Nine stress subjects: mortality, longevity, discount, inflation, salary growth, morbidity, lapse, expenses, catastrophe; individual and combined. No inferred probabilities for stresses. Original sensitivity chart lacks values.
- Actuarial loss quantiles, ruin, tail expectations, retained loss and capital-loss projections reuse generic statistics. Risk owns enterprise appetite, regulatory aggregation and monitoring; no universal solvency threshold. Liability cash flows and sensitivity are actuarial; asset definitions external, discount Financial Mathematics, asset measurement Valuation, liability basis supplied, strategy external. No portfolio execution.
- Framework references: IAS19, IFRS17, IAS37, IPSAS39, ISAP, Solvency II, Insurance Capital Standard, national actuarial standards, AAOIFI, social security guidance. Standards owns metadata; interpretation external; model availability not certification. IFRS17 expected claims/benefits and uncertainty are actuarial inputs; discount arithmetic Financial Mathematics; rate methodology Accounting/Valuation; risk adjustment policy, grouping, CSM, loss components, revenue recognition and statements external; Ledger recording external. No IFRS17 engine or framework-specific consumer coupling.
- Money remains authoritative. Distinguish money, probability, rate, factor and statistical approximation precision. Six-decimal journal wire is not an intermediate probability ceiling: q=0.000012345678 must retain supplied precision. Explicit approximation and quantisation evidence.
- Registry: international, national, regional, industry, historical, organisation, private overlays, approved models, immutable snapshots are generic scope examples, not closed routing. Preserve dataset identity, authority, publication date, observation period, population, methodology, licence, validation, integrity. Private overlays cannot overwrite public definitions; table updates need not recompile; executable extensions require software verification. Storage and access enforcement external.
- Replay manifest: calculation identity, model edition, assumption snapshot, life tables, population snapshot, exposures, contractual inputs, currencies, calendar conventions, financial references, statistical backend edition, precision, random stream, execution configuration, uncertainty, breakdown, integrity. Effective and knowledge cutoffs distinct; later table editions never rewrite historical results.
- Model card: identity, version, intended/prohibited use, population, assumptions, calibration data, validation, limitations, uncertainty, professional review and approval references. References do not confer qualifications or permissions. Privacy: minimum inputs, aggregated cohorts, pseudonymous references and exposure summaries; no unnecessary names, addresses or medical documents. Section 49 continues next batch.

Proposed regression obligations (not executed): population conservation; negative resulting population rejection; zero PAYG denominator; zero expected-event denominator; missing versus observed zero; incompatible exposures; censored observation preservation; no assumption mutation; calibration limitations; stable random stream partitioning; nonconvergence explicit; six uncertainty classes distinct; stress not probability; no implicit solvency threshold; no duplicate distributions; incompatible asset/liability bases; no automatic accounting recognition; probability precision beyond wire scale; private overlay isolation; immutable historical snapshots; knowledge cutoff; missing replay input; model approval reference not authorisation; minimum input privacy. These are clarifications, not new canonical contracts. Seven individual prerequisite routes remain open.


### B379 — Actuarial privacy, execution and migration



Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, characters 90001–105000 of 124389. Completes §49, covers §§50–60, begins §61. Original design evidence, not a fresh implementation audit. Controlling canonical contracts and ADR003/R1 remain unchanged.

Preserved privacy, continuous as-of mathematics, ten offline operations, six deployment profiles, ten resilience and ten security conditions, intelligence/OCR boundaries, 48 error concepts and historical migration dispositions. 32 proposed regression obligations; no tests executed. See authoritative Actuarial design B379. Canonical 487 contracts, 300 overlap decisions, 20 ownership contracts, 36 architecture decisions and 126 G3 routes unchanged. Seven individual routes open. Next offset 105001.


## B380 — Actuarial acceptance reconciliation


## B380 — Original acceptance and verification closure (partial source confirmation)

Source: rust/crates/common/actuarial/ACTUARIAL-DESIGN.md, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, characters 105001–120000 of 124389. Sections 61–68 completed; section 69 partial. Source design evidence, not a fresh implementation audit. Existing canonical contracts and ADR003/R1 control packaging and admission.

Confirmed 14 invariants, 20 regression obligations, 21 verification families, ACT1–48, eight 100% and twelve zero targets, 27 file headings and 35 D4 criteria (P26/C5/M3/F1, proposed classification only). See authoritative Actuarial design. Seven prerequisite routes remain open. No new canonical contracts, dependency edges, implementation admission or consumer registration. Next offset 120001.


## B381 — Actuarial individual consolidation complete

Pinned source final range 120001–124389; all 72 numbered sections and 124389 characters confirmed. Historical verification statuses and 12/15 coverage retained as historical only. Authoritative Actuarial design records final semantic ownership, ADR003/R1 precedence and outstanding qualification. Twelve of seventeen individual designs consolidated; Internationalisation and Root Common, Currency, Units, Calendar remain. No new contracts, edges, consumer registration or implementation admission. Seven Actuarial routes open; collective qualification and freeze pending. Accounting and Ledger Core unchanged.


## B382 Internationalisation consolidation started

Existing six evidence documents and relevant signature/work-package extracts consolidated into authoritative Internationalisation design. FC238-252 and FC485-487 retained; five individual routes open. Original feature confirmation pending. No new FC, graph edges or implementation admission. Accounting and Ledger Core unchanged.


### B383 — Internationalisation original confirmation

Confirmed source characters 1–15000/87778, sections 1–9 and partial 10; 20 capability groups, 15 principles, 4 historical issue groups, 22 partial ownership rows, 20 proposed verification obligations. See authoritative Internationalisation design. Existing canonical contracts and routes unchanged; no new dependency edges, Accounting or Ledger Core changes. Next offset 15001.


### B384 — Internationalisation original confirmation
 pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, characters 15001–30000 of 87778. Completes section 10, sections 11–27, partial 28. Original proposals below are logical coverage, not new admitted files or dependency edges.


37 logical source groups, 15 proposed types, 16 error meanings, 10 language profiles, L0–L7 coverage, 8 example tags, 12 illustrative writing examples, independent preferences, explicit locale negotiation and four Unicode normalisation forms retained. 30 proposed verification obligations. Source confirmation 30000/87778. No new contracts or edges; five routes open.


### B385 — Internationalisation original confirmation
Source 30001–45000/87778. Text segmentation, directionality, collation, transliteration, orthography, grammar, numbering, formatting, parsing, messages, terminology and translation lifecycle retained. 34 proposed verification obligations. Five routes open; no new contracts or edges.


## B386 — Internationalisation original confirmation
Source: repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, characters 45001–60000 of 87778. Section 52 completed, 53–73 covered, 74 partial. Original capability inventory is retained below as logical scope, not physical file or dependency admission.

### Translation and cultural presentation
Eight translation statuses: missing, draft, machine-assisted, linguistically reviewed, specialist reviewed, approved, deprecated, withdrawn. Eligibility is scoped to declared use; machine assistance does not establish financial or legal interpretation. Flutter owns application resources (including ARB where adopted); shared terminology and backend descriptors use approved common sources, not independent duplicate catalogues. No mandatory Flutter dependency.
Names: supplied presentation fields, personal patterns, mononyms, multiple names, prefixes, suffixes, initials, organisational display and legal names, abbreviations, formatting, sorting, transliteration, validation. Accommodate patronymics, matronymics, multiple surnames, compound names, multiple scripts and variable ordering. Never invent missing name fields or replace authoritative identity. Addresses: presentation fields, patterns, line order, script preferences, postal, rural, incomplete and international presentation, validation. No mandatory postal code; no geocoding, delivery validation or tracking. Cultural conventions: punctuation, quotation, paper size, measurement, hour cycle, naming, register and overrides; configurable, not inferred individual characteristics. Accessibility: language annotations, pronunciation metadata, spoken numbers/currency, abbreviation expansion, direction metadata, simplified terminology and validation. No speech synthesis, screen reader or platform API ownership.

### Reference data and extensions
Fifteen original references: Unicode, CLDR, UTS 35, BCP 47, IANA Language Subtag Registry, ISO 639, ISO 15924, UAX 9, UAX 14, UAX 15, UAX 29, UTS 10, UTS 39, XLIFF, ICU MessageFormat (candidate). Pin applicable editions and declared subsets; no conformance claim from design alone. Reference data contracts cover manifest, dataset identity, metadata, version, provenance, coverage, compatibility, embedded/supplied/snapshot loading, schema/reference/inheritance/integrity/budget validation, language/locale/script/resource indexing. Physical data proposal retains manifests (dataset index, Unicode, CLDR, language registry), language/script/locale/numbering registries, generated language metadata, locale patterns, grammar rules, collation data, text properties, display names, common/financial/specialist terminology, custom language/locale/terminology, source references, licences, generation manifest and digests. Do not indiscriminately vendor large upstream datasets. Distribution external.
Five provider profiles: embedded, supplied, composite, historical, custom. Contracts, capabilities, fallback, snapshot, compatibility and validation are pure; no remote calls. ICU4X and Unicode/BCP47 libraries are candidates only. Nine selection checks: Safe Rust policy, conformance, offline, native/applicable WASM portability, exact numeric presentation, resources, licensing, data versioning, maintenance. No dependency approval or version selection here.
Extensions cover manifests, language, locale, terminology, numbering, inheritance, compatibility, resolution, identifier/reference/pattern/conflict/budget validation. Eight onboarding steps: identify/register language; scripts/locale relationships; approved linguistic data; translations/terminology; validate references/patterns/coverage; linguistic/specialist review; publish versioned compatible dataset; resolve using existing foundation. Ordinarily data-only; unsupported algorithms may require qualified extensions. No executable untrusted extensions or consumer registration.

### Historical presentation
Version dimensions: dataset, schema, algorithm, Unicode, CLDR, catalogue; compatibility, change classification, migration contract. Historical snapshot references for locale, terminology and formatting; resolution, reproduction and explicit unavailable version. Five operations: original presentation using retained metadata; current presentation of historical figures using explicitly selected current data; translation preserving financial values and identifying new presentation; original artifact verification by authoritative owner; explicit unavailable historical format. Reproducing linguistic presentation is not a guarantee of byte-identical document rendering. Original bytes and retention external. No ledger changes.

### Security, privacy and concurrent execution
Eleven original threats and protections: confusables/diagnostics; hidden direction controls/context detection; mixed numbering/strict parsing; ambiguous separators/locale resolution; malicious patterns/restricted execution; expansion/configurable budgets; recursive inheritance/cycle detection; malformed datasets/schema and semantic validation; misleading currency symbols/preserve identity; invisible identifier differences/identifier-specific validation; historical substitution/version and integrity references. Security logical inventory: text risk, confusables, mixed scripts, invisible characters, bidi controls, identifier diagnostics, suspicious numbers, malformed patterns, expansion/recursion budgets, sanitisation contract, validation. Diagnostics are not authentication or authorisation; digest alone is not trust. No ethnicity, religion, citizenship or political affiliation inference from language/script/name. No required telemetry or remote translation.
Performance inventory: resource profile, immutable snapshot, compact data, lazy resolution, bounded processing, streaming, batch formatting, allocation policy, diagnostics. Immutable or safely shared contexts and snapshots; no mutable global locale. Concurrent Shona, Arabic and Japanese presentation must remain isolated; scheduling/distribution external. Section 74 resource adaptation table not yet inspected.

### Proposed verification obligations (not executed)
1. Machine-assisted entry not implicitly approved. 2. Withdrawn entry not eligible for new approved use. 3. Historical approved edition retained with status evidence. 4. Specialist review scope preserved. 5. Shared catalogue provenance preserved. 6. Mononym without invented surname. 7. Multiple scripts preserve original name. 8. Incomplete rural address without invented postcode. 9. Cultural override independent of nationality. 10. Spoken amount preserves currency identity. 11. Accessibility metadata does not alter value. 12. Partial standard support not full conformance. 13. Unknown dataset edition explicit. 14. Incompatible composite rejected. 15. Inheritance cycle rejected. 16. Missing reference rejected. 17. Malformed manifest rejected. 18. Licence metadata retained. 19. Embedded operation offline. 20. Custom locale conflict explicit. 21. Historical rendering pins editions. 22. Current rendering explicitly selected. 23. Translation preserves amounts. 24. Missing historical edition explicit. 25. Confusable diagnostic not identity equivalence. 26. Hidden bidi control contextual validation. 27. Mixed digits strict policy. 28. Template expansion budget enforced. 29. Recursion budget enforced. 30. Digest mismatch rejected without claiming authentication. 31. Concurrent contexts isolated. 32. No remote calls required. 33. No sensitive-trait inference. 34. No canonical financial mutation.

Canonical FC-238–252 and existing five prerequisite routes unchanged. No new graph edges, physical file admission, package approval or implementation admission. Accounting and Ledger Core untouched. Collective qualification, independent verification and freeze pending.


## B387 — Internationalisation confirmation

Confirmed original characters 60001–75000: eight resource profiles, three illustrative presentation types, external composition boundaries, 43 proposed test files across nine groups, fourteen financial scenarios, eleven benchmarks, documentation coverage and I18N-001–056. I18N-057 partial. See authoritative Internationalisation design for detailed dispositions. Sixteen proposed assurance refinements, not executed. All five routes open; canonical authorities unchanged. Original confirmation 75000/87778; next offset 75001.


## B388 — Internationalisation individual consolidation complete

Original characters 75001–87778 confirmed, all 98 numbered sections inspected across B383–388. All 66 invariants, 75 roadmap stages and 40 acceptance criteria retained with reconciled dispositions. Eleven operational profiles illustrative only. Historical inspection not current audit. Five prerequisite routes open; no new contracts or edges. Individual consolidation 13/17; Root Common, Currency, Units and Calendar remain. Collective qualification and freeze pending.


## Batch 389 — Root Common consolidation

Existing root design expanded with controlling reading guide and 15 retained evidence documents (seven original recovery digests, four assurance contracts and four specifications). No repeated repository audit. Original 52-section inspection inherited from B249–256; verbatim original bytes not established. Root individual consolidation complete; Currency, Units and Calendar remain. Preserve FC-001–487, OVL-001–300, CO-01–20, DA-01–36 and 126 G3 routes; no new edges or gate closure. Collective precedence, signature qualification and owner approval pending.


## B390 — Currency authoritative consolidation

Created `common/rust/crates/common/currency/CURRENCY-DESIGN.md` from 11 retained evidence documents, including B257–261 full semantic recovery of 63400 original characters. SHA-256 `408501078090b3ef718fcaaae8828dd18465b36a8ebdc789e1bbc42d38581f36`. Controlling interpretation separates reference semantics from Money, rate authority and external orchestration; ADR-003/R1 and ADR-012 preserved. No new canonical contracts, dependency edges or implementation admission. 15/17 individual designs consolidated; Units and Calendar remain. Collective qualification pending. Original verbatim bytes not recovered; no fresh repository inspection or Rust tests.


## B391 — Units authoritative consolidation

Created `common/rust/crates/common/units/UNITS-DESIGN.md` from 11 retained evidence documents, including seven original recovery digests, closure review, working specification and two technical contracts. Original confirmation 98095 characters / 52 sections; semantic recovery, not verbatim. 35 criteria (29 independent, 6 external/system), 12 invariants, 21 suites retained. Consumer independence and ADR-003/R1 control historical proposals. No new canonical contracts, edges, implementation admission or changes to Accounting/Ledger Core. All prior gates remain open. Individual consolidation 16/17; Calendar next.


## B392 — Calendar authoritative consolidation

Created `common/rust/crates/common/calendar/CALENDAR-DESIGN.md` from 11 retained evidence documents and FC-179–192 extracts from two existing reference-foundation registers. SHA-256 `6606765a2347c15a6a402dde43c20240ae6ce913d19060aee5615b597ebaa166`. All 17 individual Common design consolidations now recorded complete; collective qualification FZ-03–07 pending. No new canonical contracts, edges, implementation admission or changes to Accounting or Ledger Core. Original semantic recovery not verbatim source; no fresh repository audit or Rust execution.


## B393 — Collective Common qualification begins

All 17 authoritative design paths verified in B392. Ownership baseline, eight boundary groups, historical status precedence and per-design digests recorded in `common/rust/crates/common/assurance/CROSS-SPECIALIST-OWNERSHIP-AUDIT.md`. Replayed 487-node/573-edge provisional graph, layers [144, 120, 97, 60, 35, 16, 9, 5, 1], no cycle. FZ-03 remains open; no new edges, files or implementation admission.


## B394 — Collective canonical type screening

Reopened B95/B135/B148 registers. 359 lexical token rows, 340 explicitly unbound; 487 canonical declaration inventory rows. Eleven shared type boundaries reconciled against existing proposed ownership in `common/rust/crates/common/assurance/CANONICAL-TYPE-RECONCILIATION.md`. Quantity/Probability assembly blockers retained. No new bindings or edges; FZ-03/04 remain open.


## Batch 395 — collective interface route qualification

Archive-only verification: 487 distinct public contract IDs, 312 G3 rows, 126 specialist routes each matched uniquely to the full register by consumer and anchor. All assessment document paths exist; provider candidate IDs exist in the public register. Counts: {'provider candidate': 135, 'owner review': 67, 'external boundary': 1, 'design evidence': 58, 'verification artifact candidate': 51}. Specialist subset: 116 candidate providers, 10 owner reviews. All remain open. This is structural traceability, not symbol-level verification.

### Proposed disposition of the ten specialist ownership reviews

| Existing consumer | Candidate boundary (not an admitted edge) |
|---|---|
| FC-290 | FC-310 / FC-320 / FC-324 as applicable; instrument terms remain data; no calculation dependency merely to describe terms. |
| FC-177 | FC-016/017 quantisation and residual candidates; generic quantity allocation must not import Money semantics. Exact weighted allocation owner still needs qualification. |
| FC-382 | FC-310 present value; FC-311 curve interpolation only when method requires it. Valuation owns measurement assumptions. |
| FC-396 | FC-324 discounting where applicable; option model ownership stays Valuation. Generic numerical solver candidates remain unadmitted. |
| FC-400 | FC-320 sensitivity/derivatives candidate; valuation owns scenario interpretation. |
| FC-346 | FC-310/324 discounting candidates; actuarial owns contingent probabilities and payment timing. |
| FC-355 | FC-339 probability/weights candidate; life-table validation remains Actuarial. |
| FC-341 | FC-003 exact decimal comparison candidate; ranking and quantile semantics remain Statistics. |
| FC-343 | FC-330/331 distribution candidates only for explicitly selected sampling method; RNG reproducibility is distinct. |
| FC-344 | FC-330/331 distribution candidates only for interval method requiring them; uncertainty coverage semantics remain Statistics. |

These candidates are review directions only, not final signatures. Require exact leaf symbol, validated input/output type identity, precision and error semantics, feature predicate, caller budget propagation, visibility and positive/negative compiled evidence. Do not bind an assembly facade as an algorithm owner. No consumer-specific registration. Keep verification artifacts and design references separate from compile edges. No new FC IDs or graph edges. All seven implementation gates remain open; FZ-04 remains in progress.


## Batch 396 — normative precedence

See `common/rust/crates/common/assurance/COMMON-DESIGN-FREEZE-QUALIFICATION.md` for NP-01–10, 17 unchanged design fingerprints and historical status dispositions. FZ-05 proposed register complete, qualification and owner ratification pending. All canonical registers and implementation gates preserved.


## Batch 397 — cross-reference and digest qualification

See `common/rust/crates/common/assurance/COMMON-DESIGN-FREEZE-QUALIFICATION.md` for verified fingerprints, G3 assessment references, evidence inventories and link scan. FZ-06 remains open for semantic qualification.


## B398 — Corrective collective qualification

Four broken links repaired to existing specifications; digest transitions and all 87 supporting-artifact classifications recorded in `common/rust/crates/common/assurance/COMMON-DESIGN-FREEZE-QUALIFICATION.md`. All 400 production-source identifiers have lexical signature references; no assertion of complete symbol binding. FZ-04 and FZ-06 remain open; all implementation gates unchanged.


## B399 - Collective declaration comparison

Declaration-to-work-package comparison and five corrective obligations recorded in COMMON-DESIGN-FREEZE-QUALIFICATION.md. No implementation admission or gate closure.


## B400 - Shared type and construction qualification

Updated existing canonical type and freeze qualification documents. No new contracts, edges or implementation admission.


## B401 - Concrete placement and collective acceptance

Compared existing canonical responsibilities and signatures; proposed two owner-reviewed value modules and twelve acceptance obligations in existing assurance documents. All implementation gates remain open.


## B402 - Amendment qualification

Eight owner-review decisions consolidated; partial hypothetical dependency overlay screened, no canonical graph changes. All implementation gates remain open.


## B403 - Candidate dependency qualification

Expanded hypothetical overlay with unit identity, dimensions, budget and typed error responsibilities. No canonical changes; owner approval and exact symbol binding remain outstanding.


## B404 - Generic allocation reconciliation

Proposed shared numerical allocation leaf; existing monetary and quantity boundaries retained. No canonical additions or implementation admission.


## B405 — Allocation qualification
AM404-01 refined in existing canonical type and freeze documents. 6864 exact rational permutation cases and seven invalid inputs checked in Python. Decimal-only FC-016/017 conditional adapters, not mandatory rational allocation dependencies. Candidate signature and budget obligations documented; no admission or freeze gate change.


## Batch 406 - Consolidated Common amendment ballot

Nine pending amendments consolidated in the existing collective decision register; three proposed paths checked against 487 canonical paths, twenty provider/adapter paths verified. No new canonical IDs or edges. All seven implementation gates remain open. Accounting and Ledger Core untouched.


## Batch 407

Numerical completion proposal recorded in existing signature and decision registers. 1640 integer pairs, 1849 rational pairs and 946 ordered intervals checked using Python exact arithmetic. All 487 canonical paths preserved; three candidate paths absent from canonical inventory. No fresh repository inspection, Rust compilation, approval or gate closure.


## B408
Verified six matching 15-path inventories against 487 canonical paths and three newer proposals: 505 distinct planning paths, no collisions, no admissions. See NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md for unified inventory and FC-018 ownership proposal. All freeze and implementation gate statuses unchanged.


## B409 — Common collective approval package

Consolidated nine pending amendments and separate 15-path conditional inventory decision in existing collective decision register. Reconciled three historical wording conflicts without erasing evidence. Verified 487 distinct canonical identifier/path pairs and all nine amendment IDs. No new files, contracts or edges admitted. FZ-03–07 and all seven implementation gates remain open. No fresh source inspection or Rust execution.


## B410 - Candidate baseline and numerical amendment

17 consolidated Common designs fingerprinted in existing freeze qualification; numerical signature register updated with proposed exact division, grammar, rational operations and generic enclosure compatibility disposition. Three lexical enclosure rows identified. No approval, canonical admission or implementation gate closure.


## B411 — remaining interface amendments

Refined FC-002/029/157/209 in existing signature registers; identified unbudgeted FC-166/215/221 provider declarations. Preserved 487 canonical paths, 18 noncanonical candidates, 312 open G3 routes and seven open implementation gates. No new files or edges admitted. All amendments remain proposals; Common consumer independence retained.


## B412 — collective provider amendment
Updated existing reference and classification signature specifications, collective decision register and freeze qualification with budgeted FC-166/215/221 proposals, five assembly boundaries and four existing provider routes. No canonical path, dependency admission or specialist design changed. Nine amendments remain pending; 487 canonical contracts and 18 conditional/proposed paths preserved. No Rust compilation or fresh repository audit.

## B413 — Resource budget and error propagation

Reconciled FC-102 and FC-050 ownership and representative error conversions across 131 budget-bearing FC entries. Proposed lossless resource causes and acceptance matrix in existing Common assurance documents. No canonical admission, Accounting or Ledger Core changes.


## B414 — Complete lexical signature inventory

400/400 representative entries inventoried; {'explicit budget': 145, 'budget not explicit': 71, 'no Result declaration': 184}. Historical declarations retained; no admission or freeze promotion. Accounting and Ledger Core unchanged. No fresh repository fetch or Rust compilation.


## B415 — Resource qualification

All 71 B414 unbudgeted fallible entries classified in CANONICAL-TYPE-RECONCILIATION.md: Budget required: 44, Conditional proof: 20, Bounded candidate: 7. These are proposed design dispositions, not proven exemptions. FZ04 remains open; all existing gates preserved. No fresh repository inspection or Rust execution.


## B416 — Resource amendment overlay

Consolidated 71 resource dispositions and compared B414 error tokens with B136 owner labels in SHARED-ERROR-PROPAGATION-QUALIFICATION.md. Existing signatures remain historical; overlay is proposed, no new FC or edges. Exact error definitions, exports and cost proofs remain open. No fresh repository inspection or Rust execution.


## B417 — Error placement qualification

Mapped all 27 error families to existing canonical path anchors in SHARED-ERROR-PROPAGATION-QUALIFICATION.md: seven dedicated error files, one existing MoneyError compatibility anchor, nineteen assembly-only namespace anchors with unresolved physical definitions. No new paths or edges admitted. FZ04 remains open; no fresh repository inspection or Rust compilation.


## B418 — Error placement

B418: nineteen dedicated error definition candidates, all distinct and absent from 487 canonical paths. AM418-01 pending, ten amendment proposals total; 37 candidate paths subject to collective qualification. No Accounting or Ledger Core changes; no new canonical edges or gate closures. No repository inspection or Rust tests.


## B420

Indexed 115 packaging-related lines across 17 unchanged authoritative designs; proposed explicit package precedence disposition under AM402-08. No admissions or gate closures.


## B421 — Foundational error variant qualification

Exact representative enum sets extracted from foundational signature reconciliation; six proposed typed resource wrappers, ResourceError unchanged, SequenceError canonical FC-063 placement identified. Recommend withdrawal of redundant B418 sequence error path on ratification; historical 37-candidate inventory retained (36 if withdrawal approved). Generic comparison and streaming finalization cost obligations refined. MoneyError and specialist exact variants remain open. No gate closure, new edge, repository refresh or Rust compilation.


## B422 — Specialist error qualification

All sixteen specialist designs inspected for explicit error vocabulary; 64 source lines indexed in SHARED-ERROR-PROPAGATION-QUALIFICATION.md. 16/16 yielded matching lines. Proposed typed resource overlay preserves semantic distinctions; exact enum layouts and mappings remain open. No new paths, edges or amendments admitted. FZ gates unchanged (3/8). No fresh repository audit or compilation.


## B423 — Numerical and allocation error qualification

Verified B422 archive and manifest. Qualified 21 NumericError and four AllocationError representative contracts; proposed minimum error taxonomies, direct resource lifting and three conservative budget signature replacements. Updated existing shared-error and collective decision registers only. No fresh repository inspection, Rust execution, admission or freeze gate closure. All 487 canonical contracts, 37 candidates (one proposed withdrawal), ten amendments, 312 G3 routes and seven implementation gates preserved.


## B424 — Specialist mapping qualification

518 distinct family-qualified historical labels mapped from 12 specialist designs into the existing shared-error qualification register. Four prose-only or incomplete inventories remain open. No canonical paths, candidate paths, amendments or edges admitted. No fresh repository inspection or Rust tests. FZ gates unchanged.


## B425 — Remaining specialist errors

B425: Standards source contains 50 labels, 37 not in B424 register; Jurisdiction 41 named labels; Locale 16 prose meanings. Currency and Units grouped evidence retained. All 16 specialist families now have semantic coverage recorded, but exhaustive original label coverage for Currency and Units remains unverified. No new paths, edges, or contracts admitted; ten amendments pending, 37 candidates including one proposed withdrawal, 312 G3 routes and seven implementation gates remain open. No repository refresh or compiled verification. Freeze remains 3/8.


## B426 - Currency and Units operation-level error qualification

Verified all 330 input manifest entries. Mapped twelve representative declarations in eleven operation groups to retained semantic error evidence and negative acceptance obligations in SHARED-ERROR-PROPAGATION-QUALIFICATION.md. Exact original label inventories remain unresolved; no new canonical contracts, candidates, edges or amendments admitted. Freeze remains 3/8; all seven implementation gates open. Accounting and Ledger Core unchanged. No repository refresh or Rust tests.


## B427 - Diagnostic identity and conversion qualification

Verified B426 manifest. Added twelve proposed semantic keys, typed payload obligations, lossless conversion and redaction rules, and ten unexecuted acceptance cases to the existing shared-error register. No wire codes allocated, original labels recovered, new paths or edges admitted, or source changes. Accounting and Ledger Core unchanged. Freeze 3/8; implementation 0/7; ten amendments and 312 G3 routes remain open.


## B428 - Overlapping error authorities

Ten proposed EA-01--EA-10 dispositions added to shared error qualification; FC-046 legacy resource and representability overlap, FC-048/049 boundary, temporal/calendar semantics, MoneyError compatibility and specialist validation/resource ownership. No source recovery, new paths, edges, amendments or gate closures. 487 contracts, 37 candidates, ten amendments, 312 G3 routes, freeze 3/8 and implementation 0/7 retained. Accounting and Ledger Core unchanged.


## B429 — Common error interface contradiction qualification

Ten proposed IC-01–10 dispositions added to shared error qualification, with export supplement in module visibility qualification. Existing EA dispositions, 612 historical mappings, 487 canonical contracts, 37 candidate paths, ten pending amendments and 312 open G3 routes retained. Design freeze 3/8; implementation 0/7. No fresh source recovery, repository changes or Rust execution. Next: recover exact provider declarations and consumer signatures, qualify IC rows against source and record unresolved contradictions without inventing variants.


## B430 — Pinned Common provider and selected consumer qualification

Recovered the exact RWORK continuation from B429 and verified all 330 input archive hashes. Fresh inspection at Vimbai main `19cc93c59c6255c462c6d475ecda1d590524d1c0` retrieved the complete 13-file Common source inventory and its manifest; selected Security, ABAC, Banking and Accounting callers plus three consumer manifests. Recorded exact MoneyError tuple-struct identity, PlainDecimalError variants, public exports and source-observed legacy conversions against IC-01–10 in the existing shared-error and module-visibility qualification documents. Source evidence does not establish all consumer signatures, full feature-resolved graph, external diagnostic codes or compiled behavior. All ten contradictions remain open; no source modification, new canonical IDs, candidates, amendments or edges; 487 contracts, 37 candidates, ten pending amendments, 312 open G3 routes, freeze 3/8, implementation 0/7 remain. Next: remaining source-level consumer/conversion inventory and feature graph qualification. No production readiness or implementation approval asserted.


## B431 - Repository original preservation audit

Compared every direct canonical counterpart of the cumulative archive against pinned main 19cc93c59c6255c462c6d475ecda1d590524d1c0. All 18 full original blobs verified; all differ from the corresponding candidates. Preserved all 18 original texts byte-for-byte in baseline-evidence/ and recorded exact hashes, disposition and an additive-only import rule in BASELINE-FEATURE-PRESERVATION-AUDIT.md. All prior 330 candidate documents retained; only this checkpoint added to the master. No existing repository file is to be overwritten. Semantic equivalence is not established, so no canonical replacement or feature withdrawal authorized. All 487 canonical contracts, 37 candidates, ten pending amendments, 312 G3 routes, freeze 3/8 and implementation 0/7 retained. Next: qualify original requirements against candidate controlling specifications. No source modification or Rust execution.
