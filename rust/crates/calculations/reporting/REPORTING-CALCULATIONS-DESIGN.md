## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Reporting / Accounting / Regulatory. Common ownership review: statistics, units. XBRL, documents, disclosure and report assembly relocate; generic aggregation delegates. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## reporting

Quantitative disclosures; Reporting owns composition, Documents rendering, Common taxonomy references.

Existing paths (inventory only; not approved ownership):

```text
reporting/Cargo.toml
reporting/src/lib.rs
reporting/src/analysis.rs
reporting/src/annual.rs
reporting/src/documents.rs
reporting/src/esg.rs
reporting/src/financial.rs
reporting/src/management.rs
reporting/src/project_accounting.rs
reporting/src/regulatory.rs
reporting/src/xbrl.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
reporting/src/quantitative/mod.rs
reporting/src/quantitative/comparative_totals.rs
reporting/src/quantitative/percentages.rs
reporting/src/quantitative/quantitative_disclosures.rs
reporting/src/reconciliation/mod.rs
reporting/src/reconciliation/cross_footing.rs
reporting/src/reconciliation/consistency_checks.rs
reporting/tests/report_arithmetic.rs
reporting/tests/reconciliation_vectors.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Numerical cross-footing only if specialist and unique.

Excluded or delegated: Reporting owns report composition, disclosures, templates, XBRL and reconciliation workflow; Common owns sums and percentages. Package may become unnecessary.

| Candidate file | Required disposition before implementation |
|---|---|
| `reporting/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/analysis.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/annual.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/documents.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/esg.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/financial.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/management.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/project_accounting.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/regulatory.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/xbrl.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/quantitative/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/quantitative/comparative_totals.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `reporting/src/quantitative/percentages.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `reporting/src/quantitative/quantitative_disclosures.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `reporting/src/reconciliation/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/reconciliation/cross_footing.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `reporting/src/reconciliation/consistency_checks.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |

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

Common Actuarial owns specialist actuarial models, including insurance, pensions, employee benefits, mortality, reserving, calibration and life-contingent mathematics. Common Statistics owns general probability and survival statistics; Financial Mathematics owns reusable discounting. No independent actuarial implementation or fallback is authorised. Consume authoritative measurements; no independent actuarial calculation. Missing canonical APIs block migration; preserve consumers and feature coverage. Earlier proposed paths are inventories, not implementation approval. See `reconciliation/ACTUARIAL-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 12 controlling calendar boundary

Delegate temporal primitives, day counts, business-day adjustments, fiscal calendars, recurrence and financial schedules to Common Calendar. Earlier conflicting proposed paths are migration inventory only. See reconciliation/CALENDAR-DESIGN-COMPARISON.md. No Common changes authorised.


## Revision 13 controlling classification boundary

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only. Consume authoritative hierarchies; do not build a competing taxonomy. See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Consume authoritative currency definitions and presentation metadata.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume authoritative results and lineage; do not create event records.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Apply this boundary wherever instrument-related inputs or algorithms appear; preserve earlier paths as migration inventory only.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

Package-specific requirement: Consume authoritative jurisdiction metadata without interpreting legislation.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Preserve observation provenance and distinguish observed and estimated values.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Delegate statement construction, taxonomy and XBRL validation to Reporting.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Delegate presentation and formatting.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate reporting and formatting.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Reporting, Environmental design documents at pinned commit. Reporting design explicitly prohibits reproducing reporting mathematics; retain only unique numerical transformations, not report presentation or ESG policy.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 27 — Accounting boundary

Apply `reconciliation/ACCOUNTING-DOMAIN-BOUNDARY.md` as the controlling reconciliation checkpoint. Interim numerical schedules are not ledger postings. Recognition, classification, consolidation policy and statement preparation remain Accounting responsibilities. Retain only unique pure numerical compositions after canonical delegation and equivalence verification.


## Revision 31 — Analytics reconciliation

Reconcile analysis formulas with ratios and performance packages; report assembly remains outside pure mathematics.

See `reconciliation/ANALYTICS-DOMAIN-BOUNDARY.md` for evidence, disposition and verification gates. All migration decisions remain conditional on equivalence.


## Revision 35 — Reporting reconciliation

Reconcile esg.rs, xbrl.rs and analysis.rs using the capability matrix; preserve numerical checks and unique compositions only. See `reconciliation/REPORTING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Earlier conflicting ownership proposals are subordinate to this boundary; migration remains conditional.


## Revision 45 — Data boundary

See reconciliation/DATA-DOMAIN-BOUNDARY.md. Data owns dataset selection and transformation; delegate generic aggregation to Common. Retain only unique pure numerical composition. Require explicit missingness, compatible units/currencies, declared weights, precision and reduction order; reject incomplete results. No persistence or distributed orchestration. Migration requires canonical API and equivalence evidence.


## Revision 47 — Environmental reconciliation

ESG: separate gross emissions and offsets; require explicit GWP horizon, factor versions and compatible aggregation boundaries. Delegate generic ratios and statistics.


## Revision 58 — Multimodal reconciliation

See `reconciliation/MULTIMODAL-DOMAIN-BOUNDARY.md` relative to calculations root. Consume validated typed numerical inputs only; recognition confidence is not financial authorisation. Delegate generic calibration, uncertainty, parsing and units to Common. Arithmetic consistency is not authenticity or regulatory compliance. Preserve explicit errors for ambiguous or missing values and deterministic precision. No OCR or recognition engine in Calculations.


## Revision 73 — Transport
Reporting owns route report semantics; Environmental owns emissions; no parallel operational aggregation authority. See `reconciliation/TRANSPORT-DOMAIN-BOUNDARY.md`.


## Revision 82 — IFRS internal boundary
IFRS is a conditional migration candidate. Delegate PV/EIR to Financial Mathematics, valuation to Valuation, actuarial models to Actuarial, credit risk assumptions to Risk; Accounting owns framework selection, recognition and measurement policy. Preserve existing interfaces and compare overlapping measurement formulas before migration. See `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` for individual path dispositions and acceptance vectors. No source migration or finding closure.


## Revision 85 — Ratios Statements boundary
Conditional migration only; generic ratios and growth delegate to Financial Mathematics, trend methods to Statistics. Accounting owns statements and consolidation, Reporting presentation, Analytics interpretation, Ledger Core recorded balances. No independent ledger replay or classification. Explicit denominator, period, currency, scope and snapshot; missing distinct from zero; no implicit annualisation. Preserve consumers pending parity. See `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md`.


## Revision 86 — Reporting boundary
Reporting is a conditional migration candidate; no permanent residual approved. Report assembly, XBRL, disclosure and policy remain outside Calculations. Delegate generic sums, ratios and conversions; cross-footing is conditional on uniqueness. ESG methodology belongs to Environmental; project measurement methodology to Projects. Preserve existing interfaces and block migration on missing canonical APIs. See `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` for all 20 path dispositions and numerical vectors. No finding closed.


## Revision 88 — Tax Reporting boundary
Tax Reporting is a conditional migration candidate. Taxation owns statutory determination, Accounting owns current/deferred recognition and reconciliation semantics, Reporting owns XBRL. Delegate reusable ratios, exact arithmetic and dates to canonical Common interfaces. Compare Tax specialist compositions before retaining any numerical residual. Preserve existing interfaces until parity and consumer migration; no fallback, deletion or finding closure. See `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` (Calculations root) for all 20 path dispositions and acceptance vectors.


## Revision 124 — targeted source evidence
- xbrl.rs (999902d9ac57aa4c7c71e5481e79cda48c35aea4): absent/invalid fact values default zero; taxonomy defaults ifrs-full and decimals defaults zero. Reporting owns taxonomy, contexts, units and document construction; preserve exact values and explicit absence.
- financial.rs (06d199b1f326636070c662c1061adffec225782b): local ratios and ROE threshold 10. Delegate generic ratios to Financial Mathematics; interpretation belongs to Analytics/Reporting; validate missing and zero denominators.
See reconciliation/SOURCE-RECONCILIATION-124.md. No migration authorized.

### reporting

- `reporting/src/annual.rs` (blob `39ab84c48f379dfe73038054a694714a259632ae`): Annual report construction belongs to Reporting.
- `reporting/src/documents.rs` (blob `1a19d03fa390860bda89553f746a5072b5e8e886`): Document generation belongs to Documents; numeric parsing fallback and line tax arithmetic require typed inputs and supplied tax rules.
- `reporting/src/esg.rs` (blob `527897415fcb92c24903603d7bf4cb9d391a6e22`): Missing observations and targets default to zero; require explicit units and missingness.


# Source reconciliation 126

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Persistent context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Eight files retrieved through EOF using automatic pagination; selected implementation lines inspected, not exhaustive review. No tests executed or findings closed.

## Group Accounting
- consolidation.rs (cca1fc8106b0b4c21c4784b2cc164b4a22e619aa): ownership-weighted revenue and profit, average NCI percentage. For controlled subsidiaries under full consolidation use full balances before eliminations and individual NCI attribution. Parent revenue 1000, subsidiaries 500 and 300, ownership 80% and 60%: full revenue 1800 before eliminations, not 1580. Subsidiary profits 100 and 50: NCI 20+20=40. Accounting determines scope and adjustments.
- consolidation_views.rs (f696cedf383719864340706fa593e6d91e710d11): fixed consideration base 6000000 and NCI base 1500000, FX fallback 1.0, positive goodwill floor. Require actual evidence, signed residual and explicit recognition outside Calculations. Market Data and Financial Math canonical FX; missing rate typed error.
- lib.rs (a191d4d5b67af3422eff550358d8f05eac8ceb0c) and tests.rs (75b7c8ee406bcf48ea5990696075a17716002a5b): retrieved, detailed interface and test review pending. Preserve both.

## IFRS
- interim.rs (19f9ff01d831183a91bb2d4ec722dc3612316101): fixed period revenue, tax 25%, liabilities 60% of assets, assets eight times revenue, YTD profit 12% of revenue. No fabricated actuals; explicit simulation inputs only. Accounting and Reporting own statements; Taxation supplies applicable inputs.

## Reporting
- management.rs (d1952773366df64ec3d8c4b1dbb72723612aa1c7): fallback numeric inputs, local ratios and variance status. Delegate generic ratios and variance; preserve missingness and explicit sign convention.
- project_accounting.rs (c126d35a853bb4a07cc2946f08604aa88eb289e7): fixed labour rate 75, missing numbers zero. Supplied rate 12 times 100 hours = 1200, not 7500. Projects and Costing supply evidence, Accounting owns recognition.
- regulatory.rs (a2a520ad78a7f7a1220e0000ee7b48300a5a2fff): missing numeric fields default zero. Regulatory and Reporting own requirements; no invented observations.

## Gates
Preserve existing interfaces and features pending canonical API, independent numerical tests and consumer migration. OVL-059,065,066,069,071,073,116,148,210 remain open. Group Accounting 11/11, IFRS 4/9, Reporting 8/10; overall 101/179 retrieved. 0/300 closed. No changes outside Calculations design archive. Next: IFRS instruments, lease_accounting, revenue, share_based, lib; Reporting analysis and lib.


## Revision 127 — source reconciliation
- analysis.rs (236645fc0ed2e3d34b6ce279d4e7af8566dd6f09): zero-denominator branches require review; KPI status thresholds 90 and 100, local fee and coverage arithmetic. Analytics supplies policy; Financial Math owns generic ratios. Distinguish missing categories from confirmed zero; require explicit denominator validity.
- lib.rs (d44c243e2b413fed5e0630036d0ed3589c77b0e3): document, project, ESG and XBRL wrappers protected pending consumer migration.

See reconciliation/SOURCE-RECONCILIATION-127.md.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns pure reporting assembly and math.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/calculations/reporting/src/financial.rs:51` (`pub fn generate_financial_report(`): The reporting calculation package exposes financial report calculation separately from stored report services.

Revision 42 source observation at 2187ba166dcc (blob b2b38800cf8b18d6a3330b224649360386982df9): Reporting Calculations expose financial, operational and filing calculators separately from domain publication.
Proposed protected behavior: Return formula evidence plus provenance, not document creation, approval or regulatory completion.

Reconciliation rule: Keep calculation output linked to supplied source cut and schema edition without inferring approval, publication, or durable financial effect.

# Integration

```text
authorized source evidence and policy cut
   ↓
pure reporting assembly and math
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible datasets, rows or editions. Apply explicit work and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Send two mock report requests with equal result values and different source cuts; retain both input references and no published artifact indication.

Proposed acceptance IDs AR08, AR13, AR14, AR16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]