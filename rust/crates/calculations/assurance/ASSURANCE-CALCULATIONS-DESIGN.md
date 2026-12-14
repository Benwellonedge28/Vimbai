## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Audit / Accounting. Common ownership review: statistics. sampling and confidence bounds delegate; materiality and evidence belong to Audit. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## assurance

Quantitative assurance; Audit owns evidence custody and conclusions.

Existing paths (inventory only; not approved ownership):

```text
assurance/Cargo.toml
assurance/src/lib.rs
assurance/src/due_diligence.rs
assurance/src/evidence.rs
assurance/src/going_concern.rs
assurance/src/governance.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
assurance/src/materiality/mod.rs
assurance/src/materiality/benchmarks.rs
assurance/src/materiality/performance_materiality.rs
assurance/src/sampling/mod.rs
assurance/src/sampling/monetary_unit.rs
assurance/src/sampling/attribute.rs
assurance/src/sampling/stratified.rs
assurance/src/misstatement/mod.rs
assurance/src/misstatement/projection.rs
assurance/src/misstatement/aggregation.rs
assurance/src/uncertainty/mod.rs
assurance/src/uncertainty/confidence_bounds.rs
assurance/tests/sampling_vectors.rs
assurance/tests/materiality_vectors.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Sampling estimators and error bounds.

Excluded or delegated: Audit owns materiality policy, sample selection decisions, evidence, governance, going-concern conclusions and assurance opinions.

| Candidate file | Required disposition before implementation |
|---|---|
| `assurance/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/due_diligence.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/evidence.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/going_concern.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/governance.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/materiality/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/materiality/benchmarks.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `assurance/src/materiality/performance_materiality.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `assurance/src/sampling/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/sampling/monetary_unit.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/sampling/attribute.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/sampling/stratified.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/misstatement/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/misstatement/projection.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/misstatement/aggregation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/uncertainty/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `assurance/src/uncertainty/confidence_bounds.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |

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

Package requirement: Consume evidence; Audit owns assurance conclusions.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Apply this boundary wherever instrument-related inputs or algorithms appear; preserve earlier paths as migration inventory only.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

Package-specific requirement: Compliance owns regulatory evaluation; no competing rules.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Apply the boundary to any market-dependent proposed function; otherwise no new market-data dependency is required.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Delegate professional judgments and evidence assessments to Audit/Assurance.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Check evidence of dimensional validity without implementing conversion.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate audit judgement and shared statistics.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Audit design documents at pinned commit. Audit owns conclusions and evidence; delegate generic sampling and confidence calculations to Statistics.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 38 — Audit boundary

Apply the capability matrix in the Audit boundary: delegate distributions and quantiles, verify attribute and monetary sampling against approved reference methods, conserve integer stratum allocations, and remove hardcoded materiality assumptions only after parity verification. See `reconciliation/AUDIT-DOMAIN-BOUNDARY.md`.


## Revision 43 — Compliance reconciliation

Delegate general statistics; no universal SOX 10% or 20% thresholds. Audit and Compliance own judgement and criteria. See `reconciliation/COMPLIANCE-DOMAIN-BOUNDARY.md` for evidence, acceptance gates and unresolved migration conditions.


## Revision 58 — Multimodal reconciliation

See `reconciliation/MULTIMODAL-DOMAIN-BOUNDARY.md` relative to calculations root. Consume validated typed numerical inputs only; recognition confidence is not financial authorisation. Delegate generic calibration, uncertainty, parsing and units to Common. Arithmetic consistency is not authenticity or regulatory compliance. Preserve explicit errors for ambiguous or missing values and deterministic precision. No OCR or recognition engine in Calculations.


## Revision 71 — Security
Numerical reproducibility is not cryptographic authenticity or security certification. See `reconciliation/SECURITY-DOMAIN-BOUNDARY.md`.


## Revision 76 — Assurance internal boundary
See `reconciliation/ASSURANCE-INTERNAL-RECONCILIATION.md`. Generic sampling, estimation and confidence bounds delegate to Common Statistics; Audit owns materiality, evidence, method selection and conclusions. Monetary-unit sampling and specialised projection are conditional candidates only; compare Advisory and canonical methods before admission. Preserve existing interfaces and tests until verified migration; no Common changes or finding closure.


## Source reconciliation revision 117
The four assessment modules remain transitional; see ../reconciliation/SOURCE-RECONCILIATION-117.md. Preserve interfaces until verified replacement; no audit or compliance conclusions in pure calculations.
