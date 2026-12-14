# Findings OVL-031–060 — Revision 97

Design-only reconciliation against the preserved original register. All findings remain open. Original destinations are quoted as historical evidence; later pure-calculation boundaries govern proposed migration. No external crate changes authorised.

## OVL-031 — Budget profit and loss

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `budgeting`, `accounting`, `analytics`, `taxation`.
- Original destination: Accounting actuals; Budgeting forecasts; Analytics variance; Taxation tax policy.
- Original acceptance: Actuals and forecasts clearly separated; applicable tax assumptions explicit.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Variance / Budgeting.

**Calculations decision:** Compare explicitly scoped actual and forecast operands; no forecast treated as posted actual.

**Acceptance vector or boundary test:** 110−100=10; missing actual rejects; tax assumption supplied.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-032 — Discounts and pricing

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `catalogue`, `sales`, `invoicing`, `costing`.
- Original destination: Catalogue offers and promotions; Sales negotiated price; Invoicing application; Costing feasibility.
- Original acceptance: One promotion policy with exact invoice application.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Financial Math / Catalogue / Invoicing.

**Calculations decision:** Delegate discount arithmetic; no promotion selection or invoice state.

**Acceptance vector or boundary test:** 100×0.9×0.8=72; preserve order and rounding.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-033 — Common and domain Contracts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `contracts`, `common/contracts`.
- Original destination: Common typed contract primitives; domain Contracts lifecycle.
- Original acceptance: No lifecycle persistence in Common.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Contracts / domain Contracts.

**Calculations decision:** Consume immutable terms; no lifecycle or contractual eligibility decisions.

**Acceptance vector or boundary test:** Same supplied terms yield same result; absent rate rejects.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-034 — Departmental accounting

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `departmental`, `costing`, `accounting`.
- Original destination: Departmental hierarchy; Costing allocation; Accounting recognition.
- Original acceptance: One hierarchy and one allocation authority.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Cost Accounting / Costing.

**Calculations decision:** Retain specialised driver composition only; no hierarchy or recognition.

**Acceptance vector or boundary test:** 100 allocated 3:2 gives 60 and 40.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-035 — Department allocation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `departmental`, `costing`, `accounting`, `budgeting`.
- Original destination: Costing canonical allocation; Departmental supplies drivers; Accounting recognises.
- Original acceptance: Conserve totals, validate drivers, prevent duplicate allocation and require commitment evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Cost Accounting / Common allocation.

**Calculations decision:** Delegate generic residual allocation; no commitment or duplicate allocation authority.

**Acceptance vector or boundary test:** 100 split three ways conserves 100 at supplied precision; zero total weight rejects.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-036 — Backup placeholder

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `data`, `adapters`, `infrastructure`, `runtime`.
- Original destination: Data policy and catalogue; adapters actual snapshots; infrastructure archive; Runtime execution.
- Original acceptance: Restore verified bytes and financial integrity; no metadata-only success.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Data / adapters / Runtime.

**Calculations decision:** Exclude backup and restore entirely.

**Acceptance vector or boundary test:** Dependency inspection excludes archive IO; numerical success cannot certify restoration.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-037 — ETL placeholder

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `data`, `automation`, `workflow`, `runtime`.
- Original destination: Data transformation and lineage; Runtime execution; Workflow approvals; Automation triggers.
- Original acceptance: Completion requires actual processed records and execution evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Data / Runtime.

**Calculations decision:** Exclude ETL orchestration; accept validated operands only.

**Acceptance vector or boundary test:** Missing operand rejects; no processed-record status generated.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-038 — Benchmark percentile

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `analytics`, `common/statistics`.
- Original destination: Statistics canonical percentile; Analytics interpretation.
- Original acceptance: Bounded valid percentiles and documented ranking semantics.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Statistics / Analytics.

**Calculations decision:** Delegate percentile; no local ranking implementation.

**Acceptance vector or boundary test:** For supplied nearest-rank method [1,2,3,4], p=.75 gives 3; empty rejects.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-039 — Environmental financial boundaries

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `environmental`, `assets`, `liabilities`, `accounting`.
- Original destination: Environmental operational facts; Assets recognised assets; Liabilities obligations; Accounting recognition.
- Original acceptance: No competing recognised balances.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Environmental / Valuation / Accounting.

**Calculations decision:** Consume supplied measurements; no recognised balance or environmental factor registry.

**Acceptance vector or boundary test:** Quantity 10 × supplied factor 2=20 in declared units; incompatible units reject.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-040 — Bad debts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `receivables`, `accounting`, `kernel/ledger-core`.
- Original destination: Receivables operational writeoff; Accounting recognition; Ledger Core validation.
- Original acceptance: Operation identity not debtor/day; verified writeoff and recovery commitment.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Receivables / Accounting / Ledger Core.

**Calculations decision:** No writeoff lifecycle or posting; arithmetic does not establish commitment.

**Acceptance vector or boundary test:** 100−20=80 only as numerical residual, never a posted balance.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-041 — Doubtful debts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `receivables`, `risk`, `accounting`.
- Original destination: Receivables exposures; Risk assessment; Accounting allowance.
- Original acceptance: Versioned assumptions, explicit grade transitions and reconciled allowance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Market Risk / Risk / Accounting.

**Calculations decision:** Conditional credit-loss composition using supplied exposure, probability and severity; no grade selection.

**Acceptance vector or boundary test:** 1000×.1×.4=40; absent probability rejects; no allowance recognition.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-042 — Billing and entitlements

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `invoicing`, `catalogue`, `platform/monetization`, `receivables`.
- Original destination: Catalogue customer offerings; Invoicing billing; Monetization platform entitlements.
- Original acceptance: Separate customer subscriptions from platform subscriptions; actual plan terms used.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Invoicing / Monetization.

**Calculations decision:** No billing lifecycle or entitlement; delegate generic amount arithmetic.

**Acceptance vector or boundary test:** Supplied 3×5=15; no plan inferred or access granted.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-043 — POS commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `payments`, `sales`, `inventory`, `receivables`, `taxation`, `accounting`, `application`.
- Original destination: Payments evidence; Application orchestrates Sales, Inventory, Receivables, Taxation, Accounting.
- Original acceptance: No success without verified financial commitment; no custody or direct money transfer.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Application / Payments / Accounting.

**Calculations decision:** No POS orchestration or payment execution.

**Acceptance vector or boundary test:** 100+15=115 arithmetic only; no settlement or posting success.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-044 — Multimodal and Documents

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `multimodal`, `platform/documents`, `data`.
- Original destination: Multimodal recognition candidates; Documents lifecycle; Data migration.
- Original acceptance: One document lifecycle with traceable recognition evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Multimodal / Documents / Data.

**Calculations decision:** Consume typed validated values; no OCR or document storage.

**Acceptance vector or boundary test:** Ambiguous 1,234 rejected upstream; no implicit locale parsing.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-045 — Multimodal and Intelligence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `multimodal`, `platform/intelligence`, `runtime`.
- Original destination: Multimodal extraction; Intelligence reasoning; Runtime execution.
- Original acceptance: Actual recognition and provenance; no fabricated confidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Multimodal / Intelligence / Statistics.

**Calculations decision:** No recognition or reasoning engine; delegate statistical calibration.

**Acceptance vector or boundary test:** Confidence .9 not assumed calibrated probability; missing numeric input rejects.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-046 — Trade boundaries

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `trade`, `sales`, `purchases`, `procurement`, `logistics`, `taxation`.
- Original destination: Trade customs, origin and import/export; existing order authorities retained.
- Original acceptance: No duplicate order or shipment authority.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Trade / Taxation / Costing.

**Calculations decision:** No customs or order authority; supplied duty and landed-cost composition only at canonical owners.

**Acceptance vector or boundary test:** 100×.15=15 supplied duty; no origin or tariff inferred.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-047 — Trade finance

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `finance`, `trade`, `risk`.
- Original destination: Finance instruments; Trade commercial evidence; Risk assessment.
- Original acceptance: Versioned terms and risk methodology; no status-only settlement.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Financial Math / Valuation / Finance.

**Calculations decision:** Delegate interest and pricing; no instrument issuance or settlement status.

**Acceptance vector or boundary test:** 100×1.05=105 with supplied simple one-period terms.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-048 — Time value and DCF

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/financial_math`, `common/valuation`, `finance`, `calculations/capital_valuation`.
- Original destination: Financial Math canonical time value; Valuation methods; Finance decisions.
- Original acceptance: Exact monetary boundaries, explicit compounding and terminal value assumptions.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Financial Math / Valuation.

**Calculations decision:** Migrate TVM and DCF from capital_valuation; preserve compatibility pending canonical API verification.

**Acceptance vector or boundary test:** 110/1.1=100; zero rate valid; terminal assumptions explicit.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-049 — IRR

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/financial_math`, `finance`, `calculations/capital_valuation`.
- Original destination: Financial Math canonical solver.
- Original acceptance: Multiple roots, no-solution, irregular dates and negative rates correctly represented.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Financial Math.

**Calculations decision:** Delegate IRR solver; preserve all roots and explicit no-solution status.

**Acceptance vector or boundary test:** Cash flows −100,230,−132 yield 10% and 20%; no silent root selection.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-050 — Option valuation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/valuation`, `common/statistics`, `common/market_data`, `treasury`, `risk`, `calculations/treasury_fx`, `calculations/market_risk`.
- Original destination: Valuation pricing; Statistics probability; Market Data observations; Risk exposure.
- Original acceptance: Canonical pricing and Greeks with verified formulas and units.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Valuation / Statistics / Market Data.

**Calculations decision:** Consolidate option pricing and Greeks from treasury_fx and market_risk; no duplicate CDF.

**Acceptance vector or boundary test:** European put-call parity under supplied no-dividend assumptions; units and expiry edge cases verified.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-051 — Normal distribution

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/statistics`, `common/valuation`, `calculations/market_risk`.
- Original destination: Statistics owns reusable probability primitives; Valuation pricing consumes.
- Original acceptance: Preserve intentional reuse; no second production normal CDF.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Statistics.

**Calculations decision:** Remove duplicate normal CDF only after parity; preserve intentional reuse.

**Acceptance vector or boundary test:** CDF(0)=0.5; symmetry F(x)+F(−x)=1 within declared tolerance.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-052 — FX and currency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/currency`, `common/market_data`, `accounting`, `treasury`, `risk`.
- Original destination: Currency identity and conversion; Market Data rates; Accounting IAS 21 policy.
- Original acceptance: Historical and fair-value dates distinguished; provenance retained.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Currency / Financial Math / Market Data.

**Calculations decision:** Use supplied rate snapshot; Accounting selects translation basis.

**Acceptance vector or boundary test:** EUR100×1.1=USD110; missing rate rejects, never defaults to 1.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-053 — Calendar

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/calendar`, `accounting`, `runtime`.
- Original destination: Calendar canonical civil and business dates; Runtime clock; Accounting periods.
- Original acceptance: Reject invalid dates; version holidays and recurrence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Calendar.

**Calculations decision:** Delegate dates, day counts and recurrence; no wall-clock reads.

**Acceptance vector or boundary test:** Invalid 2026-02-29 rejects; supplied convention determines fraction.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-054 — Standards and jurisdiction

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/standards`, `common/jurisdiction`, `common/classification`.
- Original destination: Standards editions; Jurisdiction legal authority; Classification schemes.
- Original acceptance: Versioned semantic references without duplicate registries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Standards / Jurisdiction / Classification.

**Calculations decision:** Consume versioned references; no legal interpretation or registry.

**Acceptance vector or boundary test:** Unknown edition never silently substituted; identical parameters produce identical math.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-055 — Commodities and units

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/commodities`, `common/units`, `catalogue`, `inventory`, `costing`.
- Original destination: Commodities reference identity; Units quantities; Catalogue commercial products.
- Original acceptance: Precise quantities and linked product identities.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Units / Commodities / Cost Accounting.

**Calculations decision:** Delegate conversions; retain specialised equivalent units only.

**Acceptance vector or boundary test:** 1 kg=1000 g; mass-to-volume requires supplied relationship.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-056 — Economic events

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/economic_events`, `platform/events`, `kernel/ledger-core`, `accounting`.
- Original destination: Common occurrence representation; domain lifecycle; Events delivery; Ledger Core financial integrity.
- Original acceptance: Separate event occurrence, delivery and financial commitment.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Economic Events / Platform Events / Ledger Core.

**Calculations decision:** No delivery, persistence or commitment; immutable operands only.

**Acceptance vector or boundary test:** Numerical result cannot assert event delivery or ledger commitment.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-057 — Internationalisation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/internationalisation`, `common/currency`, `common/calendar`.
- Original destination: Internationalisation presentation; Currency and Calendar semantic values.
- Original acceptance: Locale changes never alter authoritative values.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common Internationalisation.

**Calculations decision:** Locale-neutral typed inputs; presentation outside Calculations.

**Acceptance vector or boundary test:** Same numeric 1234.5 yields same result across display locales.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-058 — Common and Calculations

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common`, `calculations/*`.
- Original destination: Common reusable primitives; Calculations specialised models; domains operational administration.
- Original acceptance: Inventory functions and consumers; migrate with equivalence and correctness tests; no invented existing crate.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Common / five retention candidates.

**Calculations decision:** Enforce unique mathematical authority; 397 inventory paths and 21 proposed interfaces are not verified source signatures.

**Acceptance vector or boundary test:** No duplicate production formula; missing canonical API blocks migration; consumer and dependency audit required.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-059 — Consolidation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `ownership`, `reporting`, `calculations/group_accounting`, `calculations/ratios_statements`.
- Original destination: Group Accounting canonical consolidation; Accounting control and recognition; Ownership legal facts.
- Original acceptance: No fabricated parent/subsidiary facts; reconcile elimination and consolidation.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Accounting / Ownership / Reporting.

**Calculations decision:** Supersede permanent Group Accounting ownership under pure constraint; preserve elimination and consolidation capabilities until migration verified.

**Acceptance vector or boundary test:** Supplied reciprocal 50/50 elimination nets zero; absent control facts not inferred; no recognised statement output.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.

## OVL-060 — Partnership calculations

- Screening: Direct Calculations rewrite
- Original rewrite keys: `partnerships`, `accounting`, `calculations/equity_payroll`, `calculations/group_accounting`.
- Original destination: Complementary calculations; Partnerships lifecycle; Accounting recognition.
- Original acceptance: Preserve distinct buyout and profit allocation semantics.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Proposed owner:** Partnerships / Accounting / Common Financial Math.

**Calculations decision:** Preserve distinct buyout and profit allocation semantics; no legal entitlement or recognition; generic allocation delegates.

**Acceptance vector or boundary test:** 100 profit at 3:2 gives 60/40; buyout terms separate; rounding residual conserved.

**Gate:** open; verify actual source, canonical API, consumers and applicable regression or dependency tests before retirement.
