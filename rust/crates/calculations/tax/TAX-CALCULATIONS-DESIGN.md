## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Cost of capital, fees, curves, probability-weighted financial arithmetic, depreciation, alternative finance. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Taxation. Common ownership review: financial_math, jurisdiction, standards. tax rules, filings, risk and statutory selection relocate; generic arithmetic delegates. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## tax

Tax arithmetic over effective-dated rules; Taxation owns obligations and Regulatory owns rule references.

Existing paths (inventory only; not approved ownership):

```text
tax/Cargo.toml
tax/src/lib.rs
tax/src/capital_gains.rs
tax/src/corporate.rs
tax/src/filings.rs
tax/src/group.rs
tax/src/rd_credit.rs
tax/src/returns.rs
tax/src/risk.rs
tax/src/service.rs
tax/src/statutory.rs
tax/src/transfer_pricing.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
tax/src/direct/mod.rs
tax/src/direct/personal_income.rs
tax/src/direct/progressive_bands.rs
tax/src/direct/corporate_income.rs
tax/src/direct/withholding.rs
tax/src/indirect/mod.rs
tax/src/indirect/value_added.rs
tax/src/indirect/sales_tax.rs
tax/src/indirect/excise.rs
tax/src/indirect/customs.rs
tax/src/adjustments/mod.rs
tax/src/adjustments/allowances.rs
tax/src/adjustments/loss_carryforward.rs
tax/src/adjustments/credits.rs
tax/src/adjustments/apportionment.rs
tax/src/international/mod.rs
tax/src/international/foreign_tax_credit.rs
tax/src/international/treaty_calculations.rs
tax/src/international/minimum_tax.rs
tax/tests/effective_dated_rules.rs
tax/tests/unknown_jurisdiction.rs
tax/tests/progressive_bands.rs
tax/tests/tax_reconciliation.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Arithmetic over explicitly supplied tax parameters.

Excluded or delegated: Taxation owns jurisdiction, eligibility, rates, treaties, tax base, filing and obligations; Regulatory owns rule applicability. No embedded legislation or default rate.

| Candidate file | Required disposition before implementation |
|---|---|
| `tax/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/capital_gains.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/corporate.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/filings.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/group.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/rd_credit.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/returns.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/risk.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/service.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/statutory.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/transfer_pricing.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/direct/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/direct/personal_income.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `tax/src/direct/progressive_bands.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/direct/corporate_income.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `tax/src/direct/withholding.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/indirect/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/indirect/value_added.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/indirect/sales_tax.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/indirect/excise.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/indirect/customs.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/adjustments/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/adjustments/allowances.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/adjustments/loss_carryforward.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `tax/src/adjustments/credits.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/adjustments/apportionment.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/international/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/international/foreign_tax_credit.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `tax/src/international/treaty_calculations.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `tax/src/international/minimum_tax.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |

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

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only. Consume classifications; Taxation selects applicable legal treatment. See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.

Package-specific requirement: Consume contractual facts; Taxation owns tax treatment.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Consume jurisdiction-specific rounding policy; delegate execution to Money.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume validated facts; Taxation determines taxable consequences.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Apply this boundary wherever instrument-related inputs or algorithms appear; preserve earlier paths as migration inventory only.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

Package-specific requirement: Taxation owns tax rates, residency and tax calculations; migrate competing rules only after equivalence.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Apply the boundary to any market-dependent proposed function; otherwise no new market-data dependency is required.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Delegate statutory applicability and tax rules to Taxation.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Consume validated statutory measurement inputs; Taxation owns rules.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate statutory rules and tax calculations to Taxation.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Taxation design documents at pinned commit. Taxation design identifies Calculations as mathematical authority; supplied rates and thresholds only; no default rates or statutory interpretation.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 29 — Taxation boundary

Compare inclusive/exclusive, progressive bands, withholding and gains kernels against tax_reporting; preserve compatibility until equivalence proven. See `reconciliation/TAXATION-DOMAIN-BOUNDARY.md` for evidence and verification gates. Prior trees remain migration inventories, not implementation authorisation.


## Revision 36 — Payroll boundary

Withholding formulas consume approved parameters; Taxation determines applicable rules and Payroll supplies cumulative remuneration facts.

See `reconciliation/PAYROLL-DOMAIN-BOUNDARY.md` for evidence and verification gates. No deletion authorised.


## Revision 43 — Compliance reconciliation

Taxation owns applicable statutory thresholds and rates; pure functions consume supplied values, never infer legal applicability. See `reconciliation/COMPLIANCE-DOMAIN-BOUNDARY.md` for evidence, acceptance gates and unresolved migration conditions.


## Revision 53 — Invoicing reconciliation

Tax-inclusive extraction and discount-base compositions require authoritative supplied Taxation treatment, rate and compounding order; unknown is not zero.

See `reconciliation/INVOICING-DOMAIN-BOUNDARY.md` for evidence, acceptance tests and migration gates.


## Revision 58 — Multimodal reconciliation

See `reconciliation/MULTIMODAL-DOMAIN-BOUNDARY.md` relative to calculations root. Consume validated typed numerical inputs only; recognition confidence is not financial authorisation. Delegate generic calibration, uncertainty, parsing and units to Common. Arithmetic consistency is not authenticity or regulatory compliance. Preserve explicit errors for ambiguous or missing values and deterministic precision. No OCR or recognition engine in Calculations.


## Revision 60 — Ownership reconciliation

See `reconciliation/OWNERSHIP-DOMAIN-BOUNDARY.md` relative to calculations root. Exact rational interests and Money replace authoritative binary floating point. Preserve unique dilution, settlement, merger and consolidation numerical compositions only after equivalence; delegate generic arithmetic and valuation. Verified ownership/control inputs required; no universal threshold, registry, legal control determination or posting. Cyclic models require explicit semantics and verified convergence.


## Revision 63 — Payments
Fee tax applicability is supplied by Taxation; no independent determination from payment amounts. See `reconciliation/PAYMENTS-DOMAIN-BOUNDARY.md`.


## Revision 65 — Procurement
Taxation owns statutory tax and duty determination; only explicit numerical inputs may be evaluated. See `reconciliation/PROCUREMENT-DOMAIN-BOUNDARY.md`.


## Revision 68 — Purchases
Taxation supplies tax basis, rates and recoverability; no assumed tax treatment. See `reconciliation/PURCHASES-DOMAIN-BOUNDARY.md`.


## Revision 70 — Sales
Taxation supplies basis and rate; no inferred tax treatment. See `reconciliation/SALES-DOMAIN-BOUNDARY.md`.


## Revision 72 — Trade
Taxation owns duty determination; no tariff registry or preference eligibility in mathematics. See `reconciliation/TRADE-DOMAIN-BOUNDARY.md`.


## Revision 87 — tax boundary
Taxation owns statutory decisions; only unique pure tax compositions over supplied parameters are conditional retention candidates. Delegate generic arithmetic, valuation and allocation. Preserve interfaces pending equivalence; no competing group tax, tax risk or deferred tax engine. See `reconciliation/TAX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No source migration or finding closure authorised.


## Revision 88 — Tax Reporting boundary
Tax Reporting is a conditional migration candidate. Taxation owns statutory determination, Accounting owns current/deferred recognition and reconciliation semantics, Reporting owns XBRL. Delegate reusable ratios, exact arithmetic and dates to canonical Common interfaces. Compare Tax specialist compositions before retaining any numerical residual. Preserve existing interfaces until parity and consumer migration; no fallback, deletion or finding closure. See `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` (Calculations root) for all 20 path dispositions and acceptance vectors.


## Revision 91 — Cross-package authority
See `reconciliation/CROSS-PACKAGE-MATHEMATICAL-AUTHORITY.md`. Conditional target only; no source removal until API and consumer parity.

- Progressive bands, compound VAT: tax. Taxation supplies rules, order and rounding; no statutory defaults.
- Tax provisions, deferred tax, group tax: Taxation / Accounting. Delegate tax arithmetic; no recognition in Calculations.
- XBRL and report construction: Reporting. No serialization or taxonomy engine in Calculations.


## Revision 92 — Capability interface inventory
See `reconciliation/CAPABILITY-PUBLIC-API-INVENTORY.md` relative to the Calculations root. Proposed contracts are not verified Rust signatures. Preserve all legacy capabilities pending canonical API and consumer parity evidence.


## Revision 93 — Conditional target directory architecture

See `reconciliation/TARGET-DIRECTORY-ARCHITECTURE.md` (relative to calculations root) for the proposed file-level structure. Earlier trees remain migration evidence; no deletion or source change authorised. 

- `tax/Cargo.toml`: Existing package identity and canonical dependencies
- `tax/src/lib.rs`: Public exports; forbid unsafe code
- `tax/src/error.rs`: Package-specific typed errors wrapping Common errors
- `tax/src/types.rs`: Operation-specific inputs and outputs; reuse Common primitives
- `tax/tests/vectors.rs`: Reference numerical vectors
- `tax/tests/properties.rs`: Conservation, determinism and invalid inputs
- `tax/tests/compatibility.rs`: Legacy API differential tests
- `tax/src/direct/mod.rs`: Module exports; no independent algorithms
- `tax/src/direct/progressive_bands.rs`: progressive bands; pure composition only
- `tax/src/indirect/mod.rs`: Module exports; no independent algorithms
- `tax/src/indirect/inclusive_tax.rs`: inclusive tax; pure composition only
- `tax/src/indirect/compound_tax.rs`: compound tax; pure composition only
- `tax/src/compat/mod.rs`: Temporary forwarding adapters; no new formulas


## Revision 94 — Numerical and dependency contracts

See `reconciliation/DEPENDENCY-NUMERICAL-CONTRACTS.md` relative to Calculations root for all 21 operation contracts, formulas, preconditions and acceptance vectors. These supersede conflicting proposed numerical contracts; historical evidence remains preserved. No source migration authorised.

## Revision 135 — Tax source reconciliation

Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. All eleven tax Rust files retrieved to EOF through repository context; targeted inspection only. Overall 170/179 retrieved; 0/300 findings closed.

| Source under tax/src | Blob SHA | Required design correction |
|---|---|---|
| `capital_gains.rs` | `56d4d9d10161ffc913f2d9cad97a57e171a10941` | Preserve capital gains arithmetic; statutory treatment outside. |
| `corporate.rs` | `0348f37436fc0b96e6edc1434f4f3992ae57789e` | Default Zimbabwe brackets and fixed 15% branch; supplied versioned bands, exact arithmetic. |
| `filings.rs` | `1d0b89c57eacc1e5b63dbaa23402785801d8e3a6` | Invalid numeric values become zero; filing policy outside. |
| `group.rs` | `5f95464e6c2f1e79100e8e1ca386f819752eed1a` | Group income times rate; eligibility and consolidation outside. |
| `lib.rs` | `bddcbaf4f2b5979908e85d0b45f60d4783019b32` | Preserve JSON interfaces; reject malformed numeric inputs. |
| `rd_credit.rs` | `7178b496a86ab0f56967bc33186f7639cfebb743` | Preserve regular and alternative credit arithmetic; qualifying costs and method supplied. |
| `returns.rs` | `13723bcdecf4e7f743169a19dbb7055002766b64` | Missing adjustments, deferred tax and credits default zero; Accounting and Taxation own treatment. |
| `risk.rs` | `a5df45fba305c2200909c03bd0e00adf57824e76` | Fixed monetary risk thresholds; Risk policy outside. |
| `service.rs` | `5360444b7392a46d5cf56c3d594f00dbdd5da513` | Integer division 12/number before float conversion; missing income zero; fixed 5% transfer pricing threshold. |
| `statutory.rs` | `e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d` | Net tax divided by four; payment schedule supplied by Taxation and Calendar. |
| `transfer_pricing.rs` | `b7fa7eca3254f93e3465b0ffe9451188eb66b5a9` | Missing comparable price defaults to transaction; fixed 5% threshold; explicit missing evidence. |

Retain progressive bands, inclusive tax and compound tax as provisional specialist candidates. Protect R&D credit and capital gains until canonical equivalence is proven. Taxation owns jurisdiction, eligibility, rates, filing and payment policy; Accounting owns recognition; Risk owns classifications; Common owns exact Money, rounding, generic arithmetic and calendar. No changes to those components. Validate ordered nonoverlapping bands, explicit gaps, open-ended final band, rates and currency; distinguish missing from zero. Use explicit rounding stage and conserve band totals. Fixture: 7000 over seven months annualized proportionally = 12000, not 7000; reject zero period. Illustrative bands 0–10000 at 0%, 10000–20000 at 10%, excess at 20%: 25000 yields 2000. These are not statutory rates. Preserve existing interfaces until consumer migration and independent tests. OVL-061,062,069,078,116,154,210 remain open. No Rust tests executed. Next: nine tax_reporting files.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns pure tax algorithm and method evidence.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/calculations/tax/src/lib.rs:15` (`pub mod filings;`): The tax calculation facade declares filing-related computations separately from the other calculation families and describes its scope as pure computation.

Revision 60 source observation at 2187ba166dcc (blob b4d953fd6cbbeb075c802eda4759ff1ff474c87e): Tax calculations expose returns, statutory and other methods separately.

Proposed qualified behavior: Admit exact, named, effective source rule to protected calculation; never make result a filing or recognition receipt.

Revision 48 source observation at 2187ba166dcc (blob b4d953fd6cbbeb075c802eda4759ff1ff474c87e): Tax calculations cover progressive, capital gain, group and filing families.
Proposed protected behavior: Use explicit approved policy inputs instead of baked-in compatibility defaults; pure calculation changes no balances.

Reconciliation rule: Keep a prepared calculation result edition independent from filing record, acceptance receipt and payment observation; a named filing module cannot establish an external filing occurred.

# Integration

```text
authorized tax and period evidence
   ↓
pure tax algorithm and method evidence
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

File-specific proposed acceptance (NotRun): Provide mock calculation result labelled draft filing without authority acceptance or payment observation; preserve draft result and both external evidence fields unresolved.

Proposed acceptance IDs TFX01, TFX02, TFX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC01, TC04, TC08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]