## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. Package-specific exclusions: Multi-currency financial arithmetic, allocation, ratios. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

Package decision: migration candidate, not approved permanent package. Proposed domain destination: Equity / Payroll / Partnerships / Accounting. Common ownership review: actuarial, financial_math, valuation. pension mathematics delegates; payroll and share registry relocate; EPS treatment belongs to Accounting. Every existing and candidate path below is inventory only; do not create candidate files until ownership is proven.

# Vimbai specialist design

## equity_payroll

Remuneration and equity mathematics; HR, Payroll, Ownership and Pensions own lifecycle records.

Existing paths (inventory only; not approved ownership):

```text
equity_payroll/Cargo.toml
equity_payroll/src/lib.rs
equity_payroll/src/eps.rs
equity_payroll/src/partnership.rs
equity_payroll/src/partnership_changes.rs
equity_payroll/src/partnership_closure.rs
equity_payroll/src/payroll.rs
equity_payroll/src/payroll_accounting.rs
equity_payroll/src/pension.rs
equity_payroll/src/share_capital.rs
equity_payroll/src/share_registry.rs
```

Candidate paths (not implemented; subject to admission gate below):

```text
equity_payroll/src/remuneration/mod.rs
equity_payroll/src/remuneration/gross_to_net.rs
equity_payroll/src/remuneration/net_to_gross.rs
equity_payroll/src/remuneration/overtime.rs
equity_payroll/src/remuneration/prorating.rs
equity_payroll/src/remuneration/benefits_valuation.rs
equity_payroll/src/equity/mod.rs
equity_payroll/src/equity/dilution.rs
equity_payroll/src/equity/rights_issue.rs
equity_payroll/src/equity/bonus_issue.rs
equity_payroll/src/equity/dividend_allocation.rs
equity_payroll/src/retirement/mod.rs
equity_payroll/src/retirement/contributions.rs
equity_payroll/src/retirement/projected_benefits.rs
equity_payroll/src/retirement/funding_ratio.rs
equity_payroll/tests/payroll_vectors.rs
equity_payroll/tests/equity_vectors.rs
equity_payroll/tests/pension_consistency.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Package-specific disposition
Allowed scope: Specialist remuneration and equity arithmetic.

Excluded or delegated: Payroll owns pay runs, deductions and eligibility; Ownership/Equity own entitlements; Pensions owns benefit policy; Common owns actuarial models.

| Candidate file | Required disposition before implementation |
|---|---|
| `equity_payroll/src/lib.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/eps.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/partnership.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/partnership_changes.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/partnership_closure.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/payroll.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/payroll_accounting.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/pension.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/share_capital.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/share_registry.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/remuneration/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/remuneration/gross_to_net.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `equity_payroll/src/remuneration/net_to_gross.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `equity_payroll/src/remuneration/overtime.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/remuneration/prorating.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/remuneration/benefits_valuation.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `equity_payroll/src/equity/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/equity/dilution.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/equity/rights_issue.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/equity/bonus_issue.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/equity/dividend_allocation.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/retirement/mod.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/retirement/contributions.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |
| `equity_payroll/src/retirement/projected_benefits.rs` | Split/delegate/relocate as required; no independent implementation until ownership is proven. |
| `equity_payroll/src/retirement/funding_ratio.rs` | Inspect; retain only unique numerical kernel or canonical delegation; relocate all non-numerical behaviour. |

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

Common Actuarial owns specialist actuarial models, including insurance, pensions, employee benefits, mortality, reserving, calibration and life-contingent mathematics. Common Statistics owns general probability and survival statistics; Financial Mathematics owns reusable discounting. No independent actuarial implementation or fallback is authorised. Delegate pension projections, funding, actuarial gains/losses and employee-benefit actuarial mathematics; Payroll and Pensions own administration. Missing canonical APIs block migration; preserve consumers and feature coverage. Earlier proposed paths are inventories, not implementation approval. See `reconciliation/ACTUARIAL-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 12 controlling calendar boundary

Delegate temporal primitives, day counts, business-day adjustments, fiscal calendars, recurrence and financial schedules to Common Calendar. Earlier conflicting proposed paths are migration inventory only. See reconciliation/CALENDAR-DESIGN-COMPARISON.md. No Common changes authorised.


## Revision 13 controlling classification boundary

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only.  See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.

Package-specific requirement: Consume employment, pension and partnership terms; delegate actuarial mathematics.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.

Package action: Consume currency-specific precision and authorised payroll rounding policy.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.

Package requirement: Consume labour and ownership facts; do not create employment or ownership records.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Consume canonical equity class characteristics; Equity and Payroll retain business decisions.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

Package-specific requirement: Consume validated statutory parameters from responsible domains.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Apply the boundary to any market-dependent proposed function; otherwise no new market-data dependency is required.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.

Package action: Consume approved statutory and accounting parameters from owning domains.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.

Package action: Use canonical labour and time quantities; Calendar owns temporal calculations.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.

Package action: Delegate payroll and equity policy; explicit numerical inputs only.


## Revision 25 — provisional collective domain boundary

Evidence: opening portions of Equity, Payroll design documents at pinned commit. Equity owns capital events; Payroll owns remuneration obligations. Pure parameter-driven arithmetic only; no independent employment policy.

This is a migration constraint, not proof of algorithm equivalence. Preserve all existing capabilities and interfaces until full design comparison and parity tests succeed. See `../reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md`.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 27 — Accounting boundary

Apply `reconciliation/ACCOUNTING-DOMAIN-BOUNDARY.md` as the controlling reconciliation checkpoint. Interim numerical schedules are not ledger postings. Recognition, classification, consolidation policy and statement preparation remain Accounting responsibilities. Retain only unique pure numerical compositions after canonical delegation and equivalence verification.


## Revision 36 — Payroll boundary

Reconcile remuneration algorithms with Payroll before retention or migration; delegate actuarial models and generic prorating to Common. Preserve legacy access until equivalence.

See `reconciliation/PAYROLL-DOMAIN-BOUNDARY.md` for evidence and verification gates. No deletion authorised.


## Revision 48 — Equity boundary

Compare share registry, dividend waterfall and dilution formulas against Common and Equity contracts; retain only unique pure mathematics. Exact allocations conserve totals and expose residuals.


## Revision 49 — Human Resources reconciliation

Delegate remuneration to Payroll, leave policy to HR and actuarial models to Common. Preserve compatibility pending parity.
See `reconciliation/HUMAN-RESOURCES-DOMAIN-BOUNDARY.md` for evidence and acceptance criteria.


## Revision 50 — Identity boundary

Preserve unique equity arithmetic only; exact proportions, distinct voting/economic rights and explicit denominator failures. Equity and Ownership supply authoritative semantics. See `reconciliation/IDENTITY-DOMAIN-BOUNDARY.md` for evidence and acceptance gates.


## Revision 51 — Insurance boundary

See `reconciliation/INSURANCE-DOMAIN-BOUNDARY.md`. Delegate actuarial pricing, claims development and life contingencies to Common Actuarial; generic probability to Statistics. Retain only demonstrably unique pure numerical compositions with explicit policy inputs. No insurance administration or recognition. Missing canonical APIs block migration; preserve existing interfaces until equivalence is proven.


## Revision 54 — Liabilities reconciliation

Reconcile pension.rs with group_accounting pension.rs and Common Actuarial; preserve consumers until equivalence. See `reconciliation/LIABILITIES-DOMAIN-BOUNDARY.md` for gates and evidence.


## Revision 60 — Ownership reconciliation

See `reconciliation/OWNERSHIP-DOMAIN-BOUNDARY.md` relative to calculations root. Exact rational interests and Money replace authoritative binary floating point. Preserve unique dilution, settlement, merger and consolidation numerical compositions only after equivalence; delegate generic arithmetic and valuation. Verified ownership/control inputs required; no universal threshold, registry, legal control determination or posting. Cyclic models require explicit semantics and verified convergence.


## Revision 61 — Partnerships
Preserve partnership, partnership_changes and partnership_closure algorithms until equivalence. Test admission, retirement, death, dissolution and residual conservation. See `reconciliation/PARTNERSHIPS-DOMAIN-BOUNDARY.md`.


## Revision 64 — Pensions
Preserve pension.rs compatibility until component equivalence and exact Money migration are proven. See `reconciliation/PENSIONS-DOMAIN-BOUNDARY.md`.


## Revision 80 — Equity Payroll reconciliation
Conditional migration candidate; delegate actuarial, valuation and generic financial mathematics; Payroll, Equity, Ownership, Partnerships, Pensions and Accounting retain domain semantics. Compare pension duplicates and EPS composition before migration. No deletion or Common changes. See `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` relative to Calculations root for 29 path dispositions and acceptance vectors.


## Revision 81 — Group Accounting boundary
Conditional migration candidate. Accounting owns consolidation, recognition and eliminations; Common Valuation owns measurement, Actuarial owns pension models, Financial Mathematics owns reusable allocation and FX arithmetic. Compare duplicate pension, partnership, combination and goodwill paths before migration. Preserve all interfaces until verified parity. See `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` for all 29 path dispositions and numerical vectors. No Common changes or source deletion authorised.


## Revision 122 source evidence

See `reconciliation/SOURCE-RECONCILIATION-122.md` (relative to Calculations root). Canonical delegation and feature-preserving migration gates remain mandatory.


## Revision 123 — source reconciliation

partnership_changes: admission, retirement and death are domain lifecycle operations; eight-character ID truncation must not become authoritative identity. partnership_closure: creditor.paid.unwrap_or(creditor.amount) substitutes full obligation when paid amount missing; require explicit unknown vs zero vs full settlement. Revaluation and goodwill policy belong to Accounting/Partnerships. payroll_accounting: preserve process_payroll and JSON wrapper, move accounting methodology to Accounting and payroll evidence to Payroll. share_capital: bonus shares, rights acceptance and dividend journal construction belong to Equity/Ownership/Accounting; exact share counts and Money, no lossy count conversion. share_registry: share classes, issue, buyback and journal construction outside pure calculations; preserve public interfaces pending migration. lib: preserve exports. EPS and pension roll-forward specialist candidates remain protected pending canonical equivalence.


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns pure equity and partner math.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/share_registry.rs:30` (`pub struct ClassSummary {`): The share-registry calculation module declares class summary as a distinct typed output record.

Revision 59 source observation at 2187ba166dcc (blob 6beab8b03914750a0cd0154b1f39cc831d4bd235): The calculation crate has separate payroll, payroll_accounting and pension modules.

Proposed qualified behavior: Pack exact inputs and named policy versions with results; never upgrade illustrative calculations to an approved run, posted item or external payment.

Revision 53 source observation at 2187ba166dcc (blob 6beab8b03914750a0cd0154b1f39cc831d4bd235): Crate contains exact/specialized business calculators with compatibility shapes.
Proposed protected behavior: Keep contributor-side quantities and approved policy as explicit inputs; calculation does not authorize issue or distribution.

Reconciliation rule: Preserve class identity and edition independently from capital amount representation and any owner-issued share registry evidence.

# Integration

```text
authorized dated ownership and financial evidence
   ↓
pure equity and partner math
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

Encode versioned worker and employment identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

# Testing

File-specific proposed acceptance (NotRun): Input synthetic class summaries C1 and C2 with same displayed amount and different source IDs; preserve both and no issued-share status inferred.

Proposed acceptance IDs WFX10, WFX11, WFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs GCX01, GCX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]