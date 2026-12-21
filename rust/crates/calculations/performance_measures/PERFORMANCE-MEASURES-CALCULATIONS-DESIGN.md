## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Capital budgeting, bonds, returns, growth, inflation arithmetic. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Analytics / Costing / Accounting. Common ownership review: financial_math, statistics, valuation, units. scorecards and controls relocate; NRV measurement delegates to valuation where covered; recognition belongs to Accounting. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## performance_measures

Performance formulas; Analytics owns workflows and Accounting owns authoritative measures.

Existing paths (inventory only; not approved ownership):

```text
performance_measures/Cargo.toml
performance_measures/src/lib.rs
performance_measures/src/controls.rs
performance_measures/src/fx.rs
performance_measures/src/inventory.rs
performance_measures/src/profit.rs
performance_measures/src/realizable.rs
performance_measures/src/scorecard.rs
performance_measures/src/tests.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
performance_measures/src/profitability/mod.rs
performance_measures/src/profitability/economic_value_added.rs
performance_measures/src/profitability/residual_income.rs
performance_measures/src/profitability/return_on_capital.rs
performance_measures/src/productivity/mod.rs
performance_measures/src/productivity/labour.rs
performance_measures/src/productivity/capital.rs
performance_measures/src/productivity/resource_efficiency.rs
performance_measures/src/operational/mod.rs
performance_measures/src/operational/utilization.rs
performance_measures/src/operational/throughput.rs
performance_measures/src/operational/efficiency.rs
performance_measures/tests/measure_vectors.rs
performance_measures/tests/dimensional_consistency.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Specialist indicator arithmetic.

Excluded or delegated: Analytics owns interpretation and KPI definitions; Common owns generic ratios; Accounting supplies recognised values.

| Candidate file | Required disposition before implementation |
|---|---|
| `performance_measures/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/controls.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/fx.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/inventory.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/profit.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/realizable.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/scorecard.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/tests.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/profitability/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/profitability/economic_value_added.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `performance_measures/src/profitability/residual_income.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `performance_measures/src/profitability/return_on_capital.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `performance_measures/src/productivity/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/productivity/labour.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/productivity/capital.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/productivity/resource_efficiency.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/operational/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/operational/utilization.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/operational/throughput.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `performance_measures/src/operational/efficiency.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |

Acceptance: deterministic repeatability; no I/O or domain-state dependency; canonical algorithm parity; explicit invalid-input tests; consumer migration evidence; no accounting or regulatory decision in output. Status: proposed, source-level verification pending.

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

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only. Use classified observations; benchmarking belongs to Analytics. See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume classified observations; Analytics owns performance interpretation.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Delegate return and yield mathematics to Financial Mathematics.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Delegate statistical and financial mathematics; preserve observation provenance.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Separate mathematical metrics from mandated disclosures.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Preserve compound dimensions and denominator semantics.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate reusable returns and statistics; assess unique compositions.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Analytics, Departmental design documents at pinned commit. Analytics owns interpretation and benchmarking; generic statistics delegated; no independent budget or accounting facts.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 31 — Analytics reconciliation

Separate KPI definitions from weighted scoring; validate weights, missing observations and directionality. Reuse canonical profit and turnover arithmetic.

See `reconciliation/ANALYTICS-DOMAIN-BOUNDARY.md` for evidence, disposition and verification gates. All migration decisions remain conditional on equivalence.


## Revision 42 — Catalogue boundary
See `reconciliation/CATALOGUE-DOMAIN-BOUNDARY.md` (relative to calculations root). Catalogue resolves commercial rules; pure calculations consume explicit resolved terms. Delegate generic discount, margin, markup, allocation and conversion mathematics to authoritative Common capabilities. Costing supplies cost basis. Retain specialised compositions only after uniqueness and equivalence verification. No product state, eligibility or price-list management.


## Revision 45 — Data boundary

See reconciliation/DATA-DOMAIN-BOUNDARY.md. Data owns dataset selection and transformation; delegate generic aggregation to Common. Retain only unique pure numerical composition. Require explicit missingness, compatible units/currencies, declared weights, precision and reduction order; reject incomplete results. No persistence or distributed orchestration. Migration requires canonical API and equivalence evidence.


## Revision 46 — Departmental boundary

Analytics owns benchmarking semantics; Statistics owns generic methods. Departmental membership and KPI thresholds are external inputs, not calculation policies.


## Revision 55 — Logistics reconciliation

Delivery and utilisation metrics require explicit eligibility, windows and capacity; empty denominators undefined. See `reconciliation/LOGISTICS-DOMAIN-BOUNDARY.md`.


## Revision 56 — Maintenance reconciliation

Distinguish inherent, achieved and operational availability; delegate generic ratios and statistical models. See `reconciliation/MAINTENANCE-DOMAIN-BOUNDARY.md`.


## Revision 57 — Manufacturing reconciliation

See `reconciliation/MANUFACTURING-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve existing job settlement and equivalent-unit mathematics; Costing owns methodology, Manufacturing owns production evidence. Delegate generic statistics, optimisation, units and monetary arithmetic. Require cost conservation, explicit completion bases, zero-denominator errors and deterministic residuals. Migration conditional on equivalence; no new Manufacturing package.


## Revision 59 — NPO reconciliation

See `reconciliation/NPO-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve specialised costing and variance mathematics; delegate generic allocation, ratios, discounting and statistics. SROI composition is conditional on unique responsibility and explicit assumptions. No independent fund balance, spending policy, recognition or consolidation authority. Require exact allocation conservation and explicit invalid denominators; migration conditional on equivalence.


## Revision 65 — Procurement
Weighted bid scores delegate generic mathematics; no tender criteria or supplier eligibility policy. See `reconciliation/PROCUREMENT-DOMAIN-BOUNDARY.md`.


## Revision 66 — Projects
Evaluate earned value composition candidate against existing ratio and variance authorities; SV is budget-value units, not days. See `reconciliation/PROJECTS-DOMAIN-BOUNDARY.md`.


## Revision 70 — Sales
Distinguish gross margin from markup and delegate generic ratios. See `reconciliation/SALES-DOMAIN-BOUNDARY.md`.


## Revision 73 — Transport
Transport defines utilisation and empty-distance populations; delegate generic ratios. See `reconciliation/TRANSPORT-DOMAIN-BOUNDARY.md`.


## Revision 74 — Workflow boundary

Workflow owns task eligibility, completion semantics and process metrics. Delegate generic weighted completion and duration statistics; do not add workflow metric engine.
See `reconciliation/WORKFLOW-DOMAIN-BOUNDARY.md`. OVL-116 and OVL-210 remain open.


## Revision 79 — Cost Accounting internal reconciliation
Design-level retention supported for pure equivalent units, ABC and job settlement. Other specialist compositions remain conditional. Delegate generic allocation, optimisation, discounting and valuation; reconcile variance, target cost and margin duplicates before migration. Preserve existing interfaces and all features. See reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md. No source migration authorised.


## Revision 84 — Performance Measures internal boundary
Performance Measures is a conditional migration candidate. Delegate generic ratios, weighting, FX and NRV to canonical Common owners; reconcile profit, throughput and inventory indicators with existing Cost Accounting and Ratios Statements. Analytics owns KPI semantics and interpretation; Accounting owns recognition. Preserve all interfaces until equivalence and consumer migration are verified. See reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md. No source deletion or Common changes authorised.


## Revision 85 — Ratios Statements boundary
Conditional migration only; generic ratios and growth delegate to Financial Mathematics, trend methods to Statistics. Accounting owns statements and consolidation, Reporting presentation, Analytics interpretation, Ledger Core recorded balances. No independent ledger replay or classification. Explicit denominator, period, currency, scope and snapshot; missing distinct from zero; no implicit annualisation. Preserve consumers pending parity. See `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md`.


## Revision 86 — Reporting boundary
Reporting is a conditional migration candidate; no permanent residual approved. Report assembly, XBRL, disclosure and policy remain outside Calculations. Delegate generic sums, ratios and conversions; cross-footing is conditional on uniqueness. ESG methodology belongs to Environmental; project measurement methodology to Projects. Preserve existing interfaces and block migration on missing canonical APIs. See `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` for all 20 path dispositions and numerical vectors. No finding closed.


## Revision 90 — variance reconciliation
Variance is a conditional specialist retention candidate; one canonical owner per decomposition, no parallel labour/material/overhead formulas. Costing and Budgeting own standards and baselines; Common owns generic mathematics. Explicit sign, interaction, units, rounding and conservation contracts required. See `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` relative to Calculations root. All 16 internal package design reviews complete; final consolidation pending. No source migration authorised.


## Revision 132 source evidence
# Source reconciliation 132 — Performance Measures
Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Repository context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Eight files retrieved to EOF; targeted inspection, not exhaustive semantic review.

| Source | Blob SHA | Required design correction |
|---|---|---|
| controls.rs | 9b8b12ca990680945fbcf30bfbac3776e6632fb8 | Audit owns deficiency classification; fixed 5% boundary is policy. Validate sample and exception counts. |
| fx.rs | 312bca9e0d0f4cda64a35d2766563a810533430f | Canonical Market Data and Financial Math; remove fixed 0.002 hedge cost; reconcile Treasury FX duplicate. |
| inventory.rs | 40d3d29c5a45b36d465ceb8affb33968815a8697 | Preserve exact Money and costing methods; reject malformed or absent cost/quantity rather than zero; explicit method and chronology. |
| profit.rs | a02aa8cd154a6cfc450ad20d49e9b8cff50207e4 | Canonical margin and aggregation; validate years and denominator; Taxation supplies tax treatment. |
| realizable.rs | dbeb1ed9ad9290453089ea6afdf46efea6dd78a1 | Common Valuation owns NRV, scrap and residual models; reject invalid money and checked year conversion. |
| scorecard.rs | 1a83ac6e95fa8fc4e3ff82cc07ee6b0dd9cf5d07 | Analytics supplies perspectives, weights and thresholds; no fixed divisor four; undefined zero weight. |
| lib.rs | aa616326dbfc8c4b42f3d4f842d501213f92231e | Preserve exports; detailed consumer review pending. |
| tests.rs | 82fca7b88f2332549a67ad10b495ecbd999680b9 | Preserve tests; detailed test review and execution pending. |

Fixtures: opening 100 x 10 plus purchase 100 x 14, sale 120: FIFO cost 1280 closing 1120; weighted average cost 1440 closing 960; both conserve 2400. Three equally weighted perspective scores 90,80,70 yield 80, not 60. Missing cost differs from zero cost. No recognition, posting or policy in Calculations. Inventory costing remains protected pending canonical API and consumer equivalence; no deletion authorised. OVL-065,066,069,073,079,080,116,210 remain open. Performance Measures 8/8; overall 143/179; 0/300 findings closed. No Rust tests or repository edits.


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns performance measurement policies.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Observed pinned source `rust/crates/calculations/performance_measures/src/inventory.rs:108` (`pub struct ValuationResult {`): The inventory calculation module declares valuation result separately from request and input purchase/sale records.

Revision 55 source observation at 2187ba166dcc (blob 3f40ab2fecb4d706af972ea2b7924170b1bffeda): The crate describes scorecard, profit, FX, controls and valuation as calculations.
Proposed qualified behavior: Label analytical outputs, basis and source versions; neither control score nor simulated profit advances an operative state.

Reconciliation rule: Retain inventory quantity basis, method identifier and source record cut with result metadata; calculation cannot establish physical inventory or posted valuation.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
performance measurement policies
   ↓
qualified planning and reporting consumers
```

# Scalability

No semantic limit is imposed on qualified budget lines, input buckets or revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Compare two mock valuation results with equal amounts but different lot references; preserve distinct provenance and no stock acceptance or posting qualification.

Proposed acceptance IDs BPX09, BPX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]