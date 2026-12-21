## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Multi-currency financial arithmetic, allocation, ratios. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Costing / Budgeting / Analytics. Common ownership review: statistics, financial_math. generic decomposition delegates if covered; domain-specific variance relocates; cross-domain residual candidate only after equivalence proof. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## variance

Canonical specialist variance formulas; migrate duplicate costing functions through compatibility interfaces.

Existing paths (inventory only; not approved ownership):

```text
variance/Cargo.toml
variance/src/lib.rs
variance/src/generic.rs
variance/src/labour.rs
variance/src/sales.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
variance/src/materials/mod.rs
variance/src/materials/price.rs
variance/src/materials/usage.rs
variance/src/materials/mix.rs
variance/src/materials/yield.rs
variance/src/overhead/mod.rs
variance/src/overhead/expenditure.rs
variance/src/overhead/efficiency.rs
variance/src/overhead/capacity.rs
variance/src/overhead/volume.rs
variance/src/financial/mod.rs
variance/src/financial/exchange_rate.rs
variance/src/financial/interest_rate.rs
variance/src/financial/budget_variance.rs
variance/src/decomposition/mod.rs
variance/src/decomposition/price_volume_mix.rs
variance/src/decomposition/interaction_effect.rs
variance/src/decomposition/reconciliation.rs
variance/tests/variance_vectors.rs
variance/tests/decomposition_conservation.rs
variance/tests/cross_package_consistency.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Canonical specialist variance decomposition.

Excluded or delegated: Costing and Budgeting own standards, baselines and interpretation; Common owns elementary arithmetic. No corrective actions or postings.

| Candidate file | Required disposition before implementation |
|---|---|
| `variance/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/generic.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/labour.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/sales.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/materials/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/materials/price.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/materials/usage.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/materials/mix.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/materials/yield.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/overhead/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/overhead/expenditure.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/overhead/efficiency.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/overhead/capacity.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/overhead/volume.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/financial/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/financial/exchange_rate.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/financial/interest_rate.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/financial/budget_variance.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `variance/src/decomposition/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/decomposition/price_volume_mix.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/decomposition/interaction_effect.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `variance/src/decomposition/reconciliation.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |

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

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only.  See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Compare validated numerical observations with explicit measurement basis.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Apply this boundary wherever instrument-related inputs or algorithms appear; preserve earlier paths as migration inventory only.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Compare validated observations; no independent price resolution.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Consume approved measurement basis and delegate generic arithmetic.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Reject incompatible dimensions; convert only through canonical Units.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Assess pure variance composition against Costing, Budgeting and Statistics.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Costing, Budgeting, Departmental design documents at pinned commit. Resolve overlapping labour/material/overhead variance with cost_accounting; preserve compatibility and reconcile budget-specific numerical composition.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 28 — Costing boundary (controlling)

See `reconciliation/COSTING-DOMAIN-BOUNDARY.md`. Preserve equivalent-unit, activity-based and job-settlement mathematical capabilities; compare variance and budgeted-cost overlaps before consolidation. Delegate generic allocation, regression, optimisation, discounting and valuation to canonical Common APIs. Costing owns policy and records; pure calculations receive explicit inputs and never access mutable domain state. No removal until parity is proven.


## Revision 31 — Analytics reconciliation

Preserve existing variance access until approved Cost Accounting consolidation and signed decomposition parity.

See `reconciliation/ANALYTICS-DOMAIN-BOUNDARY.md` for evidence, disposition and verification gates. All migration decisions remain conditional on equivalence.


## Revision 32 — Budgeting boundary

Reconcile price/volume/mix/yield and other decompositions with Cost Accounting; declare attribution order and residual; do not duplicate generic subtraction or ratios. See `reconciliation/BUDGETING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Existing inventories are not deletion authority.


## Revision 46 — Departmental boundary

Revenue and expenditure differences require explicit sign convention; zero denominator yields undefined percentage. Budgeting owns semantics; reconcile duplicate algorithms before migration.


## Revision 49 — Human Resources reconciliation

OVL-063 remains open: verify labour rate and efficiency conservation with compatible units and explicit sign convention.
See `reconciliation/HUMAN-RESOURCES-DOMAIN-BOUNDARY.md` for evidence and acceptance criteria.


## Revision 52 — Inventory boundary

Reconcile material price/quantity variance with Cost Accounting; require compatible units and explicit sign conventions; decomposition must conserve total.

See `reconciliation/INVENTORY-DOMAIN-BOUNDARY.md` (relative to Calculations root). Existing migration inventories remain conditional.


## Revision 57 — Manufacturing reconciliation

See `reconciliation/MANUFACTURING-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve existing job settlement and equivalent-unit mathematics; Costing owns methodology, Manufacturing owns production evidence. Delegate generic statistics, optimisation, units and monetary arithmetic. Require cost conservation, explicit completion bases, zero-denominator errors and deterministic residuals. Migration conditional on equivalence; no new Manufacturing package.


## Revision 59 — NPO reconciliation

See `reconciliation/NPO-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve specialised costing and variance mathematics; delegate generic allocation, ratios, discounting and statistics. SROI composition is conditional on unique responsibility and explicit assumptions. No independent fund balance, spending policy, recognition or consolidation authority. Require exact allocation conservation and explicit invalid denominators; migration conditional on equivalence.


## Revision 66 — Projects
Use supplied baseline and sign convention; no automatic favourable classification. See `reconciliation/PROJECTS-DOMAIN-BOUNDARY.md`.


## Revision 67 — Public Finance
Use supplied budget basis and sign conventions; no statutory conclusions. See `reconciliation/PUBLIC-FINANCE-DOMAIN-BOUNDARY.md`.


## Revision 68 — Purchases
Reconcile purchase price and quantity variance; explicit baseline, units, currency and sign. See `reconciliation/PURCHASES-DOMAIN-BOUNDARY.md`.


## Revision 70 — Sales
Reconcile sales price, volume and mix decomposition with explicit sign and baseline; conserve total variance. See `reconciliation/SALES-DOMAIN-BOUNDARY.md`.


## Revision 77 — internal Budgeting reconciliation
Compare flexible-budget decomposition and sign conventions against Budgeting and Cost Accounting; preserve total variance conservation. See `reconciliation/BUDGETING-INTERNAL-RECONCILIATION.md`. Migration and numerical equivalence pending.


## Revision 79 — Cost Accounting internal reconciliation
Design-level retention supported for pure equivalent units, ABC and job settlement. Other specialist compositions remain conditional. Delegate generic allocation, optimisation, discounting and valuation; reconcile variance, target cost and margin duplicates before migration. Preserve existing interfaces and all features. See reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md. No source migration authorised.


## Revision 90 — variance reconciliation
All 26 paths individually reconciled. Variance is a conditional specialist retention candidate; one canonical owner per decomposition, no parallel labour/material/overhead formulas. Costing and Budgeting own standards and baselines; Common owns generic mathematics. Explicit sign, interaction, units, rounding and conservation contracts required. See `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` relative to Calculations root. All 16 internal package design reviews complete; final consolidation pending. No source migration authorised.


## Revision 91 — Cross-package authority
See `reconciliation/CROSS-PACKAGE-MATHEMATICAL-AUTHORITY.md`. Conditional target only; no source removal until API and consumer parity.

- Material, labour, overhead variance: variance. Costing supplies standards; actual-minus-standard; preserve legacy wrappers.
- Sales price-volume-mix: variance. Explicit interaction convention; reconcile total.


## Revision 92 — Capability interface inventory
See `reconciliation/CAPABILITY-PUBLIC-API-INVENTORY.md` relative to the Calculations root. Proposed contracts are not verified Rust signatures. Preserve all legacy capabilities pending canonical API and consumer parity evidence.


## Revision 93 — Conditional target directory architecture

See `reconciliation/TARGET-DIRECTORY-ARCHITECTURE.md` (relative to calculations root) for the proposed file-level structure. Earlier trees remain migration evidence; no deletion or source change authorised. 

- `variance/Cargo.toml`: Existing package identity and canonical dependencies
- `variance/src/lib.rs`: Public exports; forbid unsafe code
- `variance/src/error.rs`: Package-specific typed errors wrapping Common errors
- `variance/src/types.rs`: Operation-specific inputs and outputs; reuse Common primitives
- `variance/tests/vectors.rs`: Reference numerical vectors
- `variance/tests/properties.rs`: Conservation, determinism and invalid inputs
- `variance/tests/compatibility.rs`: Legacy API differential tests
- `variance/src/production/mod.rs`: Module exports; no independent algorithms
- `variance/src/production/material_decomposition.rs`: material decomposition; pure composition only
- `variance/src/production/labour_decomposition.rs`: labour decomposition; pure composition only
- `variance/src/production/overhead_decomposition.rs`: overhead decomposition; pure composition only
- `variance/src/production/mix_yield_decomposition.rs`: mix yield decomposition; pure composition only
- `variance/src/commercial/mod.rs`: Module exports; no independent algorithms
- `variance/src/commercial/sales_decomposition.rs`: sales decomposition; pure composition only
- `variance/src/attribution/mod.rs`: Module exports; no independent algorithms
- `variance/src/attribution/interaction_effect.rs`: interaction effect; pure composition only
- `variance/src/attribution/conservation.rs`: conservation; pure composition only
- `variance/src/compat/mod.rs`: Temporary forwarding adapters; no new formulas


## Revision 94 — Numerical and dependency contracts

See `reconciliation/DEPENDENCY-NUMERICAL-CONTRACTS.md` relative to Calculations root for all 21 operation contracts, formulas, preconditions and acceptance vectors. These supersede conflicting proposed numerical contracts; historical evidence remains preserved. No source migration authorised.


## Revision 122 source evidence

See `reconciliation/SOURCE-RECONCILIATION-122.md` (relative to Calculations root). Canonical delegation and feature-preserving migration gates remain mandatory.


## Revision 123 — source reconciliation

lib.rs retrieved to EOF; module exports not exhaustively examined in this batch. Preserve all interfaces. Material and overhead decomposition currently also exist in Cost Accounting; consolidate only after equivalence. Canonical actual-minus-standard or explicit convention, signed components and conservation; no universal favourable labels. Cost Accounting may depend on Variance, not reverse.


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns variance method and sign conventions.

# Does not own

This file does not own effects or source facts outside that lane; a calculation cannot approve a plan, post a journal or move cash.

# Invariants

Observed pinned source `rust/crates/calculations/variance/src/labour.rs:21` (`pub struct LabourVarianceInput {`): The labour variance module declares typed variance input distinct from its output record.

Revision 55 source observation at 2187ba166dcc (blob dd0ff4223f75442074746b28cb15f168baeaf067): The crate separates generic, labour and sales calculations.
Proposed qualified behavior: Separate signed delta, presentation favorability, comparable basis and any unexplained residual; no automatic drift correction.

Reconciliation rule: Keep standard input, observed input and their exact source-period references independently attached to calculated variance; no output implies payroll execution.

# Integration

```text
authorized plan, forecast or actual observations
   ↓
variance method and sign conventions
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

File-specific proposed acceptance (NotRun): Compare mock labour variance inputs with same computed result but distinct period and source IDs; preserve distinct provenance and no payroll receipt.

Proposed acceptance IDs BPX07, BPX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]