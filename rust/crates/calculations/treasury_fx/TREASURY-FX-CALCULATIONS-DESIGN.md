## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Interest, TVM, cash flows, discounting, annuities, loans, EIR, NPV, IRR, XNPV/XIRR, MIRR; Multi-currency financial arithmetic, allocation, ratios. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Treasury / Accounting. Common ownership review: currency, financial_math, valuation, financial_instruments, statistics. FX types and conversions delegate; translation treatment and treasury operations relocate; option pricing delegates. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## treasury_fx

Treasury models; Common owns currency identity and generic conversion; no trade or payment execution.

Existing paths (inventory only; not approved ownership):

```text
treasury_fx/Cargo.toml
treasury_fx/src/lib.rs
treasury_fx/src/analytics.rs
treasury_fx/src/cash.rs
treasury_fx/src/cash_forecast.rs
treasury_fx/src/credit_derivatives.rs
treasury_fx/src/derivatives.rs
treasury_fx/src/exotics.rs
treasury_fx/src/forwards.rs
treasury_fx/src/fx_hedging.rs
treasury_fx/src/fx_rates.rs
treasury_fx/src/fx_translation.rs
treasury_fx/src/hedging_analytics.rs
treasury_fx/src/liquidity.rs
treasury_fx/src/multi_currency.rs
treasury_fx/src/operations.rs
treasury_fx/src/options.rs
treasury_fx/src/payment_optimization.rs
treasury_fx/src/tests.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
treasury_fx/src/funding/mod.rs
treasury_fx/src/funding/funding_gap.rs
treasury_fx/src/funding/debt_service.rs
treasury_fx/src/funding/refinancing.rs
treasury_fx/src/liquidity/maturity_ladder.rs
treasury_fx/src/liquidity/cash_buffer.rs
treasury_fx/src/liquidity/liquidity_stress.rs
treasury_fx/src/interest_rate/mod.rs
treasury_fx/src/interest_rate/duration.rs
treasury_fx/src/interest_rate/convexity.rs
treasury_fx/src/interest_rate/repricing_gap.rs
treasury_fx/src/hedging/mod.rs
treasury_fx/src/hedging/hedge_ratio.rs
treasury_fx/src/hedging/effectiveness.rs
treasury_fx/src/hedging/residual_exposure.rs
treasury_fx/tests/dated_fx_vectors.rs
treasury_fx/tests/hedge_vectors.rs
treasury_fx/tests/liquidity_vectors.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Specialist exposure and funding arithmetic.

Excluded or delegated: Treasury owns funding, hedge decisions and liquidity policy; Common owns currency, rates, conversion and generic duration; Accounting owns translation policy.

| Candidate file | Required disposition before implementation |
|---|---|
| `treasury_fx/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/analytics.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/cash.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/cash_forecast.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/credit_derivatives.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/derivatives.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/exotics.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/forwards.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/fx_hedging.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/fx_rates.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/fx_translation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/hedging_analytics.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/liquidity.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/multi_currency.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/operations.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/options.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/payment_optimization.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/tests.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/funding/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/funding/funding_gap.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/funding/debt_service.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/funding/refinancing.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `treasury_fx/src/liquidity/maturity_ladder.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/liquidity/cash_buffer.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `treasury_fx/src/liquidity/liquidity_stress.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/interest_rate/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/interest_rate/duration.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `treasury_fx/src/interest_rate/convexity.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `treasury_fx/src/interest_rate/repricing_gap.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/hedging/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/hedging/hedge_ratio.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `treasury_fx/src/hedging/effectiveness.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `treasury_fx/src/hedging/residual_exposure.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |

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

Package-specific requirement: Consume financing terms; Calendar owns schedule dates and Financial Mathematics owns repayment arithmetic.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Delegate conversion arithmetic and rate observation; reject missing rates, preserve rate provenance and direction.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume exchange and financing facts; delegate FX mathematics.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Consume instrument terms and contractual cash-flow parameters; delegate generic financial arithmetic.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

Package-specific requirement: Consume canonical monetary jurisdiction and currency metadata.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Delegate FX observations, source resolution and freshness to Market Data; delegate conversion arithmetic to canonical financial mathematics. Never use a fixed FX table or unknown-rate unity fallback.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Consume approved translation policy and rate observations.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Distinguish physical units from currency and FX semantics.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate FX observations, Money and financial mathematics.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Treasury, Risk, Finance design documents at pinned commit. Treasury design documents existing dependency and mathematical reuse; delegate generic FX, valuation and financial mathematics; no hardcoded rates.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 30 — Risk reconciliation

Preserve unique exposure mathematics; delegate FX observations, conversion and valuation. See `reconciliation/RISK-DOMAIN-BOUNDARY.md` for evidence and verification gates. All dispositions are provisional pending equivalence.


## Revision 31 — Analytics reconciliation

Delegate generic returns and growth; retain only unique treasury compositions with explicit currency and period.

See `reconciliation/ANALYTICS-DOMAIN-BOUNDARY.md` for evidence, disposition and verification gates. All migration decisions remain conditional on equivalence.


## Revision 34 — Treasury reconciliation

# Treasury domain boundary — Revision 34

Source: `rust/crates/domains/treasury/TREASURY-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Complete continuation retrieval (103790 characters); comparison of extracted ownership passages, not a source-code audit.

Evidence: Treasury declares `vimbai_treasury_fx` as a dependency; its design requires mathematical reuse and historical analytical snapshots, assigns reusable amortisation to Financial Mathematics, forecasting to Statistics, instrument definitions to Financial Instruments, pricing to Valuation and hedge accounting applicability to Accounting. Regulatory calculations require applicable jurisdiction-specific requirements.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| FX conversion | Delegate Common Financial Mathematics using supplied Market Data observations | Missing rate errors; explicit quote direction; no implicit unity except identical currency |
| Debt amortisation | Delegate Financial Mathematics and Calendar | Irregular dates, zero rates, principal conservation |
| Liquidity and runway | Retain only unique pure numerical composition | Explicit restricted cash, dated obligations and uncertain receipts; no fabricated inputs |
| Hedge effectiveness | Candidate specialised composition; delegate pricing and statistical primitives | Explicit methodology, aligned observations, zero denominator handling; no eligibility decision |
| FX exposure and stress | Reconcile treasury_fx with market_risk | One implementation per formula; signed exposures, explicit shocks, currency consistency |
| Cash forecasting | Delegate general forecasting to Statistics | Missing observations, uncertainty, reproducible supplied assumptions |
| Regulatory ratios | Candidate parameter-driven formula only | No hardcoded thresholds or legal applicability decisions |

Treasury owns funding decisions, cash restrictions, position records, scenario selection and operational snapshots. Calculations accepts immutable numerical inputs and returns results with method/version and uncertainty; no persistence, network, clock, policy selection or posting. Accounting owns hedge recognition. Preserve existing interfaces until equivalence and consumer compatibility are demonstrated. No deletions authorised. Common and Domains frozen. Findings OVL-065, OVL-066, OVL-116, OVL-210 remain open.


See `reconciliation/TREASURY-DOMAIN-BOUNDARY.md`. Migration requires equivalence and compatibility verification.


## Revision 37 — Investment reconciliation

Delegate derivative pricing; retain only unique hedge mathematics without accounting eligibility decisions.

See `reconciliation/INVESTMENT-DOMAIN-BOUNDARY.md`. All migrations conditional on equivalence; prior content retained as historical design evidence.


## Revision 41 — Banking boundary

Delegate generic FX, interest, fees and amortisation to Common; retain only distinct pure treasury composition. Banking owns observed balances and reconciliation. Test quote direction, missing rates and principal conservation. See `reconciliation/BANKING-DOMAIN-BOUNDARY.md`.


## Revision 44 — Contracts boundary

Trade finance rates and thresholds must be supplied, never hardcoded; reconcile settlement variants with Finance and Risk. See `reconciliation/CONTRACTS-DOMAIN-BOUNDARY.md` for evidence, disposition and acceptance gates.


## Revision 54 — Liabilities reconciliation

Debt amortisation delegates to Financial Math and Calendar; irregular periods and residual conservation required. See `reconciliation/LIABILITIES-DOMAIN-BOUNDARY.md` for gates and evidence.


## Revision 62 — Payables
Payable FX and interest delegate canonical providers; no implicit rate or fixed day count. See `reconciliation/PAYABLES-DOMAIN-BOUNDARY.md`.


## Revision 63 — Payments
Delegate FX arithmetic and rate observations; preserve original currency and explicit quote direction; no missing-rate unity fallback. See `reconciliation/PAYMENTS-DOMAIN-BOUNDARY.md`.


## Revision 67 — Public Finance
Delegate debt servicing mathematics to Common; Treasury owns debt operations. See `reconciliation/PUBLIC-FINANCE-DOMAIN-BOUNDARY.md`.


## Revision 68 — Purchases
Delegate FX conversion; preserve original amounts and reject missing rates. See `reconciliation/PURCHASES-DOMAIN-BOUNDARY.md`.


## Revision 69 — Receivables
Delegate overdue interest, discounting and currency conversion to canonical foundations. See `reconciliation/RECEIVABLES-DOMAIN-BOUNDARY.md`.


## Revision 72 — Trade
Delegate generic FX and financing mathematics; missing cross-currency rates fail. See `reconciliation/TRADE-DOMAIN-BOUNDARY.md`.


## Revision 83 — Market Risk reconciliation
Conditional retention of distinct financial loss compositions only; delegate generic statistics and valuation, preserve interfaces, Risk owns exposure models and Regulatory owns policy. Compare ECL, FX exposure and risk-return contracts before consolidation. See `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` for individual dispositions and acceptance vectors. No source migration authorised.


## Revision 84 — Performance Measures internal boundary
Performance Measures is a conditional migration candidate. Delegate generic ratios, weighting, FX and NRV to canonical Common owners; reconcile profit, throughput and inventory indicators with existing Cost Accounting and Ratios Statements. Analytics owns KPI semantics and interpretation; Accounting owns recognition. Preserve all interfaces until equivalence and consumer migration are verified. See reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md. No source deletion or Common changes authorised.


## Revision 89 — Treasury FX boundary
Conditional retention of unique funding gaps, liquidity buckets, repricing gaps and hedge residual/effectiveness compositions only. Delegate FX, pricing, generic statistics and interest arithmetic; Treasury/Risk/Accounting own policies. See `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No migration or finding closure authorised.


## Revision 91 — Cross-package authority
See `reconciliation/CROSS-PACKAGE-MATHEMATICAL-AUTHORITY.md`. Conditional target only; no source removal until API and consumer parity.

- NPV, IRR, discounting, effective interest: Common Financial Mathematics. Multiple roots explicit; dated cash flows and zero rate.
- Option and derivative pricing: Common Valuation. Model/version and inputs explicit.
- Forecasting, sampling, regression, quantiles: Common Statistics. Preserve method, weighting and uncertainty.
- Financial VaR/ES composition: market_risk. Delegate quantiles; loss sign and tail convention explicit.
- FX observations and conversion: Common Market Data / Financial Mathematics. No missing-rate unity; quote direction and snapshot.
- Liquidity ladder, funding gap, residual hedge: treasury_fx. Treasury supplies cash eligibility, maturity and scenario.


## Revision 92 — Capability interface inventory
See `reconciliation/CAPABILITY-PUBLIC-API-INVENTORY.md` relative to the Calculations root. Proposed contracts are not verified Rust signatures. Preserve all legacy capabilities pending canonical API and consumer parity evidence.


## Revision 93 — Conditional target directory architecture

See `reconciliation/TARGET-DIRECTORY-ARCHITECTURE.md` (relative to calculations root) for the proposed file-level structure. Earlier trees remain migration evidence; no deletion or source change authorised. 

- `treasury_fx/Cargo.toml`: Existing package identity and canonical dependencies
- `treasury_fx/src/lib.rs`: Public exports; forbid unsafe code
- `treasury_fx/src/error.rs`: Package-specific typed errors wrapping Common errors
- `treasury_fx/src/types.rs`: Operation-specific inputs and outputs; reuse Common primitives
- `treasury_fx/tests/vectors.rs`: Reference numerical vectors
- `treasury_fx/tests/properties.rs`: Conservation, determinism and invalid inputs
- `treasury_fx/tests/compatibility.rs`: Legacy API differential tests
- `treasury_fx/src/liquidity/mod.rs`: Module exports; no independent algorithms
- `treasury_fx/src/liquidity/liquidity_gap.rs`: liquidity gap; pure composition only
- `treasury_fx/src/liquidity/funding_gap.rs`: funding gap; pure composition only
- `treasury_fx/src/hedging/mod.rs`: Module exports; no independent algorithms
- `treasury_fx/src/hedging/hedge_residual.rs`: hedge residual; pure composition only
- `treasury_fx/src/hedging/hedge_effectiveness.rs`: hedge effectiveness; pure composition only
- `treasury_fx/src/interest_rate/mod.rs`: Module exports; no independent algorithms
- `treasury_fx/src/interest_rate/repricing_gap.rs`: repricing gap; pure composition only
- `treasury_fx/src/compat/mod.rs`: Temporary forwarding adapters; no new formulas


## Revision 94 — Numerical and dependency contracts

See `reconciliation/DEPENDENCY-NUMERICAL-CONTRACTS.md` relative to Calculations root for all 21 operation contracts, formulas, preconditions and acceptance vectors. These supersede conflicting proposed numerical contracts; historical evidence remains preserved. No source migration authorised.


# Source reconciliation 128

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Repository context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Five files retrieved through EOF; selected implementation lines inspected, not exhaustive semantic review. Previous upstream HTTP 503 bypassed. Inventory: Market Risk 9, Treasury FX 18. Overall 113/179 Rust files retrieved; 0/300 findings closed.

## Market Risk
- credit.rs (39f40233b98489d1b0e9813a9e17be9c75ff5827): composite financial*.7 + qualitative*.3, fixed rating thresholds, lifetime PD constant-hazard conversion with 365-day convention, unexpected loss 2.33*EL, historical PD confidence arithmetic. Risk owns model and calibration; Calendar owns time convention; Statistics owns inference. Retain supplied PD*LGD*EAD composition only if canonical API equivalence warrants it. Validate probabilities, exposure dimensions, horizons, recovery and zero denominators. Fixture .02*.4*100000=800. Unexpected loss is not universally a multiple of EL.
- distress.rs (53b599013f25a102a00080b12e19a1e7ec7357ab): asset and liability denominator guards. Preserve scoring capability pending model equivalence; require explicit model, applicability, missing/undefined ratios, no risk classification policy in Calculations.
- var.rs (e71e2be975a43f066e804dc3ea93e62505ff11d3): weighted volatility multiplied by .85; fixed ES coefficient 2.063 and stress multiples. Replace heuristic diversification with supplied covariance, validated symmetric positive semidefinite matrix and signed exposures; Statistics owns linear algebra and distribution quantiles. Explicit confidence, horizon, distribution and loss sign; distinguish VaR, ES and stress. Two equal weights with volatility .2 each: correlation +1 => .2, 0 => sqrt(.02), -1 => 0; heuristic .17 is not generally valid. Zero net exposure does not imply zero risk. Preserve legacy interfaces pending consumer migration.

## Treasury FX
- fx_rates.rs (0b9923cfd69b2958b0b971ae09b5b03ea7497ee7): local half-up/even rounding, conversion rounded using currency decimal metadata with default 2; formatting and rate lookup. Common Money owns exact rounding, Currency metadata, Market Data observations, Financial Math conversion. Unknown currency/rate explicit errors; same-currency identity only for validated identity. No premature rounding or float-to-money silent fallback. Preserve triangulation and transaction validation compatibility pending equivalence. Fixture EUR100 at supplied USD/EUR1.1 => USD110; missing rate rejected.
- fx_translation.rs (2b65ce40a2afeba6ce642fd2ec2bf200c672c6aa): local closing/average rate multiplication, goodwill translation, exchange difference computed from monetary total times rate difference. Accounting supplies applicable rates and translation methodology; validate complete signed populations and reconciliation residual; do not assume this difference is universally the translation reserve. Exact Money, explicit dates and rate direction.

## Gates
OVL-050,051,058,065,066,069,077,116,150,151,210 remain open. No Rust tests run. No repository, Common, Domains or Ledger Core modifications. Next: remaining 22 files in Market Risk and Treasury FX; detailed body review, canonical APIs and consumer verification outstanding. No deletion authorised.


## Revision 129 source evidence

# Revision 129 — targeted Market Risk and Treasury FX source reconciliation

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Seven files retrieved through EOF via persistent context; selected lines inspected, not exhaustive semantic review. No implementation or tests executed.

| Source relative to calculations | Blob SHA | Evidence and required correction |
|---|---|---|
| market_risk/src/options.rs | 855bef10fe9c56dd3f4c00cdc54f23176bd572d4 | Local Black-Scholes d1, gamma, theta and vega; fixed theta threshold -10000. Delegate pricing and Greeks to Valuation, normal distribution to Statistics; explicit Greek units, expiry and zero-volatility handling; Risk owns thresholds. |
| market_risk/src/regulatory.rs | 17f1d60a9dcf8405b03ffba371359fabff2e620e | Tier1 and total capital ratios use RWA, leverage uses total assets, liquidity uses net loans. Verify denominator definitions against supplied framework; zero denominator undefined; Regulatory owns applicability. |
| market_risk/src/operational.rs | 3faae8a8a2d4e265ec9d12f4e1a04644b1d3940c | max * 2.5 labelled VaR99.9, capital = VaR * beta; invalid inputs zero. No quantile guarantee; supplied model, confidence, horizon and typed errors; Statistics quantiles, Risk/Regulatory methodology. |
| market_risk/src/fraud.rs | 2e27000b31e105cfc077e08e4a73cb8a6c06e0c9 | Fixed score boundaries 70/40; Audit/Risk owns scoring policy, not probability without calibration. |
| treasury_fx/src/liquidity.rs | c4619a27b81ae5e3ae56d01096d4a00ac450396c | net inflows = liabilities * .1, denominator = outflows - inflows * .75, ASF = liabilities * .95, RSF = liquid assets * .5, fixed coverage thresholds. Replace proxies with supplied classified flows and weights; distinguish inflow cap from multiplication; zero denominator typed undefined; Treasury/Risk/Regulatory policy. |
| treasury_fx/src/cash_forecast.rs | 036e1b2fafd6e71d4ea501a5270034539a1e8700 | Chunk ending cash fallback to starting cash, runway conditional on positive burn. Verify empty horizon and period continuity; no fabricated flows; explicit no depletion versus unknown; Statistics forecasting, Treasury assumptions, specialist gap composition candidate. |
| treasury_fx/src/forwards.rs | 0ee19b7f632daf0205f445b911e1ca4d88e5e218 | MTM = notional * (contract forward rate - current spot), sensitivity uses TIME_TO_DELIVERY constant. Require direction, currencies, actual maturity, market forward curve and discounting; Valuation owns pricing; Treasury FX retains hedge residual composition only. |

## Acceptance specifications (not executed)
- LCR supplied eligible assets 150000 / supplied net outflows 100000 = 150%; zero outflows must have explicit status, not fabricated ratio.
- Under a supplied 75% inflow cap, outflows 100 and eligible inflows 40 yield net outflows 60, not 70; inflows 90 yield 25. Framework applicability outside Calculations.
- Cash opening 100 + receipts 40 - payments 180 = -40; no missing flows silently zero.
- Option expiry intrinsic value and zero volatility must follow explicit model contract; no division by zero. Preserve Greek units and signed positions.
- Max loss alone cannot identify a 99.9% quantile. Missing model/observations must not produce certified VaR.
- Preserve all existing public wrappers until canonical APIs and consumers verified. No Common, Domains or Ledger Core changes. No retirement authorised.

Progress: 120/179 Rust files retrieved, 59 remaining; Market Risk 7/9, Treasury FX 5/18. All 300 findings remain open. Next: market_risk lib/tests; treasury_fx analytics, cash, credit_derivatives, derivatives, exotics, fx_hedging, hedging_analytics, lib, multi_currency, operations, options, payment_optimization, tests.


## Revision 130 — source evidence

# Source reconciliation 130 — Treasury FX

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Persistent repository context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Six files retrieved through EOF; selected implementation lines inspected, not exhaustive semantic review.

| Source under treasury_fx/src | Blob SHA | Evidence and required design correction |
|---|---|---|
| credit_derivatives.rs | 9440d2e1c9f60cfaeb558917ec4bf6386c5a42ef | EXPECTED_LOSS_RATE constant; missing spread falls back to position spread; require explicit model inputs, distinguish missing observations; delegate pricing to Valuation. |
| exotics.rs | 7109ad754531ae47b67de61f7e26734daed19a6d | Local Black-Scholes and Greeks; reconcile exotic model semantics and expiry/zero-volatility boundary with Valuation; validate spot/strike and observation schedule. |
| hedging_analytics.rs | eb9d37a921e1c4291ad1ecd490865a3fc36045c7 | Fixed .05 interest, .15 hedge cost multiplier, .02 basis-risk threshold; supplied rates, model and policy; distinguish missing budget price from supplied fallback. |
| multi_currency.rs | ef913957c45776be895e5c7d6c98971601de6d53 | fixed_pair_rate, .002 spread, .01 non-USD charge; Market Data observations, Financial Math conversion, Currency metadata, explicit fee schedule. Transaction and hedge lifecycle outside pure calculations. |
| payment_optimization.rs | 3b99e7a4c9a16c6dda399c370fb576949efc1791 | Missing string and integer inputs default empty/zero; validate supplied constraints, preserve numerical optimisation candidate pending equivalence; no execution. |
| options.rs | 51e7d33cd97bbd36fcf8a98419bf62ef940157fa | Local Greeks, theta warning -10000; canonical Valuation and Statistics; explicit Greek units and portfolio aggregation, policy outside. |

Acceptance specifications (not executed): debt 100000 at .08 yields interest 8000; shock +.02 yields 10000 and incremental 2000. Missing rate is an error, not .05. Currency conversion must use supplied rate and fee; zero fee differs from missing fee. Expired option intrinsic value and zero-volatility limits must follow canonical model contract. Signed hedge exposure +100 and -80 yields residual +20; preserve units and exact monetary settlement. Compare option pricing across Market Risk, Treasury FX, exotics and IFRS share-based interfaces before migration. No removal or Common changes authorized.

Progress: Treasury FX 11/18, Market Risk 7/9; overall 126/179 retrieved. Remaining in these packages: market_risk lib/tests; treasury_fx analytics, cash, derivatives, fx_hedging, lib, operations, tests. 0/300 findings formally closed. OVL-048,050,051,058,065,066,069,116,151,210 remain open. Canonical API and consumer verification, exhaustive source review and independent tests outstanding.


## Revision 131 source evidence

# Source reconciliation 131 — Market Risk and Treasury FX

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Repository context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Nine files retrieved to EOF; targeted inspection only. Overall 135/179; Market Risk 9/9; Treasury FX 18/18. No finding closed; no Rust tests executed.

| Source relative to calculations/ | Blob SHA | Requirement |
|---|---|---|
| market_risk/src/lib.rs | e851005b5db0751cb4d79b7a766bcc95b845489f | Preserve exports; detailed consumer review pending. |
| market_risk/src/tests.rs | 53e899be1f8a703464f6765643c73c8f80fed537 | Preserve put-call parity regression; verify canonical pricing equivalence. |
| treasury_fx/src/analytics.rs | 11b1494f27ce809ada9501f0bf6e975aadfbb163 | Preserve analyze_treasury interface; detailed ownership review pending. |
| treasury_fx/src/cash.rs | ba8aaf35fa40b17611a12d67ff424a23e7eaa7ff | Explicit cash threshold instead of default 10000; Calendar owns date arithmetic; Banking/Accounting own reconciliation workflow. |
| treasury_fx/src/derivatives.rs | c58c06fa7b9a1c1e14b57e3e2d351e192ba3a983 | Missing FX must not default to 1; validate OIS versus contractual rate semantics; delegate swaps to Valuation; supplied risk thresholds instead of 1m or 10%. |
| treasury_fx/src/fx_hedging.rs | ea6176bfd54c4f609e609d01337ae084e74444be | Market Data supplies rates; explicit fee model instead of 0.002 or volatility times 0.1; confidence and model parameters explicit; verify potential loss units and factor 100. |
| treasury_fx/src/operations.rs | 81f5ec963ad42395a3beee3dad5e549432d6c916 | Validate missing versus zero monetary input; Treasury owns operations. |
| treasury_fx/src/lib.rs | 2fb690a8709349a85b7c183dec631719e8a5a68e | Preserve exports; consumer verification pending. |
| treasury_fx/src/tests.rs | 641c10c83a4cd16d1c6c5447357ccb374f75b328 | Existing theta quirk versus textbook fixture requires explicit compatibility decision; do not silently change units or convention. |

## Numerical acceptance fixtures
- EUR 100000 at USD/EUR 1.10 = USD 110000; missing rate typed error, not USD 100000. Same currency identity is distinct from missing cross-currency observation.
- Signed exposure +100 and hedge -80 gives residual +20; offset 80% under explicitly supplied convention. Zero exposure ratio undefined.
- Calendar leap-day transition 2024-02-28 + 1 day = 2024-02-29; invalid date explicit error. No local calendar implementation.
- Option parity under zero dividends: C-P=S-K exp(-rT); verify tolerances, expiry, units and theta convention against canonical model.

## Authority and migration gates
Market Risk candidates: loss tail, credit loss, risk weighted exposure compositions. Treasury FX candidates: liquidity, funding, repricing gaps, hedge residual and effectiveness. Common Calendar, Money, Currency, Market Data, Financial Math, Statistics and Valuation remain authoritative. Banking, Accounting, Risk, Treasury and Analytics own workflows and policy. Preserve all interfaces and specialist capabilities until canonical APIs, independent fixtures, consumers and compatibility are verified. OVL-050, 058, 065, 066, 069, 116, 151, 210 remain open. No changes outside Calculations design documents. Next: Performance Measures, Ratios Statements, Tax, Tax Reporting (44 remaining Rust files).


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns pure Treasury/FX methods.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/calculations/treasury_fx/src/lib.rs:15` (`pub mod fx_translation;`): The treasury calculation facade declares translation as a separate calculation module from other treasury and FX functions.

Revision 56 source observation at 2187ba166dcc (blob 5e495733660669733244702775ce3734770d8338): The crate separates quote conversion, risk, liquidity and options.
Proposed qualified behavior: Preserve compatibility results with labels. Qualified method returns provenance and coverage, never a provider quote, trade, official position or journal.

Reconciliation rule: Preserve source currency basis, observation date and supplied conversion-reference edition alongside translated calculation output; no actual transaction or settlement is implied.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
pure Treasury/FX methods
   ↓
qualified reconciliation and treasury consumers
```

# Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Given two synthetic translated records with same presented amount but distinct conversion reference IDs, preserve both source editions and no verified external currency movement.

Proposed acceptance IDs LQX05, LQX10, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]