## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Multi-currency financial arithmetic, allocation, ratios; Cost of capital, fees, curves, probability-weighted financial arithmetic, depreciation, alternative finance. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Costing / Accounting. Common ownership review: financial_math, units, statistics. cost allocation policy and job costing relocate; cost of capital delegates; variance shares one canonical owner. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## cost_accounting

Costing mathematics; Costing owns cost objects and policy; delegate variance.

Existing paths (inventory only; not approved ownership):

```text
cost_accounting/Cargo.toml
cost_accounting/src/lib.rs
cost_accounting/src/absorption.rs
cost_accounting/src/activity_based.rs
cost_accounting/src/actual_cost.rs
cost_accounting/src/budgeted_cost.rs
cost_accounting/src/cost_accounting_core.rs
cost_accounting/src/cost_centre.rs
cost_accounting/src/cost_of_capital.rs
cost_accounting/src/equivalent_units.rs
cost_accounting/src/job_costing.rs
cost_accounting/src/labour_variance.rs
cost_accounting/src/lifecycle.rs
cost_accounting/src/limiting_factor.rs
cost_accounting/src/make_or_buy.rs
cost_accounting/src/margin_safety.rs
cost_accounting/src/marginal.rs
cost_accounting/src/material_variance.rs
cost_accounting/src/order_acceptance.rs
cost_accounting/src/overhead.rs
cost_accounting/src/overhead_apportionment.rs
cost_accounting/src/overhead_variance.rs
cost_accounting/src/prime_cost.rs
cost_accounting/src/standard_cost.rs
cost_accounting/src/target_cost.rs
cost_accounting/src/target_costing.rs
cost_accounting/src/throughput.rs
cost_accounting/src/total_production_cost.rs
cost_accounting/src/wire.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
cost_accounting/src/process_costing/mod.rs
cost_accounting/src/process_costing/fifo.rs
cost_accounting/src/process_costing/weighted_average.rs
cost_accounting/src/process_costing/normal_loss.rs
cost_accounting/src/process_costing/abnormal_loss.rs
cost_accounting/src/joint_products/mod.rs
cost_accounting/src/joint_products/physical_units.rs
cost_accounting/src/joint_products/sales_value.rs
cost_accounting/src/joint_products/net_realizable_value.rs
cost_accounting/src/capacity/mod.rs
cost_accounting/src/capacity/idle_capacity.rs
cost_accounting/src/capacity/practical_capacity.rs
cost_accounting/src/optimization/mod.rs
cost_accounting/src/optimization/product_mix.rs
cost_accounting/src/optimization/constraint_models.rs
cost_accounting/src/optimization/relevant_cost.rs
cost_accounting/tests/allocation_conservation.rs
cost_accounting/tests/process_costing.rs
cost_accounting/tests/variance_consistency.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Cost allocation and process arithmetic.

Excluded or delegated: Costing owns cost objects, methods and allocation policy; Inventory owns stock facts; Accounting owns inventory measurement policy; Variance owns variance formulas.

| Candidate file | Required disposition before implementation |
|---|---|
| `cost_accounting/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/absorption.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/activity_based.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/actual_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/budgeted_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/cost_accounting_core.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/cost_centre.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/cost_of_capital.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/equivalent_units.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/job_costing.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/labour_variance.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/lifecycle.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/limiting_factor.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/make_or_buy.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/margin_safety.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/marginal.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/material_variance.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/order_acceptance.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/overhead.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/overhead_apportionment.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/overhead_variance.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/prime_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/standard_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/target_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/target_costing.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/throughput.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/total_production_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/wire.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/process_costing/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/process_costing/fifo.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `cost_accounting/src/process_costing/weighted_average.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `cost_accounting/src/process_costing/normal_loss.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/process_costing/abnormal_loss.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/joint_products/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/joint_products/physical_units.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/joint_products/sales_value.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/joint_products/net_realizable_value.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `cost_accounting/src/capacity/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/capacity/idle_capacity.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/capacity/practical_capacity.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/optimization/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/optimization/product_mix.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `cost_accounting/src/optimization/constraint_models.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `cost_accounting/src/optimization/relevant_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |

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

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only. Consume cost-object classifications; allocation arithmetic delegates to canonical mathematics. See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.

Package-specific requirement: Consume construction and service contract terms; Costing owns cost attribution.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Delegate monetary rounding and allocation arithmetic; preserve residual reconciliation.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume production and transformation measurements; Costing owns cost allocation policy.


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

Package action: Delegate inventory costing policy to Costing/Accounting.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Separate completion-weighted quantities, FIFO and weighted-average equivalent-unit formulas from production costing policy; preserve all cases until owner and equivalence are verified.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Compare equivalent-unit and cost compositions against Costing; no independent Money or allocation.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Costing design documents at pinned commit. Section 1.3 explicitly assigns pure costing mathematics to this package. Candidate retention: equivalent units, labour/material/overhead variance and job settlement; delegate generic allocation and cost of capital.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 28 — Costing boundary (controlling)

See `reconciliation/COSTING-DOMAIN-BOUNDARY.md`. Preserve equivalent-unit, activity-based and job-settlement mathematical capabilities; compare variance and budgeted-cost overlaps before consolidation. Delegate generic allocation, regression, optimisation, discounting and valuation to canonical Common APIs. Costing owns policy and records; pure calculations receive explicit inputs and never access mutable domain state. No removal until parity is proven.


## Revision 32 — Budgeting boundary

Compare flexible-budget and production variance formulas with variance package before choosing a single implementation. See `reconciliation/BUDGETING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Existing inventories are not deletion authority.


## Revision 33 — Finance boundary (controlling)

Preserve specialised operational decision formulas consumed by Finance; supply constraints and assumptions explicitly, delegate generic solvers. See `reconciliation/FINANCE-DOMAIN-BOUNDARY.md`. All migrations conditional on equivalence; no deletion authorised.


## Revision 39 — Assets reconciliation

Retain unique equivalent-unit and production-cost mathematics, not inventory layer state or asset schedules. Test cost conservation and exact allocation residuals.

See `reconciliation/ASSETS-DOMAIN-BOUNDARY.md` for controlling evidence, acceptance gates and unresolved ownership.


## Revision 42 — Catalogue boundary
See `reconciliation/CATALOGUE-DOMAIN-BOUNDARY.md` (relative to calculations root). Catalogue resolves commercial rules; pure calculations consume explicit resolved terms. Delegate generic discount, margin, markup, allocation and conversion mathematics to authoritative Common capabilities. Costing supplies cost basis. Retain specialised compositions only after uniqueness and equivalence verification. No product state, eligibility or price-list management.


## Revision 46 — Departmental boundary

Costing owns departmental allocation rules. Delegate generic allocation to Common; conserve source amounts and expose residuals.


## Revision 49 — Human Resources reconciliation

Consume approved labour quantities and rates; Costing owns allocation policy. No duplicate HR or payroll engine.
See `reconciliation/HUMAN-RESOURCES-DOMAIN-BOUNDARY.md` for evidence and acceptance criteria.


## Revision 52 — Inventory boundary

Preserve equivalent units, ABC, standard costing and production cost formulas. Reconcile FIFO/LIFO/weighted-average ownership before migration; test partial consumption and residual conservation.

See `reconciliation/INVENTORY-DOMAIN-BOUNDARY.md` (relative to Calculations root). Existing migration inventories remain conditional.


## Revision 55 — Logistics reconciliation

Freight and handling allocations consume explicit Costing drivers; conserve totals and reconcile generic allocation with Common. See `reconciliation/LOGISTICS-DOMAIN-BOUNDARY.md`.


## Revision 56 — Maintenance reconciliation

Maintenance cost allocation must conserve supplied costs and rounding residuals; Costing owns policy. See `reconciliation/MAINTENANCE-DOMAIN-BOUNDARY.md`.


## Revision 57 — Manufacturing reconciliation

See `reconciliation/MANUFACTURING-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve existing job settlement and equivalent-unit mathematics; Costing owns methodology, Manufacturing owns production evidence. Delegate generic statistics, optimisation, units and monetary arithmetic. Require cost conservation, explicit completion bases, zero-denominator errors and deterministic residuals. Migration conditional on equivalence; no new Manufacturing package.


## Revision 59 — NPO reconciliation

See `reconciliation/NPO-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve specialised costing and variance mathematics; delegate generic allocation, ratios, discounting and statistics. SROI composition is conditional on unique responsibility and explicit assumptions. No independent fund balance, spending policy, recognition or consolidation authority. Require exact allocation conservation and explicit invalid denominators; migration conditional on equivalence.


## Revision 65 — Procurement
Costing owns landed cost determination; preserve specialised allocation arithmetic, enforce exact conservation and reject incompatible units. See `reconciliation/PROCUREMENT-DOMAIN-BOUNDARY.md`.


## Revision 66 — Projects
Preserve settle/JobSettlement and exact allocation conservation; Costing owns project cost determination. See `reconciliation/PROJECTS-DOMAIN-BOUNDARY.md`.


## Revision 68 — Purchases
Use supplied acquisition cost components and historical return valuation; conserve allocations. See `reconciliation/PURCHASES-DOMAIN-BOUNDARY.md`.


## Revision 70 — Sales
Costing supplies authoritative cost and margin basis; preserve historical return costs. See `reconciliation/SALES-DOMAIN-BOUNDARY.md`.


## Revision 72 — Trade
Preserve unique landed-cost composition and allocation only; Costing owns methodology and eligible cost evidence. See `reconciliation/TRADE-DOMAIN-BOUNDARY.md`.


## Revision 73 — Transport
Costing owns journey cost methodology; preserve only unique allocation and cost compositions. See `reconciliation/TRANSPORT-DOMAIN-BOUNDARY.md`.


## Revision 77 — internal Budgeting reconciliation
Compare flexible cost models and activity drivers with Variance; no competing budget engine. See `reconciliation/BUDGETING-INTERNAL-RECONCILIATION.md`. Migration and numerical equivalence pending.


## Revision 79 — Cost Accounting internal reconciliation
Design-level retention supported for pure equivalent units, ABC and job settlement. Other specialist compositions remain conditional. Delegate generic allocation, optimisation, discounting and valuation; reconcile variance, target cost and margin duplicates before migration. Preserve existing interfaces and all features. See reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md. No source migration authorised.


## Revision 84 — Performance Measures internal boundary
Performance Measures is a conditional migration candidate. Delegate generic ratios, weighting, FX and NRV to canonical Common owners; reconcile profit, throughput and inventory indicators with existing Cost Accounting and Ratios Statements. Analytics owns KPI semantics and interpretation; Accounting owns recognition. Preserve all interfaces until equivalence and consumer migration are verified. See reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md. No source deletion or Common changes authorised.


## Revision 90 — variance reconciliation
Variance is a conditional specialist retention candidate; one canonical owner per decomposition, no parallel labour/material/overhead formulas. Costing and Budgeting own standards and baselines; Common owns generic mathematics. Explicit sign, interaction, units, rounding and conservation contracts required. See `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` relative to Calculations root. All 16 internal package design reviews complete; final consolidation pending. No source migration authorised.


## Revision 91 — Cross-package authority
See `reconciliation/CROSS-PACKAGE-MATHEMATICAL-AUTHORITY.md`. Conditional target only; no source removal until API and consumer parity.

- Material, labour, overhead variance: variance. Costing supplies standards; actual-minus-standard; preserve legacy wrappers.
- Equivalent units, ABC, job settlement: cost_accounting. Preserve settle/JobSettlement; quantity and cost conservation.


## Revision 92 — Capability interface inventory
See `reconciliation/CAPABILITY-PUBLIC-API-INVENTORY.md` relative to the Calculations root. Proposed contracts are not verified Rust signatures. Preserve all legacy capabilities pending canonical API and consumer parity evidence.


## Revision 93 — Conditional target directory architecture

See `reconciliation/TARGET-DIRECTORY-ARCHITECTURE.md` (relative to calculations root) for the proposed file-level structure. Earlier trees remain migration evidence; no deletion or source change authorised. 

- `cost_accounting/Cargo.toml`: Existing package identity and canonical dependencies
- `cost_accounting/src/lib.rs`: Public exports; forbid unsafe code
- `cost_accounting/src/error.rs`: Package-specific typed errors wrapping Common errors
- `cost_accounting/src/types.rs`: Operation-specific inputs and outputs; reuse Common primitives
- `cost_accounting/tests/vectors.rs`: Reference numerical vectors
- `cost_accounting/tests/properties.rs`: Conservation, determinism and invalid inputs
- `cost_accounting/tests/compatibility.rs`: Legacy API differential tests
- `cost_accounting/src/process/mod.rs`: Module exports; no independent algorithms
- `cost_accounting/src/process/equivalent_units.rs`: equivalent units; pure composition only
- `cost_accounting/src/process/weighted_average.rs`: weighted average; pure composition only
- `cost_accounting/src/process/fifo.rs`: fifo; pure composition only
- `cost_accounting/src/allocation/mod.rs`: Module exports; no independent algorithms
- `cost_accounting/src/allocation/activity_allocation.rs`: activity allocation; pure composition only
- `cost_accounting/src/allocation/joint_cost_allocation.rs`: joint cost allocation; pure composition only
- `cost_accounting/src/settlement/mod.rs`: Module exports; no independent algorithms
- `cost_accounting/src/settlement/job_settlement.rs`: job settlement; pure composition only
- `cost_accounting/src/capacity/mod.rs`: Module exports; no independent algorithms
- `cost_accounting/src/capacity/overhead_absorption.rs`: overhead absorption; pure composition only
- `cost_accounting/src/compat/mod.rs`: Temporary forwarding adapters; no new formulas


## Revision 94 — Numerical and dependency contracts

See `reconciliation/DEPENDENCY-NUMERICAL-CONTRACTS.md` relative to Calculations root for all 21 operation contracts, formulas, preconditions and acceptance vectors. These supersede conflicting proposed numerical contracts; historical evidence remains preserved. No source migration authorised.


## Revision 122 source evidence

See `reconciliation/SOURCE-RECONCILIATION-122.md` (relative to Calculations root). Canonical delegation and feature-preserving migration gates remain mandatory.


## Revision 123 — source reconciliation

absorption: consolidate product unit cost and absorption rate with overhead; zero base is undefined. actual_cost: actual materials/labour and budget comparisons delegate generic arithmetic and variance. budgeted_cost: flexible budget uses unit cost times output; reconcile fixed/variable components and explicit tolerance for percentage totals. cost_accounting_core: job overhead hours times rate and standard cost variances overlap job_costing and variance. cost_centre: creation, lookup and summary ownership belongs to Costing. cost_of_capital: standard_rates requires authoritative supplied assumptions, inspect body before migration. lifecycle: annual equivalent must distinguish simple average from discounted equivalent annual cost. limiting_factor: greedy contribution per factor only valid under explicit constraints; reject invalid resource quantities. make_or_buy: relevant-cost arithmetic only, no procurement decisions. margin_safety: fixed 20/10 percent classifications belong to domain policy; undefined zero revenue. marginal: contribution math only, Accounting owns statements. material_variance: standard-minus-actual convention conflicts with other modules; preserve legacy adapter and canonical explicit convention. order_acceptance: relevant cost and opportunity cost composition, domain decides acceptance; verify fixed cost treatment. overhead: unify absorption bases and signed residual; zero base undefined. overhead_variance: capacity and comprehensive decomposition delegate Variance. prime_cost: exact accumulation, zero units undefined. standard_cost: shared multiplication and variance; interpretation outside. throughput: greedy constrained production and integer conversion require explicit integrality, bounds and optimality conditions; retain specialist composition candidate. total_production_cost: reconcile aggregation with Common and existing costing operations. wire: preserve all public JSON wrappers until consumer migration; detailed wrapper inventory pending. lib: preserve module contracts. Joint allocation remains protected candidate, not established by this batch.


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns cost accounting pure calculations.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `rust/crates/calculations/cost_accounting/src/absorption.rs:10` (`pub struct ProductCostOutput {`): The cost calculation module declares a typed product-cost output independently of overhead absorption and other calculation functions.

Revision 52 source observation at 2187ba166dcc (blob 29d64ea207fd0114a9cbcec2559a12bc64c4d38a): Cost accounting calculations are separate from data writes in Costing and Accounting.
Proposed readiness behavior: Keep owner evidence outside pure math; qualify exact input basis and methods only under approved revision.

Reconciliation rule: Retain cost basis, allocation edition and quantity-unit reference alongside calculated cost output; computed amount is not a persisted inventory valuation.

# Integration

```text
authorized operational facts and source evidence
   ↓
cost accounting pure calculations
   ↓
qualified operation, costing and accounting owners
```

# Scalability

No semantic limit is imposed on eligible lots, equipment, jobs or measured outputs. Enforce scoped resource budgets.

# Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

# Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

# Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

# Serialization

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

# Testing

File-specific proposed acceptance (NotRun): Compare synthetic product-cost outputs from batches A and B with equal computed amounts; preserve both input quantity basis references and no posted inventory effect.

Proposed acceptance IDs OP01, OP04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]