## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Multi-currency financial arithmetic, allocation, ratios. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Accounting / Partnerships. Common ownership review: valuation, actuarial, financial_math. consolidation, goodwill, elimination and recognition relocate; valuation and pension models delegate. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## group_accounting

Consolidation arithmetic; Accounting and Ownership determine perimeter and recognition.

Existing paths (inventory only; not approved ownership):

```text
group_accounting/Cargo.toml
group_accounting/src/lib.rs
group_accounting/src/business_combination.rs
group_accounting/src/buyout.rs
group_accounting/src/combination.rs
group_accounting/src/consolidation.rs
group_accounting/src/consolidation_views.rs
group_accounting/src/divestiture.rs
group_accounting/src/impairment.rs
group_accounting/src/partnership.rs
group_accounting/src/pension.rs
group_accounting/src/tests.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
group_accounting/src/acquisition/mod.rs
group_accounting/src/acquisition/goodwill.rs
group_accounting/src/acquisition/purchase_price_allocation.rs
group_accounting/src/acquisition/non_controlling_interest.rs
group_accounting/src/acquisition/contingent_consideration.rs
group_accounting/src/elimination/mod.rs
group_accounting/src/elimination/intercompany_balances.rs
group_accounting/src/elimination/intercompany_profit.rs
group_accounting/src/elimination/dividends.rs
group_accounting/src/ownership_changes/mod.rs
group_accounting/src/ownership_changes/step_acquisition.rs
group_accounting/src/ownership_changes/loss_of_control.rs
group_accounting/src/equity_method/mod.rs
group_accounting/src/equity_method/associates.rs
group_accounting/src/equity_method/joint_ventures.rs
group_accounting/tests/consolidation_vectors.rs
group_accounting/tests/elimination_conservation.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Arithmetic on caller-selected group facts.

Excluded or delegated: Accounting owns consolidation perimeter, control, acquisition treatment, eliminations, goodwill recognition and equity method. No journal or consolidated statement generation.

| Candidate file | Required disposition before implementation |
|---|---|
| `group_accounting/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/business_combination.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/buyout.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/combination.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/consolidation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/consolidation_views.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/divestiture.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/impairment.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/partnership.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/pension.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/tests.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/acquisition/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/acquisition/goodwill.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/acquisition/purchase_price_allocation.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `group_accounting/src/acquisition/non_controlling_interest.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/acquisition/contingent_consideration.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/elimination/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/elimination/intercompany_balances.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/elimination/intercompany_profit.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/elimination/dividends.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/ownership_changes/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/ownership_changes/step_acquisition.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `group_accounting/src/ownership_changes/loss_of_control.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `group_accounting/src/equity_method/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `group_accounting/src/equity_method/associates.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `group_accounting/src/equity_method/joint_ventures.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |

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

Common Actuarial owns specialist actuarial models, including insurance, pensions, employee benefits, mortality, reserving, calibration and life-contingent mathematics. Common Statistics owns general probability and survival statistics; Financial Mathematics owns reusable discounting. No independent actuarial implementation or fallback is authorised. Consume actuarial measurements; Accounting owns consolidation treatment. Missing canonical APIs block migration; preserve consumers and feature coverage. Earlier proposed paths are inventories, not implementation approval. See `reconciliation/ACTUARIAL-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 12 controlling calendar boundary

Delegate temporal primitives, day counts, business-day adjustments, fiscal calendars, recurrence and financial schedules to Common Calendar. Earlier conflicting proposed paths are migration inventory only. See reconciliation/CALENDAR-DESIGN-COMPARISON.md. No Common changes authorised.


## Revision 13 controlling classification boundary

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only. Consume versioned crosswalks; consolidation policy stays with Accounting. See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.

Package-specific requirement: Consume partnership and organisational agreements; Accounting owns consolidation and recognition.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Consume Accounting translation policy and canonical rate arithmetic; do not implement consolidation policy.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume economic facts; do not infer control or recognition from event type.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Consume authoritative instrument and ownership facts; Accounting owns consolidation.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

Package-specific requirement: Consume resolved cross-jurisdictional context; Accounting owns treatment.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Consume approved historical FX observations; Accounting owns translation policy.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Delegate consolidation, goodwill and elimination policy to Accounting; preserve numerical equivalence.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Aggregate only compatible quantities under approved scope.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate consolidation recognition and policy.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Accounting design documents at pinned commit. Section 3.1 assigns consolidation and elimination accounting to Accounting. Retain only numerical composition with explicit scope and supplied adjustments.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 27 — Accounting boundary

Apply `reconciliation/ACCOUNTING-DOMAIN-BOUNDARY.md` as the controlling reconciliation checkpoint. Interim numerical schedules are not ledger postings. Recognition, classification, consolidation policy and statement preparation remain Accounting responsibilities. Retain only unique pure numerical compositions after canonical delegation and equivalence verification.


## Revision 36 — Payroll boundary

Reconcile pension roll-forwards with equity_payroll and Common Actuarial; accounting recognition stays outside pure mathematics.

See `reconciliation/PAYROLL-DOMAIN-BOUNDARY.md` for evidence and verification gates. No deletion authorised.


## Revision 48 — Equity boundary

Consume explicit ownership fractions and accounting scope; percentage alone cannot determine control. Preserve existing algorithms until equivalence and migration are verified.


## Revision 50 — Identity boundary

Do not infer control from ownership percentages. Consume authoritative control and ownership inputs; generic arithmetic delegates to Common. See `reconciliation/IDENTITY-DOMAIN-BOUNDARY.md` for evidence and acceptance gates.


## Revision 51 — Insurance boundary

See `reconciliation/INSURANCE-DOMAIN-BOUNDARY.md`. Delegate actuarial pricing, claims development and life contingencies to Common Actuarial; generic probability to Statistics. Retain only demonstrably unique pure numerical compositions with explicit policy inputs. No insurance administration or recognition. Missing canonical APIs block migration; preserve existing interfaces until equivalence is proven.


## Revision 54 — Liabilities reconciliation

Pension roll-forward arithmetic must conserve movements; actuarial projections delegate and recognition remains Accounting. See `reconciliation/LIABILITIES-DOMAIN-BOUNDARY.md` for gates and evidence.


## Revision 59 — NPO reconciliation

See `reconciliation/NPO-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve specialised costing and variance mathematics; delegate generic allocation, ratios, discounting and statistics. SROI composition is conditional on unique responsibility and explicit assumptions. No independent fund balance, spending policy, recognition or consolidation authority. Require exact allocation conservation and explicit invalid denominators; migration conditional on equivalence.


## Revision 60 — Ownership reconciliation

See `reconciliation/OWNERSHIP-DOMAIN-BOUNDARY.md` relative to calculations root. Exact rational interests and Money replace authoritative binary floating point. Preserve unique dilution, settlement, merger and consolidation numerical compositions only after equivalence; delegate generic arithmetic and valuation. Verified ownership/control inputs required; no universal threshold, registry, legal control determination or posting. Cyclic models require explicit semantics and verified convergence.


## Revision 61 — Partnerships
Do not infer consolidation or journal treatment from partner fractions; consume approved numerical inputs. See `reconciliation/PARTNERSHIPS-DOMAIN-BOUNDARY.md`.


## Revision 64 — Pensions
Reconcile pension.rs with equity_payroll; distinguish net interest, actual return, remeasurement and ceiling adjustments. See `reconciliation/PENSIONS-DOMAIN-BOUNDARY.md`.


## Revision 78 controlling capital valuation reconciliation
Delegate DCF, IRR, TVM, returns and appraisal mathematics to canonical Financial Mathematics and Valuation; preserve interfaces and prohibit duplicate fallback algorithms. Finance/Investment own decisions; Equity/Ownership own corporate events; Accounting owns recognition. See reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md for individual path dispositions and numerical vectors. No source migration authorised.


## Revision 80 — Equity Payroll reconciliation
Conditional migration candidate; delegate actuarial, valuation and generic financial mathematics; Payroll, Equity, Ownership, Partnerships, Pensions and Accounting retain domain semantics. Compare pension duplicates and EPS composition before migration. No deletion or Common changes. See `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` relative to Calculations root for 29 path dispositions and acceptance vectors.


## Revision 81 — Group Accounting boundary
Conditional migration candidate. Accounting owns consolidation, recognition and eliminations; Common Valuation owns measurement, Actuarial owns pension models, Financial Mathematics owns reusable allocation and FX arithmetic. Compare duplicate pension, partnership, combination and goodwill paths before migration. Preserve all interfaces until verified parity. See `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` for all 29 path dispositions and numerical vectors. No Common changes or source deletion authorised.


## Revision 82 — IFRS internal boundary
IFRS is a conditional migration candidate. Delegate PV/EIR to Financial Mathematics, valuation to Valuation, actuarial models to Actuarial, credit risk assumptions to Risk; Accounting owns framework selection, recognition and measurement policy. Preserve existing interfaces and compare overlapping measurement formulas before migration. See `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` for individual path dispositions and acceptance vectors. No source migration or finding closure.


## Revision 85 — Ratios Statements boundary
Conditional migration only; generic ratios and growth delegate to Financial Mathematics, trend methods to Statistics. Accounting owns statements and consolidation, Reporting presentation, Analytics interpretation, Ledger Core recorded balances. No independent ledger replay or classification. Explicit denominator, period, currency, scope and snapshot; missing distinct from zero; no implicit annualisation. Preserve consumers pending parity. See `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md`.


## Revision 124 — targeted source evidence
- business_combination.rs (3aa912560b16a08a4c0e9a43e15f846f49c08ab7): numeric JSON defaults zero; goodwill recognition defaults true. Accounting owns recognition; require explicit evidence and preserve exact consideration/net asset arithmetic.
- impairment.rs (d88f24ebd5f0d93e52f84c6e4e341dcbd8c4fc76): CGU and recoverable amount interface identified; reconcile measurement with Valuation and recognition/allocation with Accounting; no claim of formula equivalence yet.
- pension.rs (b03543be8342abcd634ebbce9022edd702a20291): zero actual return triggers fallback, as in equity_payroll/pension.rs. Distinguish absent from zero; preserve roll-forward until canonical Actuarial/Pensions/Accounting interfaces verified.
See reconciliation/SOURCE-RECONCILIATION-124.md. No migration authorized.

### group_accounting

- `group_accounting/src/buyout.rs` (blob `899b7e12e6f901c11c2db666f02c70ca5bb1530c`): Duplicate buyout/goodwill with Equity Payroll; zero total share requires typed validation.
- `group_accounting/src/combination.rs` (blob `bc794d3c822b38c0acc8dc7467bdc75df08c947e`): Acquisition and goodwill recognition overlap business_combination; Accounting owns recognition.
- `group_accounting/src/divestiture.rs` (blob `a18593b54ffcfd17229055ae062825c8f0015641`): Separate disposal arithmetic from Accounting treatment; preserve wire compatibility.
- `group_accounting/src/partnership.rs` (blob `90f90965c26fdcfa97085e52c1286d58759eb005`): Zero sum shares defaults to equal weights; require supplied agreement and exact allocation.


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


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns pure group accounting outcomes.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/calculations/group_accounting/src/consolidation.rs:121` (`pub struct ConsolidationRequest {`): The group calculation module declares a consolidation request separately from its result structure.

Revision 53 source observation at 2187ba166dcc (blob 262eae5164e084bd03abcf786643bb4d9f2997fe): Compiled group calculations include consolidation, divestiture and acquisition pathways.
Proposed protected behavior: Pin effective control perimeter and exact translation basis, do not treat pure diagnostic as publication or posting.

Reconciliation rule: Retain member identity, source statement edition and currency basis independently for each submitted calculation row; result cannot imply member ledger mutation.

# Integration

```text
authorized dated ownership and financial evidence
   ↓
pure group accounting outcomes
   ↓
qualified entity and group report consumers
```

# Scalability

No semantic limit is imposed on eligible holders, group members or accounting editions. Charge explicit resource budgets.

# Determinism

Freeze versioned assumptions, scope, units and stable ordering.

# Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

# Testing

File-specific proposed acceptance (NotRun): Compare two mock consolidation requests differing only one member source edition; preserve distinct request provenance and no changes to member-ledger state.

Proposed acceptance IDs GCX06, GCX11, GCX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

---

## Revision 53: qualified group cut and ownership evidence

**Membership and control.** Freeze immutable group ID and consolidation edition with effective member/control intervals, scoped authorizations per Book, declared reporting basis, exact entity trial balance cuts and currency conversion evidence. Distinguish equity units/class, economic interest, legal control, holder identity and actor permissions. Validate effective dates and ownership changes with responsible owner. No percentage creates a Book grant, no display name identifies party, and reporting overlay must not write member ledgers. If required members or FX evidence missing, retain allowed native statements and mark incomplete. Time and membership snapshots are authoritative facts, not caller labels.

**Movements.** Corporate, partnership, fund and restricted cash flows are distinct. Freeze record date/approved terms, scoped holder or partner and exact values. Prove receipt/application separately from declaration or forecast. For reciprocal eliminations match same approved entity pair, counterpart references, currency/FX basis, amount, direction and cut, with explicit exact residual or review. Do not infer matches from equal totals. Compute group-only adjustments and authorised role-specific NCI/goodwill evidence under same cut. Do not convert an elimination into constituent journal or cash. Pledge, realised/received, restricted application and settled obligation must remain independent, as do derived math, approved recognition and durable posting.

**Release and recovery.** Qualified edition includes precise source cuts, complete authorised member coverage, cross-report validation, exact artifact digest and approved audience. Hold if any member, rule or proof unresolved; release requires current authorization and recipient evidence separately. Corrections and scope changes produce linked editions rather than replacing published content. Record operation keys with canonical digest and typed immutable receipts; recover Unknown with original owner lookup rather than repost. Qualified imports distinguish historical status from proven financial effects and cannot activate authority on restored balances alone. GCX01–GCX13 are synthetic design fixtures and not implementation results.
