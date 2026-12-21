## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Multi-currency financial arithmetic, allocation, ratios. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Accounting / Analytics / Reporting. Common ownership review: financial_math, statistics. trial balance reads Ledger authority; statements and consolidation relocate; generic ratios delegate where covered. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## ratios_statements

Ratios and arithmetic over authoritative balances; no independent ledger or chart of accounts.

Existing paths (inventory only; not approved ownership):

```text
ratios_statements/Cargo.toml
ratios_statements/src/lib.rs
ratios_statements/src/comparative.rs
ratios_statements/src/consolidation.rs
ratios_statements/src/income_statement.rs
ratios_statements/src/interim_reporting.rs
ratios_statements/src/investor_metrics.rs
ratios_statements/src/ledger_controls.rs
ratios_statements/src/management_accounts.rs
ratios_statements/src/management_pack.rs
ratios_statements/src/ratio_analysis.rs
ratios_statements/src/ratios.rs
ratios_statements/src/segment_reporting.rs
ratios_statements/src/statements.rs
ratios_statements/src/trading_account.rs
ratios_statements/src/trial_balance.rs
ratios_statements/src/working_capital.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
ratios_statements/src/ratio_models/mod.rs
ratios_statements/src/ratio_models/liquidity.rs
ratios_statements/src/ratio_models/profitability.rs
ratios_statements/src/ratio_models/solvency.rs
ratios_statements/src/ratio_models/efficiency.rs
ratios_statements/src/ratio_models/leverage.rs
ratios_statements/src/ratio_models/coverage.rs
ratios_statements/src/comparisons/mod.rs
ratios_statements/src/comparisons/horizontal.rs
ratios_statements/src/comparisons/vertical.rs
ratios_statements/src/comparisons/common_size.rs
ratios_statements/src/comparisons/trend_index.rs
ratios_statements/tests/ratio_vectors.rs
ratios_statements/tests/zero_denominators.rs
ratios_statements/tests/authoritative_balance_inputs.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Ratios on supplied numerators and denominators.

Excluded or delegated: Accounting and Reporting own statements and classifications; Ledger Core owns balances. No trial balance construction or account classification.

| Candidate file | Required disposition before implementation |
|---|---|
| `ratios_statements/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/comparative.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/consolidation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/income_statement.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/interim_reporting.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/investor_metrics.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ledger_controls.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/management_accounts.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/management_pack.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ratio_analysis.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ratios.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/segment_reporting.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/statements.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/trading_account.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/trial_balance.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/working_capital.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ratio_models/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ratio_models/liquidity.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ratio_models/profitability.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `ratios_statements/src/ratio_models/solvency.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ratio_models/efficiency.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ratio_models/leverage.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/ratio_models/coverage.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/comparisons/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/comparisons/horizontal.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/comparisons/vertical.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `ratios_statements/src/comparisons/common_size.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `ratios_statements/src/comparisons/trend_index.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |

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

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only. Consume approved account classifications; do not infer normal balance or statement grouping from unknown codes. See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume recognized financial measures; never derive journal entries from events.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Consume validated measurements; no independent instrument registry.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Apply the boundary to any market-dependent proposed function; otherwise no new market-data dependency is required.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Separate ratio mathematics from disclosure and statement semantics.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Distinguish dimensionless ratios from compound units.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Separate statement construction from numerical ratios.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Accounting, Analytics design documents at pinned commit. Accounting owns statement semantics; Common owns generic ratio arithmetic. No independent ledger queries.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 27 — Accounting boundary

Apply `reconciliation/ACCOUNTING-DOMAIN-BOUNDARY.md` as the controlling reconciliation checkpoint. Interim numerical schedules are not ledger postings. Recognition, classification, consolidation policy and statement preparation remain Accounting responsibilities. Retain only unique pure numerical compositions after canonical delegation and equivalence verification.


## Revision 31 — Analytics reconciliation

Reconcile ratio_analysis, investor_metrics, working_capital and comparative against Financial Mathematics. Test zero denominators and negative baselines.

See `reconciliation/ANALYTICS-DOMAIN-BOUNDARY.md` for evidence, disposition and verification gates. All migration decisions remain conditional on equivalence.


## Revision 35 — Reporting reconciliation

Delegate generic ratios and growth; validate comparable periods, units and currency; undefined denominators remain explicit. See `reconciliation/REPORTING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Earlier conflicting ownership proposals are subordinate to this boundary; migration remains conditional.


## Revision 55 — Logistics reconciliation

Shipment profitability delegates existing ratio and monetary arithmetic; missing costs not zero. See `reconciliation/LOGISTICS-DOMAIN-BOUNDARY.md`.


## Revision 62 — Payables
Working capital ratios require consistent periods, currencies and authoritative supplied balances; zero denominator undefined. See `reconciliation/PAYABLES-DOMAIN-BOUNDARY.md`.


## Revision 63 — Payments
Settlement and working capital inputs must distinguish observed and estimated amounts; no implied confirmation. See `reconciliation/PAYMENTS-DOMAIN-BOUNDARY.md`.


## Revision 67 — Public Finance
Reconcile fiscal ratio candidates with existing generic ratio authority; distinguish unavailable and undefined denominators. See `reconciliation/PUBLIC-FINANCE-DOMAIN-BOUNDARY.md`.


## Revision 69 — Receivables
Collection ratios require explicit eligible population and denominator; zero denominator undefined. See `reconciliation/RECEIVABLES-DOMAIN-BOUNDARY.md`.


## Revision 70 — Sales
Reconcile margin formulas with performance measures; no duplicated ratio engine. See `reconciliation/SALES-DOMAIN-BOUNDARY.md`.


## Revision 73 — Transport
Journey profitability uses supplied revenue and cost; zero denominator undefined. See `reconciliation/TRANSPORT-DOMAIN-BOUNDARY.md`.


## Revision 84 — Performance Measures internal boundary
Performance Measures is a conditional migration candidate. Delegate generic ratios, weighting, FX and NRV to canonical Common owners; reconcile profit, throughput and inventory indicators with existing Cost Accounting and Ratios Statements. Analytics owns KPI semantics and interpretation; Accounting owns recognition. Preserve all interfaces until equivalence and consumer migration are verified. See reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md. No source deletion or Common changes authorised.


## Revision 85 — Ratios Statements boundary
Conditional migration only; generic ratios and growth delegate to Financial Mathematics, trend methods to Statistics. Accounting owns statements and consolidation, Reporting presentation, Analytics interpretation, Ledger Core recorded balances. No independent ledger replay or classification. Explicit denominator, period, currency, scope and snapshot; missing distinct from zero; no implicit annualisation. Preserve consumers pending parity. See `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md`.


## Revision 86 — Reporting boundary
Reporting is a conditional migration candidate; no permanent residual approved. Report assembly, XBRL, disclosure and policy remain outside Calculations. Delegate generic sums, ratios and conversions; cross-footing is conditional on uniqueness. ESG methodology belongs to Environmental; project measurement methodology to Projects. Preserve existing interfaces and block migration on missing canonical APIs. See `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` for all 20 path dispositions and numerical vectors. No finding closed.


## Revision 133 — source evidence

# Source reconciliation 133 — Ratios Statements

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Eight files retrieved to EOF through repository context; targeted excerpts inspected, not exhaustive semantic review.

| Source (ratios_statements/src/) | Blob SHA | Evidence and required disposition |
|---|---|---|
| ratios.rs | 8bd9b5e69987b84683bf9163ac6256d2443257ae | EBIT defaults to net income; market cap defaults to equity times three; fixed score thresholds. Require evidence and canonical ratios. |
| ledger_controls.rs | 56c52007f10e830d7c31a0073b83c4589239388f | Coverage ratio zero denominator branches; canonical Financial Math; inspect exact branch semantics before migration. |
| trial_balance.rs | 07550b71da04566028ad604d25b71071bc2c6347 | Missing numeric values default zero; generate/validate/adjusted interfaces. Ledger Core retains authoritative integrity; Accounting owns adjustments; pure residual only. |
| statements.rs | 05029f6df182b533871e4a106ae0cc27dac6398d | Missing statements default empty; fixed health scoring. Accounting and Reporting own preparation; preserve missingness. |
| income_statement.rs | 057e69bafc01095526e1c949adaca6924dbadff9 | Tax computed on positive pretax profit; require authoritative tax treatment, not a universal tax formula. |
| trading_account.rs | 02ea62d83cd14a1c43d031308f21473440b911f6 | Gross profit percentage zero-denominator branch; preserve arithmetic via canonical API. |
| interim_reporting.rs | e2b5e31f6e2c0b3fbb940aa667da739ae15ec975 | Default STANDARD_TAX_RATE; require supplied applicable rate. |
| segment_reporting.rs | 52c97c1d03d1c337e80e09a017f84e01eba4219b | Local rounding, zero denominator branches, generated segment identifiers; Accounting/Reporting own classification and presentation. |

## Acceptance fixtures
- Equity 500000 with absent market cap: unavailable, not 1500000. Missing EBIT remains missing.
- Debits 10000+5000, credits 12000+3000: residual zero, not proof of ledger integrity. Use exact Money; no posting or adjustment authority in Calculations.
- Zero denominator: typed undefined result; no invented ratios. Preserve signed inputs and explicit rounding.
- Missing statutory rate: explicit missing input, not default rate.

## Migration gates
Retain all interfaces until canonical APIs, consumers, exact numerical equivalence and error semantics are verified. No changes to Common, Domains, Ledger Core or repository source. OVL-059, 069, 071, 072, 073, 116, 210 remain open; no Rust tests executed. Ratios Statements remains transitional. Source retrieval 151/179; package 8/16. Next: comparative, consolidation, investor_metrics, lib, management_accounts, management_pack, ratio_analysis, working_capital.


## Revision 134 — source evidence

# Source reconciliation 134 — Ratios Statements

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Repository context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Eight files retrieved to EOF; targeted inspection, not exhaustive semantic review.

| File under ratios_statements/src | Blob SHA | Evidence and design requirement |
|---|---|---|
| comparative.rs | 77e1b1cef492ff9cddeaac78ea3af99c574449f9 | generate_periods uses BASE_REVENUE and fixed 5% increment; synthetic scenarios must be labelled and isolated from actuals. Validate zero baseline, delegate CAGR and variance. |
| consolidation.rs | c0e7e953d78f6bd68315d05da4b080478d8d5187 | Missing revenue 2m, profit 300k, assets 5m, liabilities 2.5m; ownership-weighted revenue/profit and averaged NCI; separate NCI defaults profit 500k equity 2.5m; goodwill bases 6m and 1.5m. Require actual evidence, full balances for controlled entities under full consolidation, per-entity NCI; Accounting owns treatment. |
| investor_metrics.rs | 7edd4b40e7dba4c42ad07faede36e418d2cdac81 | Local DuPont, turnover, CROIC, EVA, EPS; 365-day assumption; Money parse failure zero. Delegate generic math, protect EPS specialist capability until equivalent. |
| lib.rs | f3edc1c6d0a2f3bf43921097db029662ba82cef5 | JSON wrappers include trial balance and management; numeric conversion fallback zero. Preserve signatures pending consumer verification. |
| management_accounts.rs | 04bb38b9a4179d02d7ab46dfe984c485ca38bc88 | Numeric defaults and local ratios; Accounting/Reporting own statements, Common owns arithmetic. |
| management_pack.rs | cbb4a1a2d58d7e56efbe141b50fa4d2d29a2664b | Default revenue 10m, KPI 90/100 thresholds, malformed inputs zero. Explicit scenario inputs and Analytics policy. |
| ratio_analysis.rs | 559627fd846597c894e236bd6f75881e66e4404e | Market cap equity times three, missing peer metrics zero, first exact-match percentile fallback index zero. Common Statistics explicit tie/rank convention and missingness; Market Data observations. |
| working_capital.rs | 3f82e6ca58fd64e7f029a746f34be29f26c786ad | Fixed 365 days in one path, supplied days in another, fixed 60/90 thresholds. Explicit period and denominator convention, supplied financing rates; Finance/Treasury decisions. |

## Verification requirements (not executed)
- Full consolidation before eliminations: parent revenue 1m, controlled subsidiaries 500k and 300k at 80% and 60% ownership: 1.8m, not 1.58m. Subsidiary profit 100k and 50k gives NCI 20k + 20k = 40k assuming proportional attribution and no adjustments.
- Missing subsidiary balances or market cap must remain missing; no synthetic actuals. Explicit simulation only.
- DSO 30, DIO 45, DPO 20 gives CCC 55 days; zero denominator typed undefined; no universal favourable label.
- Preserve all interfaces and tests; no migration or retirement until canonical API, numerical equivalence and consumer verification. Calculations does not own ledger integrity, accounting recognition or reporting.

## Status
Ratios Statements 16/16 retrieved; total 159/179 (88.8%); 14/16 packages retrieved. Tax 11 and Tax Reporting 9 remain. OVL-059, 065, 069, 071, 073, 116, 148, 210 remain open; 0/300 closed. No Rust tests run; no repository edits.


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns pure statement/report transformations.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/calculations/ratios_statements/src/comparative.rs:15` (`pub struct PeriodData {`): The comparative calculation module uses a typed period-data record independently from computed comparison output.

Revision 53 source observation at 2187ba166dcc (blob ffd1d7ef182e5a805d10caa0ea38add5b32aaee0): Crate includes multiple calculation, comparison and reporting views.
Proposed protected behavior: Qualified interpretation requires pinned entity/group cuts, exact currencies, typed data quality and owner-specific publication status.

Reconciliation rule: Record each comparison period identity and exact input reference independently; equal results do not qualify same source cuts.

# Integration

```text
authorized dated ownership and financial evidence
   ↓
pure statement/report transformations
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

File-specific proposed acceptance (NotRun): Compare mock periods with equal values and different source dates; preserve both input references and no verified economic comparability absent compatible basis.

Proposed acceptance IDs GCX05, GCX11, GCX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]