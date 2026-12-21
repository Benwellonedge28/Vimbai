## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Cost of capital, fees, curves, probability-weighted financial arithmetic, depreciation, alternative finance. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Taxation / Accounting / Reporting. Common ownership review: financial_math, standards. deferred tax recognition and reconciliation relocate; XBRL belongs to Reporting. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## tax_reporting

Tax reconciliation and deferred tax measurement; consume canonical tax determination.

Existing paths (inventory only; not approved ownership):

```text
tax_reporting/Cargo.toml
tax_reporting/src/lib.rs
tax_reporting/src/credit.rs
tax_reporting/src/grants.rs
tax_reporting/src/group.rs
tax_reporting/src/provision.rs
tax_reporting/src/risk.rs
tax_reporting/src/vat.rs
tax_reporting/src/xbrl.rs
tax_reporting/src/tests.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
tax_reporting/src/reconciliation/mod.rs
tax_reporting/src/reconciliation/effective_tax_rate.rs
tax_reporting/src/reconciliation/current_tax.rs
tax_reporting/src/reconciliation/tax_to_accounting.rs
tax_reporting/src/deferred_tax/mod.rs
tax_reporting/src/deferred_tax/temporary_differences.rs
tax_reporting/src/deferred_tax/reversal_schedule.rs
tax_reporting/src/deferred_tax/rate_change_effect.rs
tax_reporting/tests/provision_vectors.rs
tax_reporting/tests/deferred_tax_vectors.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Numerical tax difference and rate arithmetic.

Excluded or delegated: Accounting owns deferred/current tax recognition and presentation; Taxation owns statutory amounts; Reporting owns filings. No independent tax engine.

| Candidate file | Required disposition before implementation |
|---|---|
| `tax_reporting/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/credit.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/grants.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/group.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/provision.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/risk.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/vat.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/xbrl.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/tests.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/reconciliation/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/reconciliation/effective_tax_rate.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/reconciliation/current_tax.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `tax_reporting/src/reconciliation/tax_to_accounting.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/deferred_tax/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax_reporting/src/deferred_tax/temporary_differences.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `tax_reporting/src/deferred_tax/reversal_schedule.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `tax_reporting/src/deferred_tax/rate_change_effect.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |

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

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only. Consume versioned crosswalks and Taxation results. See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Preserve currency identity, effective date and precision in results.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume tax results and evidence; do not infer tax liability from event labels.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Apply this boundary wherever instrument-related inputs or algorithms appear; preserve earlier paths as migration inventory only.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

Package-specific requirement: Consume authoritative tax results and jurisdiction metadata; no local applicability engine.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Apply the boundary to any market-dependent proposed function; otherwise no new market-data dependency is required.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Consume approved tax results and reporting requirements.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Preserve measurement evidence and approved tax outputs.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate tax reporting and filing.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Taxation, Reporting, Accounting design documents at pinned commit. Share tax numerical kernels with tax package; no filing, reporting presentation or recognition policy.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 29 — Taxation boundary

Separate numerical current/deferred tax compositions from returns, submissions and recognition; reconcile shared kernels with tax. See `reconciliation/TAXATION-DOMAIN-BOUNDARY.md` for evidence and verification gates. Prior trees remain migration inventories, not implementation authorisation.


## Revision 35 — Reporting reconciliation

Reuse canonical tax kernels with supplied rules; no report serialization or statutory submission. See `reconciliation/REPORTING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Earlier conflicting ownership proposals are subordinate to this boundary; migration remains conditional.


## Revision 53 — Invoicing reconciliation

Consume original invoice tax results and explicit adjustments; do not recalculate issued invoices using current rates or rounding.

See `reconciliation/INVOICING-DOMAIN-BOUNDARY.md` for evidence, acceptance tests and migration gates.


## Revision 54 — Liabilities reconciliation

Provision arithmetic consumes explicit Taxation rates and Accounting inputs; no recognition or missing-rate defaults. See `reconciliation/LIABILITIES-DOMAIN-BOUNDARY.md` for gates and evidence.


## Revision 87 — tax boundary
Taxation owns statutory decisions; only unique pure tax compositions over supplied parameters are conditional retention candidates. Delegate generic arithmetic, valuation and allocation. Preserve interfaces pending equivalence; no competing group tax, tax risk or deferred tax engine. See `reconciliation/TAX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No source migration or finding closure authorised.


## Revision 88 — Tax Reporting boundary
Tax Reporting is a conditional migration candidate. Taxation owns statutory determination, Accounting owns current/deferred recognition and reconciliation semantics, Reporting owns XBRL. Delegate reusable ratios, exact arithmetic and dates to canonical Common interfaces. Compare Tax specialist compositions before retaining any numerical residual. Preserve existing interfaces until parity and consumer migration; no fallback, deletion or finding closure. See `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` (Calculations root) for all 20 path dispositions and acceptance vectors.


## Revision 136 — Tax Reporting source evidence

Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Initial HTTP 503; smaller batch retry succeeded. Nine files retrieved to EOF, targeted inspection only.

| Source | Blob SHA | Reconciliation |
|---|---|---|
| `tax_reporting/src/credit.rs` | `f8aacbb0ffe35001785d8ae76105c894b473d13a` | Qualifying expenditure times supplied regular and alternative rates; reconcile with tax/rd_credit; preserve both results and explicit eligibility. |
| `tax_reporting/src/grants.rs` | `7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e` | Recognition belongs to Accounting; preserve numerical allocation over supplied useful life and conditions. |
| `tax_reporting/src/group.rs` | `f41bde113ba8fb8edd45edd74d3f1a809b783dce` | Consolidated income times supplied group rate duplicates tax/group; Taxation determines scope and loss eligibility. |
| `tax_reporting/src/lib.rs` | `6acdb6d3a75ab9407000fffee7f6e7fc5f100df1` | Protect exports until consumer migration. |
| `tax_reporting/src/provision.rs` | `f12a7c50b0287fea7911c65d7784a0e29fe51b80` | Current tax floors taxable income at zero; temporary differences use absolute difference times statutory rate. Verify sign, recovery rate and recognition with Accounting and Taxation; no universal floor. |
| `tax_reporting/src/risk.rs` | `a5d1662bf61ff8c3e89993a8dad5bf4d5b0e74da` | Duplicates tax/risk thresholds 25000,100000,500000 overall and 10000,50000,250000 individual. Risk supplies currency-aware policy; Common supplies probability-weighted arithmetic. |
| `tax_reporting/src/tests.rs` | `db41a7a8782d56fe0d2f99b00c54a33c1990fcfe` | Retrieved to EOF; preserve tests; detailed assertions and execution pending. |
| `tax_reporting/src/vat.rs` | `f3657575a83c2d99f12cfabf636f3b21d87532e6` | Preserve input/output VAT arithmetic; Taxation determines recoverability and return preparation. |
| `tax_reporting/src/xbrl.rs` | `515166d5e1e9c22819026608681c3b5b5666d953` | Reporting owns taxonomy and XBRL generation; preserve compatibility. |

Fixtures: inclusive 1150 at supplied 15% gives net 1000 and tax 150; exclusive 1000 gives gross 1150. Qualified expenditure 1000 at supplied 10% and 15% gives 100 and 150 respectively; eligibility and selection external. Use exact Money, explicit rounding and typed missingness.

179/179 Rust files and 16/16 manifests retrieved across 16 packages; 17 Common and 49 Domain design reviews previously completed. Retrieval is not exhaustive semantic verification. Tax Reporting remains transitional; no deletion authorized. OVL-061,062,069,074,078,116,154,210 remain open; 0/300 closed. Next: cross-package capability and dependency reconciliation, canonical API and consumer verification, independent tests. No Rust or repository changes.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns tax reporting projections.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/calculations/tax_reporting/src/lib.rs:25` (`pub mod xbrl;`): The tax reporting calculation facade exports structured-report generation as one module alongside other stateless calculation services.

Revision 60 source observation at 2187ba166dcc (blob f8957a7f2757b36a4931c5417ef8f065a79ba09b): Tax reporting separates VAT, provision, credit and structured output.

Proposed qualified behavior: Use exact source evidence for qualified data and separate content build, approval and filing evidence.

Revision 48 source observation at 2187ba166dcc (blob f8957a7f2757b36a4931c5417ef8f065a79ba09b): Tax Reporting owns stateless calculations in a separate crate.
Proposed protected behavior: Generate candidate only with explicit scope/rules and sufficient evidence; no external send or settlement.

Reconciliation rule: A generated structured calculation result records schema edition and source references independently of any externally accepted filing or issued report artifact.

# Integration

```text
authorized tax and period evidence
   ↓
tax reporting projections
   ↓
qualified tax, compliance and accounting consumers
```

# Scalability

No semantic limit is imposed on eligible obligations, filings or exact amounts. Apply explicit bounded work budgets.

# Determinism

Freeze policy, source cut and exact ordering.

# Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

# Testing

File-specific proposed acceptance (NotRun): Generate synthetic structured draft metadata with a declared schema reference and no independently observed artifact or acceptance result; no issued or accepted status reported.

Proposed acceptance IDs TFX03, TFX04, TFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC03, TC04, TC11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]