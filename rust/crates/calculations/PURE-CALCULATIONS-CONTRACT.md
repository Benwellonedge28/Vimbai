## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

# Pure Calculations — normative boundary
## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Migration
Inventory symbols and callers at pinned commit; map canonical owners; extract numerical kernels; move policy to owners; migrate consumers with parity tests; retire facades only after verification. Reject reverse dependencies on Accounting, Ledger Core and domains. Enforce dependency graph and source purity in CI; allow Common and audited pure numerical libraries only.

## Revision 3 — controlling admission rules
All prior proposed trees are inventories, not implementation approvals. Where earlier text conflicts, this revision controls. No generic algorithm may be implemented locally merely because the Common target API is not yet available. Record a dependency gap and wait for the canonical owner; do not create a fallback. All new specialist models require source-level semantic comparison and consumer verification.

See `specifications/`, `verification/` and `reconciliation/` at the calculations root.

| Candidate family | Common owner to check | Admission boundary |
|---|---|---|
| Capital valuation / instruments | valuation, financial_math, financial_instruments | contingent cash-flow composition only; generic DCF, options, yield, duration and convexity delegate |
| Credit / portfolio / liquidity / rates | financial_math, statistics, valuation, financial_instruments | specialist exposure, attribution and maturity-gap composition only |
| FX / hedges | currency, market_data, financial_math | exposure composition only; conversion and triangulation delegate |
| Insurance / pensions | actuarial, financial_math | delegate actuarial models; retain only distinct specialist composition after review |
| Environmental / production / transport | units, statistics, financial_math | domain-specific pure intensity, yield and utilisation arithmetic only |
| Inventory / projects | statistics, financial_math, units | specialist safety-stock and earned-value composition only; policies stay in domains |
| Economic scenarios | economic_events, statistics, financial_math, currency | specialist scenario composition only; generic inflation and purchasing-power algorithms delegate |

## Revision 4 — mandatory semantic admission gate

All existing and proposed paths are inventory, not implementation authorization. Before implementing any model, compare normalized equations, types, algorithms, validation, conversions and error contracts against existing **and planned** Common capabilities and all domain owners. Delegate equivalent functionality; register absent canonical APIs as dependency gaps, never local fallbacks. Relocate business policy and state operations with consumer compatibility. Only distinct pure specialist compositions may be retained, and only after evidence-backed approval. No candidate below is certified non-duplicative. Generic solvers, statistics, units, time-series, interval arithmetic and valuation remain with their canonical owners. See `reconciliation/SPECIALIST-MODEL-ADMISSION.md` and `reconciliation/SEMANTIC-DUPLICATION-AUDIT.md` relative to the calculations root. All prior finding obligations remain open unless individually evidenced.

## Revision 4 additions

- `specifications/MODEL-CONTRACTS.md`
- `specifications/FORMAL-CORRECTNESS.md`
- `specifications/SOLUTION-SEMANTICS.md`
- `specifications/MATHEMATICAL-FEASIBILITY.md`
- `specifications/TIME-DEPENDENT-MODELS.md`
- `specifications/DIMENSIONAL-INTEGRITY.md`
- `specifications/EXACT-APPROXIMATE-MODES.md`
- `specifications/MODEL-EXTENSIBILITY.md`
- `specifications/MATHEMATICAL-FAILURE-ISOLATION.md`
- `specifications/MODEL-LIFECYCLE.md`
- `specifications/SPECIALIST-MODEL-COVERAGE.md`
- `verification/FORMAL-VERIFICATION.md`
- `verification/DIMENSIONAL-VERIFICATION.md`
- `verification/SOLUTION-VERIFICATION.md`
- `verification/MODEL-COMPATIBILITY.md`
- `verification/INDEPENDENT-BENCHMARKS.md`
- `reconciliation/SEMANTIC-DUPLICATION-AUDIT.md`
- `reconciliation/MATHEMATICAL-EQUIVALENCE-MATRIX.md`
- `reconciliation/COMMON-API-GAP-REGISTER.md`
- `reconciliation/SPECIALIST-MODEL-ADMISSION.md`
- `reconciliation/CROSS-DOMAIN-OWNERSHIP.md`


## Revision 5 — controlling mathematical admission
No new generic algorithm, shared type, solver, conversion, or fallback is authorised here. Compare existing and planned Common capabilities before admission; unresolved ownership or missing canonical API blocks implementation. Accounting and domains supply policy and interpret results; no state access or posting. All 300 finding obligations remain open unless individually evidenced. See the Revision 5 specification index in README.md.


## Revision 9 controlling valuation boundary

Common Valuation owns economic measurement and valuation-specific model semantics, including specialist valuation, calibration, scenarios, sensitivity and uncertainty. Delegate these capabilities; do not introduce competing models. Risk assumptions and accounting treatment remain with their authoritative owners. Earlier proposed paths are inventories only, not implementation authorisation. See `reconciliation/VALUATION-DESIGN-COMPARISON.md` (relative to Calculations root). Preserve interfaces and record missing Common APIs as blockers.


## Revision 10 controlling Statistics boundary

Common Statistics owns generic forecasting, regression, probability, simulation, sampling, optimisation, linear algebra and statistical validation. Delegate these capabilities; no competing implementation or fallback. Domain-specific formulations require distinct ownership evidence. Earlier proposed paths are migration inventories, not approved implementation targets. See `reconciliation/STATISTICS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 11 controlling actuarial boundary

Common Actuarial owns specialist actuarial models, including insurance, pensions, employee benefits, mortality, reserving, calibration and life-contingent mathematics. Common Statistics owns general probability and survival statistics; Financial Mathematics owns reusable discounting. No independent actuarial implementation or fallback is authorised. Any actuarial capability in this document is a migration candidate only; delegate to the canonical owner. Missing canonical APIs block migration; preserve consumers and feature coverage. Earlier proposed paths are inventories, not implementation approval. See `reconciliation/ACTUARIAL-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 12 controlling calendar boundary

Delegate temporal primitives, day counts, business-day adjustments, fiscal calendars, recurrence and financial schedules to Common Calendar. Earlier conflicting proposed paths are migration inventory only. See reconciliation/CALENDAR-DESIGN-COMPARISON.md. No Common changes authorised.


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


## Revision 25 checkpoint

Collective domain evidence is incomplete. See `reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md` for the provisional 16-package matrix and exact retrieval checkpoint. Preserve existing functionality; no final ownership transfer or deletion is authorized.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 27 — Accounting boundary

Apply `reconciliation/ACCOUNTING-DOMAIN-BOUNDARY.md` as the controlling reconciliation checkpoint. Interim numerical schedules are not ledger postings. Recognition, classification, consolidation policy and statement preparation remain Accounting responsibilities. Retain only unique pure numerical compositions after canonical delegation and equivalence verification.


## Revision 28 — Costing boundary (controlling)

See `reconciliation/COSTING-DOMAIN-BOUNDARY.md`. Preserve equivalent-unit, activity-based and job-settlement mathematical capabilities; compare variance and budgeted-cost overlaps before consolidation. Delegate generic allocation, regression, optimisation, discounting and valuation to canonical Common APIs. Costing owns policy and records; pure calculations receive explicit inputs and never access mutable domain state. No removal until parity is proven.


## Revision 29 — Taxation boundary

Tax kernels must not infer rates, exemptions or jurisdictions; rounding is an explicit caller parameter. See `reconciliation/TAXATION-DOMAIN-BOUNDARY.md` for evidence and verification gates. Prior trees remain migration inventories, not implementation authorisation.


## Revision 30 — Risk reconciliation

Risk estimates must carry uncertainty and explicit model inputs; never represent estimated loss as observed ledger Money. See `reconciliation/RISK-DOMAIN-BOUNDARY.md` for evidence and verification gates. All dispositions are provisional pending equivalence.


## Revision 31 — Analytics reconciliation

Metric definitions, data retrieval, entitlement checks and interpretation are forbidden in pure algorithms. Explicit missingness, units and uncertainty are required.

See `reconciliation/ANALYTICS-DOMAIN-BOUNDARY.md` for evidence, disposition and verification gates. All migration decisions remain conditional on equivalence.


## Revision 32 — Budgeting boundary

Missing actuals are not zero or estimated actuals. Undefined percentage variance must be typed explicitly; no policy thresholds embedded. See `reconciliation/BUDGETING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Existing inventories are not deletion authority.


## Revision 33 — Finance boundary (controlling)

Finance owns decision evidence and approvals. Pure functions return versioned results from immutable inputs, with explicit resource/cancellation contracts; no persistence or recommendations. See `reconciliation/FINANCE-DOMAIN-BOUNDARY.md`. All migrations conditional on equivalence; no deletion authorised.


## Revision 34 — Treasury reconciliation

Treasury inputs must include explicit currencies, observation provenance, dates, methodology and restrictions as numerical parameters; no external lookup or policy decision.

See `reconciliation/TREASURY-DOMAIN-BOUNDARY.md`. Migration requires equivalence and compatibility verification.


## Revision 35 — Reporting reconciliation

Reject report lifecycle, taxonomy parsing, serialization and submission responsibilities; accept explicit numerical contexts only. See `reconciliation/REPORTING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Earlier conflicting ownership proposals are subordinate to this boundary; migration remains conditional.


## Revision 36 — Payroll boundary

Payroll-related pure functions accept explicit remuneration facts, policies and cumulative snapshots; no stateful accumulation or posting.

See `reconciliation/PAYROLL-DOMAIN-BOUNDARY.md` for evidence and verification gates. No deletion authorised.


## Revision 37 — Investment reconciliation

Portfolio inputs must distinguish market-value weights, notional exposure and risk contribution; reject ambiguous bases and expose solver uncertainty.

See `reconciliation/INVESTMENT-DOMAIN-BOUNDARY.md`. All migrations conditional on equivalence; prior content retained as historical design evidence.


## Revision 38 — Audit boundary

Sampling kernels require explicit numerical inputs, methodology parameters and seed where applicable; reject invalid probabilities and unsupported methods. No evidence storage or audit conclusions. See `reconciliation/AUDIT-DOMAIN-BOUNDARY.md`.


## Revision 39 — Assets reconciliation

Asset-related numerical kernels accept explicit immutable inputs and policies; no asset register, schedule persistence, recognition, journal preparation or lifecycle decisions. Missing canonical APIs block migration.

See `reconciliation/ASSETS-DOMAIN-BOUNDARY.md` for controlling evidence, acceptance gates and unresolved ownership.


## Revision 40 — Automation boundary

See reconciliation/AUTOMATION-DOMAIN-BOUNDARY.md. Calculation functions accept explicit as-of dates, algorithm versions and numerical inputs; scheduling, retries, durable execution and workflow remain external. Cancellation must not yield fabricated success. No implicit clock or persistent task state. Verify trigger-independent results and partition-independent exact totals. Canonical delegation and equivalence gates remain open.


## Revision 41 — Banking boundary

Banking inputs must be explicit signed amounts, currency and snapshot context; no bank feeds, matching policies, reconciliation approvals or posting. Missing canonical APIs block migration. See `reconciliation/BANKING-DOMAIN-BOUNDARY.md`.


## Revision 42 — Catalogue boundary
See `reconciliation/CATALOGUE-DOMAIN-BOUNDARY.md` (relative to calculations root). Catalogue resolves commercial rules; pure calculations consume explicit resolved terms. Delegate generic discount, margin, markup, allocation and conversion mathematics to authoritative Common capabilities. Costing supplies cost basis. Retain specialised compositions only after uniqueness and equivalence verification. No product state, eligibility or price-list management.


## Revision 43 — Compliance reconciliation

No hardcoded regulatory thresholds or legal verdicts. Explicit versioned numerical inputs; missing data and zero denominators remain distinct. See `reconciliation/COMPLIANCE-DOMAIN-BOUNDARY.md` for evidence, acceptance gates and unresolved migration conditions.


## Revision 44 — Contracts boundary

Require explicit rates, dates, rounding and formula version. No settlement authorization, legal conclusions or covenant compliance decisions. See `reconciliation/CONTRACTS-DOMAIN-BOUNDARY.md` for evidence, disposition and acceptance gates.


## Revision 45 — Data boundary

See reconciliation/DATA-DOMAIN-BOUNDARY.md. Data owns dataset selection and transformation; delegate generic aggregation to Common. Retain only unique pure numerical composition. Require explicit missingness, compatible units/currencies, declared weights, precision and reduction order; reject incomplete results. No persistence or distributed orchestration. Migration requires canonical API and equivalence evidence.


## Revision 46 — Departmental boundary

Departmental numerical inputs must explicitly identify comparable measurement bases; missing is not zero. No organisational hierarchy or allocation policy in kernels.


## Revision 47 — Environmental reconciliation

Environmental inputs must supply factor, methodology, units, boundary and version explicitly. No policy selection, recognition or report composition.


## Revision 48 — Equity boundary

Equity inputs must explicitly distinguish voting and economic rights, share classes, fractional policy and applicable instrument terms. No inferred control, declarations or postings.


## Revision 49 — Human Resources reconciliation

Reject invalid decimal inputs; preserve exact fractional quantities and explicit time-zone/duration conventions. No entitlement or eligibility decisions.
See `reconciliation/HUMAN-RESOURCES-DOMAIN-BOUNDARY.md` for evidence and acceptance criteria.


## Revision 50 — Identity boundary

Pure functions shall accept explicit numeric inputs without identity lookups, credentials or beneficial ownership conclusions. See `reconciliation/IDENTITY-DOMAIN-BOUNDARY.md` for evidence and acceptance gates.


## Revision 51 — Insurance boundary

See `reconciliation/INSURANCE-DOMAIN-BOUNDARY.md`. Delegate actuarial pricing, claims development and life contingencies to Common Actuarial; generic probability to Statistics. Retain only demonstrably unique pure numerical compositions with explicit policy inputs. No insurance administration or recognition. Missing canonical APIs block migration; preserve existing interfaces until equivalence is proven.


## Revision 52 — Inventory boundary

Inventory allocation is a pure proposal over supplied immutable layers; insufficient quantity is explicit and quantity/cost conservation mandatory. No stock mutation or accounting eligibility decision.

See `reconciliation/INVENTORY-DOMAIN-BOUNDARY.md` (relative to Calculations root). Existing migration inventories remain conditional.


## Revision 53 — Invoicing reconciliation

Require explicit ordered discounts, tax basis, rounding policy and original historical inputs. Never infer tax eligibility or silently accept a cent discrepancy.

See `reconciliation/INVOICING-DOMAIN-BOUNDARY.md` for evidence, acceptance tests and migration gates.


## Revision 54 — Liabilities reconciliation

Liability formulas accept explicit dates, rates, payment timing and uncertainty; reject missing inputs and preserve exact Money boundaries. See `reconciliation/LIABILITIES-DOMAIN-BOUNDARY.md` for gates and evidence.


## Revision 55 — Logistics reconciliation

Preserve dimension-aware physical quantities and exact cost conservation; no dispatch or capacity reservation side effects. See `reconciliation/LOGISTICS-DOMAIN-BOUNDARY.md`.


## Revision 56 — Maintenance reconciliation

Reliability inputs require explicit exposure, censoring, units and model assumptions; zero failures do not establish perfect reliability. See `reconciliation/MAINTENANCE-DOMAIN-BOUNDARY.md`.


## Revision 57 — Manufacturing reconciliation

See `reconciliation/MANUFACTURING-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve existing job settlement and equivalent-unit mathematics; Costing owns methodology, Manufacturing owns production evidence. Delegate generic statistics, optimisation, units and monetary arithmetic. Require cost conservation, explicit completion bases, zero-denominator errors and deterministic residuals. Migration conditional on equivalence; no new Manufacturing package.


## Revision 58 — Multimodal reconciliation

See `reconciliation/MULTIMODAL-DOMAIN-BOUNDARY.md` relative to calculations root. Consume validated typed numerical inputs only; recognition confidence is not financial authorisation. Delegate generic calibration, uncertainty, parsing and units to Common. Arithmetic consistency is not authenticity or regulatory compliance. Preserve explicit errors for ambiguous or missing values and deterministic precision. No OCR or recognition engine in Calculations.


## Revision 59 — NPO reconciliation

See `reconciliation/NPO-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve specialised costing and variance mathematics; delegate generic allocation, ratios, discounting and statistics. SROI composition is conditional on unique responsibility and explicit assumptions. No independent fund balance, spending policy, recognition or consolidation authority. Require exact allocation conservation and explicit invalid denominators; migration conditional on equivalence.


## Revision 60 — Ownership reconciliation

See `reconciliation/OWNERSHIP-DOMAIN-BOUNDARY.md` relative to calculations root. Exact rational interests and Money replace authoritative binary floating point. Preserve unique dilution, settlement, merger and consolidation numerical compositions only after equivalence; delegate generic arithmetic and valuation. Verified ownership/control inputs required; no universal threshold, registry, legal control determination or posting. Cyclic models require explicit semantics and verified convergence.


## Revision 61 — Partnerships
Agreement-derived parameters and authoritative balances are explicit inputs; never infer goodwill entitlement, legal priority or accounting recognition. See `reconciliation/PARTNERSHIPS-DOMAIN-BOUNDARY.md`.


## Revision 62 — Payables
Reject unexplained over-allocation; accept explicit eligibility, capacity and rounding inputs; no settlement confirmation or policy lookup. See `reconciliation/PAYABLES-DOMAIN-BOUNDARY.md`.


## Revision 63 — Payments
Preserve gross, fee, refund, reserve and net numerical components separately; no confirmation, transfer, silent zero or implicit currency conversion. See `reconciliation/PAYMENTS-DOMAIN-BOUNDARY.md`.


## Revision 64 — Pensions
Pension inputs must carry explicit measurement basis, dates, signed components and precision; no recognition or scheme policy. See `reconciliation/PENSIONS-DOMAIN-BOUNDARY.md`.


## Revision 65 — Procurement
Explicit criteria weights, normalisation, units, currency and discount parameters; never select suppliers or infer eligibility. Missing observations are not zero. See `reconciliation/PROCUREMENT-DOMAIN-BOUNDARY.md`.


## Revision 66 — Projects
Require explicit baseline, comparable cost scope, as-of date and forecast assumptions. Undefined ratios are not zero; forecasts are not actuals. See `reconciliation/PROJECTS-DOMAIN-BOUNDARY.md`.


## Revision 67 — Public Finance
Require comparable fiscal scope, accounting basis, dates and provenance; missing ratios are not zero; no legal spending authority or universal thresholds. See `reconciliation/PUBLIC-FINANCE-DOMAIN-BOUNDARY.md`.


## Revision 68 — Purchases
Reject unknown movement semantics; distinguish trade and settlement discounts; never implement balance replay. See `reconciliation/PURCHASES-DOMAIN-BOUNDARY.md`.


## Revision 69 — Receivables
No silent zero, truncated aggregates, duplicate exposures or fabricated GL reconciliation; exact allocations. See `reconciliation/RECEIVABLES-DOMAIN-BOUNDARY.md`.


## Revision 70 — Sales
Preserve ordered discounts, explicit rounding and historical inputs; undefined denominators and missing observations are not zero. See `reconciliation/SALES-DOMAIN-BOUNDARY.md`.


## Revision 71 — Security
Checked arithmetic, typed failures, explicit convergence and privacy-preserving diagnostics; no authorization. See `reconciliation/SECURITY-DOMAIN-BOUNDARY.md`.


## Revision 72 — Trade
Explicit currency quote direction, eligible cost inputs and supplied duty parameters; no legal determinations. See `reconciliation/TRADE-DOMAIN-BOUNDARY.md`.


## Revision 73 — Transport
Validate physical dimensions, denominators, currency and observation scope; no silent missing-to-zero or truncation. See `reconciliation/TRANSPORT-DOMAIN-BOUNDARY.md`.


## Revision 74 — Workflow boundary

Workflow decisions are not numerical outputs. Explicit threshold comparison, exact proportions, empty population handling and immutable supplied inputs; delegate generic arithmetic and statistics. No process state or external actions.
See `reconciliation/WORKFLOW-DOMAIN-BOUNDARY.md`. OVL-116 and OVL-210 remain open.


## Revision 75 — Advisory disposition
No permanent Advisory mathematical kernel admitted. Preserve existing interfaces and functionality; candidate expansion rejected pending unique ownership evidence. See `reconciliation/ADVISORY-INTERNAL-RECONCILIATION.md` relative to Calculations root. Design-only migration; Common and Domains unchanged.


## Revision 76 — Assurance internal boundary
See `reconciliation/ASSURANCE-INTERNAL-RECONCILIATION.md`. Generic sampling, estimation and confidence bounds delegate to Common Statistics; Audit owns materiality, evidence, method selection and conclusions. Monetary-unit sampling and specialised projection are conditional candidates only; compare Advisory and canonical methods before admission. Preserve existing interfaces and tests until verified migration; no Common changes or finding closure.


## Revision 77 — internal Budgeting reconciliation
Budgeting inputs must explicitly identify baseline, activity, currency, scenario and cost model; no budget policy or forecast fallback. See `reconciliation/BUDGETING-INTERNAL-RECONCILIATION.md`. Migration and numerical equivalence pending.


## Revision 78 controlling capital valuation reconciliation
Delegate DCF, IRR, TVM, returns and appraisal mathematics to canonical Financial Mathematics and Valuation; preserve interfaces and prohibit duplicate fallback algorithms. Finance/Investment own decisions; Equity/Ownership own corporate events; Accounting owns recognition. See reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md for individual path dispositions and numerical vectors. No source migration authorised.


## Revision 79 — Cost Accounting internal reconciliation
Design-level retention supported for pure equivalent units, ABC and job settlement. Other specialist compositions remain conditional. Delegate generic allocation, optimisation, discounting and valuation; reconcile variance, target cost and margin duplicates before migration. Preserve existing interfaces and all features. See reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md. No source migration authorised.


## Revision 80 — Equity Payroll reconciliation
Conditional migration candidate; delegate actuarial, valuation and generic financial mathematics; Payroll, Equity, Ownership, Partnerships, Pensions and Accounting retain domain semantics. Compare pension duplicates and EPS composition before migration. No deletion or Common changes. See `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` relative to Calculations root for 29 path dispositions and acceptance vectors.


## Revision 81 — Group Accounting boundary
Conditional migration candidate. Accounting owns consolidation, recognition and eliminations; Common Valuation owns measurement, Actuarial owns pension models, Financial Mathematics owns reusable allocation and FX arithmetic. Compare duplicate pension, partnership, combination and goodwill paths before migration. Preserve all interfaces until verified parity. See `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` for all 29 path dispositions and numerical vectors. No Common changes or source deletion authorised.


## Revision 82 — IFRS internal boundary
IFRS is a conditional migration candidate. Delegate PV/EIR to Financial Mathematics, valuation to Valuation, actuarial models to Actuarial, credit risk assumptions to Risk; Accounting owns framework selection, recognition and measurement policy. Preserve existing interfaces and compare overlapping measurement formulas before migration. See `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` for individual path dispositions and acceptance vectors. No source migration or finding closure.


## Revision 83 — Market Risk reconciliation
Conditional retention of distinct financial loss compositions only; delegate generic statistics and valuation, preserve interfaces, Risk owns exposure models and Regulatory owns policy. Compare ECL, FX exposure and risk-return contracts before consolidation. See `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` for individual dispositions and acceptance vectors. No source migration authorised.


## Revision 84 — Performance Measures internal boundary
Performance Measures is a conditional migration candidate. Delegate generic ratios, weighting, FX and NRV to canonical Common owners; reconcile profit, throughput and inventory indicators with existing Cost Accounting and Ratios Statements. Analytics owns KPI semantics and interpretation; Accounting owns recognition. Preserve all interfaces until equivalence and consumer migration are verified. See reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md. No source deletion or Common changes authorised.


## Revision 85 — Ratios Statements boundary
Conditional migration only; generic ratios and growth delegate to Financial Mathematics, trend methods to Statistics. Accounting owns statements and consolidation, Reporting presentation, Analytics interpretation, Ledger Core recorded balances. No independent ledger replay or classification. Explicit denominator, period, currency, scope and snapshot; missing distinct from zero; no implicit annualisation. Preserve consumers pending parity. See `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md`.


## Revision 86 — Reporting boundary
Reporting is a conditional migration candidate; no permanent residual approved. Report assembly, XBRL, disclosure and policy remain outside Calculations. Delegate generic sums, ratios and conversions; cross-footing is conditional on uniqueness. ESG methodology belongs to Environmental; project measurement methodology to Projects. Preserve existing interfaces and block migration on missing canonical APIs. See `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` for all 20 path dispositions and numerical vectors. No finding closed.


## Revision 87 — tax boundary
Taxation owns statutory decisions; only unique pure tax compositions over supplied parameters are conditional retention candidates. Delegate generic arithmetic, valuation and allocation. Preserve interfaces pending equivalence; no competing group tax, tax risk or deferred tax engine. See `reconciliation/TAX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No source migration or finding closure authorised.


## Revision 88 — Tax Reporting boundary
Tax Reporting is a conditional migration candidate. Taxation owns statutory determination, Accounting owns current/deferred recognition and reconciliation semantics, Reporting owns XBRL. Delegate reusable ratios, exact arithmetic and dates to canonical Common interfaces. Compare Tax specialist compositions before retaining any numerical residual. Preserve existing interfaces until parity and consumer migration; no fallback, deletion or finding closure. See `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` (Calculations root) for all 20 path dispositions and acceptance vectors.


## Revision 89 — Treasury FX boundary
Conditional retention of unique funding gaps, liquidity buckets, repricing gaps and hedge residual/effectiveness compositions only. Delegate FX, pricing, generic statistics and interest arithmetic; Treasury/Risk/Accounting own policies. See `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No migration or finding closure authorised.


## Revision 90 — variance reconciliation
Variance is a conditional specialist retention candidate; one canonical owner per decomposition, no parallel labour/material/overhead formulas. Costing and Budgeting own standards and baselines; Common owns generic mathematics. Explicit sign, interaction, units, rounding and conservation contracts required. See `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` relative to Calculations root. All 16 internal package design reviews complete; final consolidation pending. No source migration authorised.


## Revision 91 — Cross-package authority
See `reconciliation/CROSS-PACKAGE-MATHEMATICAL-AUTHORITY.md`. Conditional target only; no source removal until API and consumer parity.

- Material, labour, overhead variance: variance. Costing supplies standards; actual-minus-standard; preserve legacy wrappers.
- Sales price-volume-mix: variance. Explicit interaction convention; reconcile total.
- Equivalent units, ABC, job settlement: cost_accounting. Preserve settle/JobSettlement; quantity and cost conservation.
- Margins, ratios, growth: Common Financial Mathematics. Domain supplies definitions; zero denominator typed undefined.
- NPV, IRR, discounting, effective interest: Common Financial Mathematics. Multiple roots explicit; dated cash flows and zero rate.
- Option and derivative pricing: Common Valuation. Model/version and inputs explicit.
- Forecasting, sampling, regression, quantiles: Common Statistics. Preserve method, weighting and uncertainty.
- Financial VaR/ES composition: market_risk. Delegate quantiles; loss sign and tail convention explicit.
- Credit loss composition: market_risk candidate. Risk supplies PD/LGD/EAD; Valuation measurement; Accounting recognition.
- FX observations and conversion: Common Market Data / Financial Mathematics. No missing-rate unity; quote direction and snapshot.
- Liquidity ladder, funding gap, residual hedge: treasury_fx. Treasury supplies cash eligibility, maturity and scenario.
- Pension models: Common Actuarial. Accounting roll-forward policy; preserve both interfaces until parity.
- Partnership allocations and dilution: Common allocation / Ownership / Partnerships. Rights and entitlements supplied; no inferred control.
- Progressive bands, compound VAT: tax. Taxation supplies rules, order and rounding; no statutory defaults.
- Tax provisions, deferred tax, group tax: Taxation / Accounting. Delegate tax arithmetic; no recognition in Calculations.
- Consolidation, goodwill, interim, segments: Accounting / Reporting. No independent balances or policy; delegate arithmetic.
- NRV, impairment, fair value: Common Valuation / Accounting. Measurement vs recognition distinct.
- XBRL and report construction: Reporting. No serialization or taxonomy engine in Calculations.
- ESG factors and physical measures: Environmental / Common Units. Factor version and dimensions explicit.
- Audit-specific sampling and projection: Audit / Common Statistics. Specialised residual candidate only if no equivalent API.


## Revision 92 — Capability interface inventory
See `reconciliation/CAPABILITY-PUBLIC-API-INVENTORY.md` relative to the Calculations root. Proposed contracts are not verified Rust signatures. Preserve all legacy capabilities pending canonical API and consumer parity evidence.


## Revision 93 — Conditional target directory architecture

See `reconciliation/TARGET-DIRECTORY-ARCHITECTURE.md` (relative to calculations root) for the proposed file-level structure. Earlier trees remain migration evidence; no deletion or source change authorised. 


## Revision 94 — Numerical and dependency contracts

See `reconciliation/DEPENDENCY-NUMERICAL-CONTRACTS.md` relative to Calculations root for all 21 operation contracts, formulas, preconditions and acceptance vectors. These supersede conflicting proposed numerical contracts; historical evidence remains preserved. No source migration authorised.


## Revision 95 migration gate
See `reconciliation/FEATURE-PRESERVING-MIGRATION.md` for 397 unique path records. No deletion or relocation until symbol-level destination, parity, consumer builds and approval are established. Proposed-only paths are not legacy implementations. Missing canonical APIs block migration.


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


## Revision 106 controlling consolidation
See `reconciliation/MASTER-ARCHITECTURE-CONSOLIDATION.md` (relative to Calculations root) for conflict precedence, protected residuals and migration sequencing. Five conditional retention candidates; 80 proposed files (19/18/14/16/13 for cost_accounting/variance/market_risk/treasury_fx/tax), 21 proposed operations, 397 migration records, 300 design-reviewed findings, zero closed. No source changes or deletion authorised.


## Revision 107 readiness decision
See reconciliation/IMPLEMENTATION-READINESS-ASSESSMENT.md (relative to Calculations root). Design assessment complete; implementation and release gates remain blocked pending source, canonical API, numerical tests, consumer and rollback evidence. All 300 findings remain open. No retirement authorised.


## TRUST design upgrade: implementation handoff

Vimbai Common owns exact value and unit semantics. Calculations remains consumer-independent and pure; no calculation result establishes ledger posting, payment or policy approval.

See [repository adoption and verification](../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.
