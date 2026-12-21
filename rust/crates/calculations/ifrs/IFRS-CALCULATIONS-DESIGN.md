## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Interest, TVM, cash flows, discounting, annuities, loans, EIR, NPV, IRR, XNPV/XIRR, MIRR; Cost of capital, fees, curves, probability-weighted financial arithmetic, depreciation, alternative finance. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Accounting / Regulatory. Common ownership review: financial_math, valuation, financial_instruments, standards. lease and revenue treatment, ECL classification, provisions and segments relocate; PV and valuation delegate. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## ifrs

Standards-dependent measurement; Accounting selects policy and recognition; support IPSAS and national frameworks.

Existing paths (inventory only; not approved ownership):

```text
ifrs/Cargo.toml
ifrs/src/lib.rs
ifrs/src/instruments.rs
ifrs/src/interim.rs
ifrs/src/lease_accounting.rs
ifrs/src/lease_management.rs
ifrs/src/provisions.rs
ifrs/src/revenue.rs
ifrs/src/segments.rs
ifrs/src/share_based.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
ifrs/src/financial_instruments/mod.rs
ifrs/src/financial_instruments/amortized_cost.rs
ifrs/src/financial_instruments/effective_interest.rs
ifrs/src/financial_instruments/expected_credit_loss.rs
ifrs/src/financial_instruments/modification.rs
ifrs/src/leases/mod.rs
ifrs/src/leases/present_value.rs
ifrs/src/leases/remeasurement.rs
ifrs/src/leases/modifications.rs
ifrs/src/revenue_measurement/mod.rs
ifrs/src/revenue_measurement/transaction_price.rs
ifrs/src/revenue_measurement/variable_consideration.rs
ifrs/src/revenue_measurement/allocation.rs
ifrs/src/insurance_measurement/mod.rs
ifrs/src/insurance_measurement/fulfilment_cash_flows.rs
ifrs/src/insurance_measurement/contractual_service_margin.rs
ifrs/src/insurance_measurement/risk_adjustment.rs
ifrs/src/measurement/mod.rs
ifrs/src/measurement/recoverable_amount.rs
ifrs/src/measurement/hyperinflation.rs
ifrs/src/measurement/decommissioning.rs
ifrs/tests/measurement_vectors.rs
ifrs/tests/standards_versioning.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Framework-neutral numerical measurement compositions.

Excluded or delegated: Accounting owns standards selection, classification, recognition, measurement policy, lease/revenue schedules as accounting records and disclosures. Regulatory owns rules; Common owns generic valuation.

| Candidate file | Required disposition before implementation |
|---|---|
| `ifrs/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/instruments.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/interim.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/lease_accounting.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/lease_management.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/provisions.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/revenue.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/segments.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/share_based.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/financial_instruments/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/financial_instruments/amortized_cost.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/financial_instruments/effective_interest.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `ifrs/src/financial_instruments/expected_credit_loss.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `ifrs/src/financial_instruments/modification.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/leases/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/leases/present_value.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `ifrs/src/leases/remeasurement.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/leases/modifications.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/revenue_measurement/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/revenue_measurement/transaction_price.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/revenue_measurement/variable_consideration.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `ifrs/src/revenue_measurement/allocation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/insurance_measurement/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/insurance_measurement/fulfilment_cash_flows.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/insurance_measurement/contractual_service_margin.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `ifrs/src/insurance_measurement/risk_adjustment.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/measurement/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/measurement/recoverable_amount.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/measurement/hyperinflation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ifrs/src/measurement/decommissioning.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |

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

Common Actuarial owns specialist actuarial models, including insurance, pensions, employee benefits, mortality, reserving, calibration and life-contingent mathematics. Common Statistics owns general probability and survival statistics; Financial Mathematics owns reusable discounting. No independent actuarial implementation or fallback is authorised. Delegate actuarial measurement; Accounting owns IAS 19 and IFRS 17 recognition and presentation. Missing canonical APIs block migration; preserve consumers and feature coverage. Earlier proposed paths are inventories, not implementation approval. See `reconciliation/ACTUARIAL-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 12 controlling calendar boundary

Delegate temporal primitives, day counts, business-day adjustments, fiscal calendars, recurrence and financial schedules to Common Calendar. Earlier conflicting proposed paths are migration inventory only. See reconciliation/CALENDAR-DESIGN-COMPARISON.md. No Common changes authorised.


## Revision 13 controlling classification boundary

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only. Consume instrument and economic classifications; accounting treatment stays with Accounting. See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.

Package-specific requirement: Lease terms, modifications, contingencies and performance obligations are supplied by Contracts; Accounting determines recognition and measurement policy.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Delegate foreign currency accounting treatment to Accounting.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Recognition and journal proposals belong to Accounting.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Accounting owns recognition and classification decisions; consume canonical instrument definitions and valuation outputs.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

Package-specific requirement: Accounting owns framework selection and recognition.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Consume authoritative valuation measurements; Accounting owns recognition.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Separate recognition and measurement policy from numerical kernels; map each IFRS algorithm to its canonical owner and test historical results.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Separate physical measurements from accounting recognition.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Separate standard-specific policy from reusable mathematics; preserve equivalence.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Accounting, Assets, Environmental design documents at pinned commit. Accounting owns recognition and measurement policy; delegate valuation, depreciation and statistical estimation to Common where equivalent.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 27 — Accounting boundary

Apply `reconciliation/ACCOUNTING-DOMAIN-BOUNDARY.md` as the controlling reconciliation checkpoint. Interim numerical schedules are not ledger postings. Recognition, classification, consolidation policy and statement preparation remain Accounting responsibilities. Retain only unique pure numerical compositions after canonical delegation and equivalence verification.


## Revision 29 — Taxation boundary

Current/deferred tax recognition belongs to Accounting; legal tax basis belongs to Taxation; numerical composition delegates canonical foundations. See `reconciliation/TAXATION-DOMAIN-BOUNDARY.md` for evidence and verification gates. Prior trees remain migration inventories, not implementation authorisation.


## Revision 30 — Risk reconciliation

Reconcile ECL composition with market risk; Accounting owns recognition and no second expected-loss engine is authorised. See `reconciliation/RISK-DOMAIN-BOUNDARY.md` for evidence and verification gates. All dispositions are provisional pending equivalence.


## Revision 34 — Treasury reconciliation

Hedge eligibility and recognition belong to Accounting; only unique numerical effectiveness compositions may remain, with shared pricing and statistics.

See `reconciliation/TREASURY-DOMAIN-BOUNDARY.md`. Migration requires equivalence and compatibility verification.


## Revision 35 — Reporting reconciliation

Interim and segment calculations accept Accounting-selected policies and must reconcile totals without treating estimates as postings. See `reconciliation/REPORTING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Earlier conflicting ownership proposals are subordinate to this boundary; migration remains conditional.


## Revision 39 — Assets reconciliation

Delegate reusable impairment, NRV and fair-value measurement to Common Valuation; asset-specific assessment belongs to Assets and recognition to Accounting. Preserve existing interfaces pending equivalence.

See `reconciliation/ASSETS-DOMAIN-BOUNDARY.md` for controlling evidence, acceptance gates and unresolved ownership.


## Revision 44 — Contracts boundary

Preserve lease termination authorities; delegate generic discounting and prohibit recognition decisions. See `reconciliation/CONTRACTS-DOMAIN-BOUNDARY.md` for evidence, disposition and acceptance gates.


## Revision 47 — Environmental reconciliation

Restoration provisions and biological asset measurement delegate to authoritative Valuation, Actuarial, Statistics and Financial Mathematics; Accounting owns recognition. Preserve compatibility pending equivalence.


## Revision 52 — Inventory boundary

NRV measurement delegates to Common Valuation; trace Assets implementation and consumers; Accounting owns recognition and reversal eligibility.

See `reconciliation/INVENTORY-DOMAIN-BOUNDARY.md` (relative to Calculations root). Existing migration inventories remain conditional.


## Revision 53 — Invoicing reconciliation

Invoice totals are not revenue recognition decisions. Accounting supplies recognition and measurement policy; delegate generic arithmetic.

See `reconciliation/INVOICING-DOMAIN-BOUNDARY.md` for evidence, acceptance tests and migration gates.


## Revision 54 — Liabilities reconciliation

Reconcile provisions, lease_accounting and lease_management with Financial Math, Valuation and Accounting; test irregular schedules and zero rates. See `reconciliation/LIABILITIES-DOMAIN-BOUNDARY.md` for gates and evidence.


## Revision 62 — Payables
Settlement discount recognition remains Accounting; numerical compositions consume approved inputs. See `reconciliation/PAYABLES-DOMAIN-BOUNDARY.md`.


## Revision 69 — Receivables
Separate gross receivable and allowance; Accounting owns recognition; fixed ageing rates alone do not establish IFRS 9 compliance. See `reconciliation/RECEIVABLES-DOMAIN-BOUNDARY.md`.


## Revision 70 — Sales
Accounting supplies revenue recognition and allocation basis; pure arithmetic only. See `reconciliation/SALES-DOMAIN-BOUNDARY.md`.


## Revision 80 — Equity Payroll reconciliation
Conditional migration candidate; delegate actuarial, valuation and generic financial mathematics; Payroll, Equity, Ownership, Partnerships, Pensions and Accounting retain domain semantics. Compare pension duplicates and EPS composition before migration. No deletion or Common changes. See `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` relative to Calculations root for 29 path dispositions and acceptance vectors.


## Revision 81 — Group Accounting boundary
Conditional migration candidate. Accounting owns consolidation, recognition and eliminations; Common Valuation owns measurement, Actuarial owns pension models, Financial Mathematics owns reusable allocation and FX arithmetic. Compare duplicate pension, partnership, combination and goodwill paths before migration. Preserve all interfaces until verified parity. See `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` for all 29 path dispositions and numerical vectors. No Common changes or source deletion authorised.


## Revision 82 — IFRS internal boundary
IFRS is a conditional migration candidate. Delegate PV/EIR to Financial Mathematics, valuation to Valuation, actuarial models to Actuarial, credit risk assumptions to Risk; Accounting owns framework selection, recognition and measurement policy. Preserve existing interfaces and compare overlapping measurement formulas before migration. See `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` for individual path dispositions and acceptance vectors. No source migration or finding closure.


## Revision 83 — Market Risk reconciliation
Conditional retention of distinct financial loss compositions only; delegate generic statistics and valuation, preserve interfaces, Risk owns exposure models and Regulatory owns policy. Compare ECL, FX exposure and risk-return contracts before consolidation. See `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` for individual dispositions and acceptance vectors. No source migration authorised.


## Revision 86 — Reporting boundary
Reporting is a conditional migration candidate; no permanent residual approved. Report assembly, XBRL, disclosure and policy remain outside Calculations. Delegate generic sums, ratios and conversions; cross-footing is conditional on uniqueness. ESG methodology belongs to Environmental; project measurement methodology to Projects. Preserve existing interfaces and block migration on missing canonical APIs. See `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` for all 20 path dispositions and numerical vectors. No finding closed.


## Revision 87 — tax boundary
Taxation owns statutory decisions; only unique pure tax compositions over supplied parameters are conditional retention candidates. Delegate generic arithmetic, valuation and allocation. Preserve interfaces pending equivalence; no competing group tax, tax risk or deferred tax engine. See `reconciliation/TAX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No source migration or finding closure authorised.


## Revision 88 — Tax Reporting boundary
Tax Reporting is a conditional migration candidate. Taxation owns statutory determination, Accounting owns current/deferred recognition and reconciliation semantics, Reporting owns XBRL. Delegate reusable ratios, exact arithmetic and dates to canonical Common interfaces. Compare Tax specialist compositions before retaining any numerical residual. Preserve existing interfaces until parity and consumer migration; no fallback, deletion or finding closure. See `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` (Calculations root) for all 20 path dispositions and acceptance vectors.


## Revision 89 — Treasury FX boundary
Conditional retention of unique funding gaps, liquidity buckets, repricing gaps and hedge residual/effectiveness compositions only. Delegate FX, pricing, generic statistics and interest arithmetic; Treasury/Risk/Accounting own policies. See `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No migration or finding closure authorised.


## Revision 124 — targeted source evidence
- provisions.rs (140f822d28e5d63cfabd14fa4b9180ca62b10f48): missing numeric fields default zero, boolean defaults true. Require explicit recognition evidence; Accounting owns decisions, Common supplies pure measurement operations.
- segments.rs (cc6160b0b0c092810d3e26cfb75b457c64f3bb1f): zero-total branch identified; verify undefined ratio handling, complete population and segment methodology before migration.
See reconciliation/SOURCE-RECONCILIATION-124.md. No migration authorized.

### ifrs

- `ifrs/src/lease_management.rs` (blob `78deda27cdf28e680d18e591bdd06f357d2246e3`): Fixed 20% liability allocation and 70% payment principal; missing/invalid amounts become zero. Delegate schedule arithmetic to Financial Math and Calendar; Accounting owns recognition. Fixture opening 10000, periodic rate .01, payment 1000: interest 100, principal 900, closing 9100.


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
- instruments.rs (8e0c5944060062c087e671ad3e16656578d55633): fixed PD multipliers 3, 2.5, 10; simplified loss-rate fallback .01; failed Money conversion zero. Require supplied validated risk parameters, explicit conversion errors, canonical discounting; Accounting owns classification and recognition, Contracts supplies terms, Risk owns model inputs. Verify SPPI and hedge methodology before migration.
- lease_accounting.rs (2b66abec32d10f3036e60d81973ece304bf11d5c): payment amount times 12, sale-leaseback term times 12 and rate divided by 12, transfer_qualified based on PV >= 90% fair value. Require explicit frequency, dates, rate convention, checked period arithmetic and Accounting determination; canonical Financial Math PV and interest. Inspect zero and negative rate branches before migration.
- revenue.rs (6a8ea2b7a39b2cc8654391686035a8638e478d8c): missing progress defaults zero; failed Money conversion zero. Distinguish missing evidence from zero progress. Accounting owns recognition and modifications, Contracts terms; Common exact allocation and discounting. Fixture transaction price 900, SSP 600 and 400 gives 540 and 360; conserve total with explicit rounding.
- share_based.rs (62d9b81087b6c0b6a5b4d4bba241368e82ec53af): local option formula, fixed three-year performance period, failed Money conversion zero. Valuation owns pricing, Statistics distributions, Accounting recognition; explicit time and model inputs, typed errors. Preserve existing interfaces until verified equivalence.
- lib.rs (94617c9b8b772ae61e4735b145576c2aa7a3ace2): lease calculation/payment and provisions wrappers protected; no removal before consumer migration.

See reconciliation/SOURCE-RECONCILIATION-127.md.


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns accounting measurement calculations boundary.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot change custody, settle funds or post a journal.

# Invariants

Observed pinned source `rust/crates/calculations/ifrs/src/interim.rs:33` (`pub struct InterimReportRequest {`): The interim calculation module defines a typed interim-report request independent of its output structures.

Revision 58 source observation at 2187ba166dcc (blob 0899b69b8c45e6ba40b4dd536f2f75dd7b0ece49): The crate separates lease accounting, management, provisions and financial instrument methods.
Proposed qualified behavior: Expose effective calculation profile and units separately from authority to choose policies or post; no real-world compliant issuance from design alone.

Reconciliation rule: Preserve requested period, input edition and source identities in produced calculation metadata; computed interim view alone does not qualify independently reviewed statements.

# Integration

```text
authorized component, measurement or custody evidence
   ↓
accounting measurement calculations boundary
   ↓
qualified asset, inventory or accounting consumers
```

# Scalability

No semantic limit is imposed on qualified components or history. Use explicit budgets, continuation and no silent truncation.

# Determinism

Pin version, unit, policy, effective dates and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

# Errors

Distinguish incomplete, unknown, refused and stale authority.

# Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

# Testing

File-specific proposed acceptance (NotRun): Provide two synthetic requests with equal numeric figures and different period IDs; preserve distinct period references and no reviewed report edition.

Proposed acceptance IDs ASR05, ASR07, ASR08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]