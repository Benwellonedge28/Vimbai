## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Interest, TVM, cash flows, discounting, annuities, loans, EIR, NPV, IRR, XNPV/XIRR, MIRR; Capital budgeting, bonds, returns, growth, inflation arithmetic; Cost of capital, fees, curves, probability-weighted financial arithmetic, depreciation, alternative finance. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 7 — controlling evidence update
Financial Mathematics explicitly requires consolidation of existing Capital Valuation and Finance mathematics. TVM, IRR and generic discounting must delegate; no independent implementation is approved. See `reconciliation/FINANCIAL-MATHEMATICS-OWNERSHIP.md` for path-level dispositions, evidence limits and migration gates. OVL-048/049/058/069/116 remain open for implementation verification. Common remains unchanged.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Investment / Finance. Common ownership review: financial_math, valuation, statistics, financial_instruments. TVM, IRR, DCF, payback and valuation delegate; acquisition decisions relocate; queued execution belongs to Runtime. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## capital_valuation

Specialist valuation; Common owns generic discounting and IRR primitives; Runtime owns scheduling.

Existing paths (inventory only; not approved ownership):

```text
capital_valuation/Cargo.toml
capital_valuation/src/lib.rs
capital_valuation/src/acquisition_financing.rs
capital_valuation/src/allocation.rs
capital_valuation/src/appraisal.rs
capital_valuation/src/capital_budgeting.rs
capital_valuation/src/capital_returns.rs
capital_valuation/src/corporate_events.rs
capital_valuation/src/dcf.rs
capital_valuation/src/growth.rs
capital_valuation/src/irr.rs
capital_valuation/src/merger.rs
capital_valuation/src/payback.rs
capital_valuation/src/queued.rs
capital_valuation/src/risk_return.rs
capital_valuation/src/time_value.rs
capital_valuation/src/valuation.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
capital_valuation/src/enterprise/mod.rs
capital_valuation/src/enterprise/free_cash_flow.rs
capital_valuation/src/enterprise/terminal_value.rs
capital_valuation/src/enterprise/adjusted_present_value.rs
capital_valuation/src/enterprise/comparable_companies.rs
capital_valuation/src/securities/mod.rs
capital_valuation/src/securities/equity.rs
capital_valuation/src/securities/bonds.rs
capital_valuation/src/securities/preferred_shares.rs
capital_valuation/src/securities/convertible_instruments.rs
capital_valuation/src/investment_appraisal/mod.rs
capital_valuation/src/investment_appraisal/profitability_index.rs
capital_valuation/src/investment_appraisal/modified_irr.rs
capital_valuation/src/investment_appraisal/equivalent_annual_cost.rs
capital_valuation/src/investment_appraisal/capital_rationing.rs
capital_valuation/src/uncertainty/mod.rs
capital_valuation/src/uncertainty/sensitivity.rs
capital_valuation/src/uncertainty/scenario_valuation.rs
capital_valuation/tests/valuation_vectors.rs
capital_valuation/tests/multiple_irr_roots.rs
capital_valuation/tests/precision.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Specialist valuation compositions.

Excluded or delegated: Common owns TVM, discounting, IRR and generic valuation; Investment/Finance own appraisal decisions and market inputs.

| Candidate file | Required disposition before implementation |
|---|---|
| `capital_valuation/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/acquisition_financing.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/allocation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/appraisal.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/capital_budgeting.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/capital_returns.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/corporate_events.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/dcf.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/growth.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/irr.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/merger.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/payback.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/queued.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/risk_return.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/time_value.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/valuation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/enterprise/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/enterprise/free_cash_flow.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/enterprise/terminal_value.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/enterprise/adjusted_present_value.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/enterprise/comparable_companies.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/securities/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/securities/equity.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `capital_valuation/src/securities/bonds.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `capital_valuation/src/securities/preferred_shares.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/securities/convertible_instruments.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/investment_appraisal/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/investment_appraisal/profitability_index.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/investment_appraisal/modified_irr.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `capital_valuation/src/investment_appraisal/equivalent_annual_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/investment_appraisal/capital_rationing.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `capital_valuation/src/uncertainty/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/uncertainty/sensitivity.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `capital_valuation/src/uncertainty/scenario_valuation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |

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

Common Actuarial owns specialist actuarial models, including insurance, pensions, employee benefits, mortality, reserving, calibration and life-contingent mathematics. Common Statistics owns general probability and survival statistics; Financial Mathematics owns reusable discounting. No independent actuarial implementation or fallback is authorised. Delegate life-contingent models to Actuarial and ordinary discounting to Financial Mathematics. Missing canonical APIs block migration; preserve consumers and feature coverage. Earlier proposed paths are inventories, not implementation approval. See `reconciliation/ACTUARIAL-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 12 controlling calendar boundary

Delegate temporal primitives, day counts, business-day adjustments, fiscal calendars, recurrence and financial schedules to Common Calendar. Earlier conflicting proposed paths are migration inventory only. See reconciliation/CALENDAR-DESIGN-COMPARISON.md. No Common changes authorised.


## Revision 13 controlling classification boundary

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only.  See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.

Package-specific requirement: Consume validated contractual cash-flow inputs; delegate pricing and measurement to Valuation and arithmetic to Financial Mathematics.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Use canonical Money and explicit precision at valuation boundaries.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume economic measurements; delegate valuation models.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Delegate bond, equity and derivative pricing to Valuation; instrument terms to Financial Instruments; yield arithmetic to Financial Mathematics.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Delegate pricing and model calibration to Valuation; consume versioned observations and distinguish observed from model-derived curves.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Delegate measurement models to Valuation and reusable arithmetic to Financial Mathematics.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Consume validated quantities; delegate valuation.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate reusable valuation and financial mathematics.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Investment, Finance design documents at pinned commit. Delegate DCF, IRR, returns and valuation to Common owners; preserve interfaces and test zero-rate cases.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 30 — Risk reconciliation

Delegate generic return and statistical primitives; risk-return composition requires unique ownership evidence. See `reconciliation/RISK-DOMAIN-BOUNDARY.md` for evidence and verification gates. All dispositions are provisional pending equivalence.


## Revision 33 — Finance boundary (controlling)

Delegate NPV, IRR, payback, discounting and valuation primitives to canonical Common owners. Verify zero-rate NPV, irregular schedules and solver failure; preserve legacy interfaces until equivalence. See `reconciliation/FINANCE-DOMAIN-BOUNDARY.md`. All migrations conditional on equivalence; no deletion authorised.


## Revision 34 — Treasury reconciliation

Delegate debt amortisation, discounting and schedules to Common; Treasury retains operational decisions.

See `reconciliation/TREASURY-DOMAIN-BOUNDARY.md`. Migration requires equivalence and compatibility verification.


## Revision 37 — Investment reconciliation

Delegate DCF, IRR, payback and generic returns to canonical foundations; retain only unique appraisal composition. Explicitly test multiple roots and zero rates.

See `reconciliation/INVESTMENT-DOMAIN-BOUNDARY.md`. All migrations conditional on equivalence; prior content retained as historical design evidence.


## Revision 39 — Assets reconciliation

Delegate generic discounting and valuation; do not duplicate asset-specific impairment or revaluation assessment.

See `reconciliation/ASSETS-DOMAIN-BOUNDARY.md` for controlling evidence, acceptance gates and unresolved ownership.


## Revision 48 — Equity boundary

Delegate generic valuation to Common; distinguish project outlays from owner contributions. Restructuring formulas cannot authorise corporate events.


## Revision 56 — Maintenance reconciliation

Lifecycle economics delegates discounting and NPV to Financial Math; no equipment replacement decisions. See `reconciliation/MAINTENANCE-DOMAIN-BOUNDARY.md`.


## Revision 60 — Ownership reconciliation

See `reconciliation/OWNERSHIP-DOMAIN-BOUNDARY.md` relative to calculations root. Exact rational interests and Money replace authoritative binary floating point. Preserve unique dilution, settlement, merger and consolidation numerical compositions only after equivalence; delegate generic arithmetic and valuation. Verified ownership/control inputs required; no universal threshold, registry, legal control determination or posting. Cyclic models require explicit semantics and verified convergence.


## Revision 61 — Partnerships
Delegate goodwill valuation to canonical Valuation; contractual compensation is not recognised goodwill. See `reconciliation/PARTNERSHIPS-DOMAIN-BOUNDARY.md`.


## Revision 65 — Procurement
Delegate lifecycle discounting and valuation to canonical Common APIs; no procurement recommendation. See `reconciliation/PROCUREMENT-DOMAIN-BOUNDARY.md`.


## Revision 66 — Projects
Delegate appraisal to Common Financial Mathematics and Valuation; no project approval or portfolio decisions. See `reconciliation/PROJECTS-DOMAIN-BOUNDARY.md`.


## Revision 67 — Public Finance
Delegate public appraisal to Common Financial Mathematics and Valuation; explicit discount assumptions. See `reconciliation/PUBLIC-FINANCE-DOMAIN-BOUNDARY.md`.


## Revision 72 — Trade
Customs valuation uses authoritative Common Valuation; no independent customs method selection. See `reconciliation/TRADE-DOMAIN-BOUNDARY.md`.


## Revision 78 controlling capital valuation reconciliation
Delegate DCF, IRR, TVM, returns and appraisal mathematics to canonical Financial Mathematics and Valuation; preserve interfaces and prohibit duplicate fallback algorithms. Finance/Investment own decisions; Equity/Ownership own corporate events; Accounting owns recognition. See reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md for individual path dispositions and numerical vectors. No source migration authorised.


## Revision 80 — Equity Payroll reconciliation
Conditional migration candidate; delegate actuarial, valuation and generic financial mathematics; Payroll, Equity, Ownership, Partnerships, Pensions and Accounting retain domain semantics. Compare pension duplicates and EPS composition before migration. No deletion or Common changes. See `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` relative to Calculations root for 29 path dispositions and acceptance vectors.


## Revision 81 — Group Accounting boundary
Conditional migration candidate. Accounting owns consolidation, recognition and eliminations; Common Valuation owns measurement, Actuarial owns pension models, Financial Mathematics owns reusable allocation and FX arithmetic. Compare duplicate pension, partnership, combination and goodwill paths before migration. Preserve all interfaces until verified parity. See `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` for all 29 path dispositions and numerical vectors. No Common changes or source deletion authorised.


## Revision 83 — Market Risk reconciliation
Conditional retention of distinct financial loss compositions only; delegate generic statistics and valuation, preserve interfaces, Risk owns exposure models and Regulatory owns policy. Compare ECL, FX exposure and risk-return contracts before consolidation. See `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` for individual dispositions and acceptance vectors. No source migration authorised.


## Revision 89 — Treasury FX boundary
Conditional retention of unique funding gaps, liquidity buckets, repricing gaps and hedge residual/effectiveness compositions only. Delegate FX, pricing, generic statistics and interest arithmetic; Treasury/Risk/Accounting own policies. See `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No migration or finding closure authorised.


## Revision 120 — Capital Valuation source evidence
See `reconciliation/SOURCE-RECONCILIATION-120.md` (relative to calculations root). All 16 source files retrieved; selected-line review only. Transitional package remains protected. Canonical API and consumer verification outstanding.


## Revision 121 — targeted source reconciliation

See `reconciliation/SOURCE-RECONCILIATION-121.md` for verified IRR, capital budgeting, merger and queued inventory corrections. Canonical delegation and migration remain gated; no source removal authorized.


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns canonical qualified capital valuation calculation plan.

# Does not own

This file does not own securities execution, external settlement, statutory verification or authoritative journal posting.

# Invariants

Observed pinned source `rust/crates/calculations/capital_valuation/src/appraisal.rs:41` (`pub struct AppraisalRequest {`): The capital-valuation module declares a typed appraisal request distinct from the computed output record.

Revision 58 source observation at 2187ba166dcc (blob bcfafa7a05d9ef7dc2d7b85f283db9d36b2f8e68): The design groups appraisal, discounted cash flows and several valuation methods.

Proposed qualified behavior: Keep inputs and assumptions reproducible and classify method output as advice only; independent owner evidence controls recorded carrying amount.

Revision 41 source observation at 2187ba166dcc (blob bcfafa7a05d9ef7dc2d7b85f283db9d36b2f8e68): Capital Valuation exports DCF, IRR and appraisal functions distinct from Finance endpoints.
Proposed protected behavior: Freeze numerical context and publish qualified output separately from legacy API parity; no state writes from pure engines.

Reconciliation rule: Record input scenario identity, edition and assumption references with calculated output, without treating it as an approved project choice or commitment.

# Integration

```text
authorized observations and versioned assumptions
   ↓
canonical qualified capital valuation calculation plan
   ↓
qualified financial, risk and reporting consumers
```

# Scalability

No semantic limit is imposed on eligible positions, observations or exact monetary precision; charge explicit per-scope resource budgets.

# Determinism

Pin authorized observation cut, model revision and ordering; do not merge missing, stale or withheld input into zero.

# Resource safety

Use bounded native Safe Rust work; no remote wait under mutation locks.

# Errors

Distinguish unsupported, incomplete, indeterminate, refused and unknown committed outcome.

# Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

# Testing

File-specific proposed acceptance (NotRun): Compare two mock scenario requests with identical computed result but differing input editions; both remain independently identifiable, no adoption status implied.

Proposed acceptance IDs ASR05, ASR06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IV04, IV06, IV14, IV15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]