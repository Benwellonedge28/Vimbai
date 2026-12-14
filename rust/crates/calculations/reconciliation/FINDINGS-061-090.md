# Individual findings OVL-061–090 — Revision 98

Design review only. All findings remain open. Original register evidence retained below; proposed owners are conditional on source and consumer verification.

## OVL-061 — Group tax

- Screening: Direct Calculations rewrite
- Original rewrite keys: `taxation`, `reporting`, `calculations/tax`, `calculations/tax_reporting`.
- Original destination: Taxation determines group tax; Tax Reporting presents.
- Original acceptance: One tax determination with jurisdiction and effective dates.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Tax / Taxation
- Calculations decision: Preserve supplied group-tax arithmetic; no eligibility or consolidation policy.
- Acceptance gate: Supplied taxable bases 100 and 200 at 15% yield 45 only when aggregation is authorised; jurisdiction and effective date explicit.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-062 — Tax risk

- Screening: Direct Calculations rewrite
- Original rewrite keys: `taxation`, `risk`, `reporting`, `common/statistics`, `calculations/tax`, `calculations/tax_reporting`.
- Original destination: Taxation exposure; Risk assessment; Statistics probability; Reporting presentation.
- Original acceptance: One exposure assessment; explicit mitigation and jurisdiction.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Taxation / Risk / Statistics
- Calculations decision: No tax-risk assessment engine; delegate probability.
- Acceptance gate: Exposure 100 with supplied probability .2 yields expected 20; no inferred mitigation or jurisdiction.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-063 — Labour variance

- Screening: Direct Calculations rewrite
- Original rewrite keys: `costing`, `human_resources`, `payroll`, `manufacturing`, `calculations/cost_accounting`, `calculations/variance`.
- Original destination: Variance canonical calculation; HR time; Payroll remuneration; Manufacturing output.
- Original acceptance: Explicit sign convention and output-scaled standards; reconcile components.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Variance
- Calculations decision: Consolidate labour rate and efficiency; Cost Accounting delegates.
- Acceptance gate: 12 hours at 15 versus output-scaled 10 at 12 gives 36 rate +24 efficiency =60.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-064 — Target costing

- Screening: Direct Calculations rewrite
- Original rewrite keys: `costing`, `calculations/cost_accounting`.
- Original destination: Cost Accounting canonical target cost; Costing policy.
- Original acceptance: Exact amounts and evidence-based feasibility.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Cost Accounting / Costing
- Calculations decision: Protect target_cost and target_costing pending equivalence; generic subtraction delegated.
- Acceptance gate: Price 100 less supplied target profit 25 gives target cost 75; no feasibility conclusion.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-065 — Foreign operation translation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `treasury`, `calculations/treasury_fx`, `calculations/group_accounting`.
- Original destination: Accounting IAS 21 policy; Group Accounting foreign operation translation; Treasury exposure.
- Original acceptance: Distinguish remeasurement from translation; complete CTA reconciliation.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Accounting / Financial Math / Market Data
- Calculations decision: Preserve translation composition pending migration; no IAS 21 policy.
- Acceptance gate: EUR100 at 1.1 gives USD110; opening translated equity 100 plus supplied movements 20 versus closing 125 gives residual 5, not automatic CTA recognition.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-066 — Fixed FX table

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/market_data`, `common/currency`, `calculations/performance_measures`.
- Original destination: Market Data versioned observations; Currency conversion.
- Original acceptance: Unavailable rate explicitly reported; no fabricated historical rate.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Market Data / Financial Math
- Calculations decision: Remove fixed rate fallback only after consumer migration.
- Acceptance gate: Missing historical FX produces typed missing input, never rate 1; same-currency identity explicit.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-067 — Forecast model

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `budgeting`, `common/statistics`.
- Original destination: Statistics model and diagnostics; Budgeting scenarios.
- Original acceptance: Explicit model parameters and uncertainty; reproducible forecast.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Statistics / Budgeting
- Calculations decision: Delegate forecast models; no independent forecasting engine.
- Acceptance gate: Identical model, data vintage and seed reproduce result; missing uncertainty not zero.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-068 — Cash forecast

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`.
- Original destination: Treasury forecast; Calendar recurrence; Financial Math/Statistics.
- Original acceptance: All supported recurrences included; runway reflects net cash flows.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Treasury / Calendar / Statistics
- Calculations decision: Retain liquidity gap only; recurrence and forecast external.
- Acceptance gate: Opening 100 plus receipts 40 less payments 180 gives -40; include supplied recurring flows once.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-069 — Legacy compatibility

- Screening: Direct Calculations rewrite
- Original rewrite keys: `calculations/*`, `common`, `accounting`.
- Original destination: Preserve valid contracts, not fabricated data or incorrect math; version corrections.
- Original acceptance: Compatibility fixtures and correction evidence; no silent historical rewrite.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: All packages
- Calculations decision: Version corrections and preserve valid signatures; no silent historical rewrite.
- Acceptance gate: Known erroneous fixture retained as historical evidence, corrected version tested separately; consumer compilation required.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-070 — Lease accounting

- Screening: Direct Calculations rewrite
- Original rewrite keys: `contracts`, `liabilities`, `assets`, `accounting`, `calculations/ifrs`, `common/financial_math`.
- Original destination: Contracts terms; Liabilities schedule; Assets ROU; Accounting IFRS measurement.
- Original acceptance: Actual amortisation and payment reconciliation; no placeholder balances.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Financial Math / Contracts / Liabilities / Assets / Accounting
- Calculations decision: Delegate lease schedule arithmetic; no recognition or contract interpretation.
- Acceptance gate: Opening 100 plus interest 5 less payment 30 gives closing 75; irregular dates supplied.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-071 — Interim reporting

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `reporting`, `calculations/ifrs`, `calculations/ratios_statements`.
- Original destination: Accounting actual period facts; Reporting composition; IFRS rules.
- Original acceptance: Any period from actual records; no fabricated comparatives or fixed tax assumptions.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Accounting / Reporting
- Calculations decision: No interim statement engine; consume supplied actuals only.
- Acceptance gate: Actual 100 and missing comparative remain distinct; no invented tax rate or period close prerequisite.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-072 — Segment reporting

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `departmental`, `reporting`, `costing`, `calculations/ifrs`, `calculations/ratios_statements`.
- Original destination: Accounting segment determination; Departmental hierarchy; Reporting disclosures.
- Original acceptance: Versioned IFRS thresholds, zero denominator handling and coverage checks.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Accounting / Departmental / Reporting
- Calculations decision: Delegate ratios; no segment eligibility or threshold policy.
- Acceptance gate: Segment 20 / total 100 =20%; zero total undefined; coverage population explicit.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-073 — Financial ratios

- Screening: Direct Calculations rewrite
- Original rewrite keys: `analytics`, `reporting`, `calculations/ratios_statements`.
- Original destination: Canonical ratio math; Analytics interpretation.
- Original acceptance: Missing, undefined and estimated values distinguished; no fabricated EBIT or market cap.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Financial Math / Analytics
- Calculations decision: Canonical ratio math; no invented numerator or denominator.
- Acceptance gate: Profit 20 / revenue 100 =20%; missing EBIT and zero revenue distinct errors.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-074 — XBRL

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/standards`, `reporting`, `accounting`, `taxation`, `calculations/reporting`, `calculations/tax_reporting`.
- Original destination: Standards taxonomy; Reporting composition; Accounting and Taxation facts.
- Original acceptance: Preserve reuse; validate taxonomy, context, duplicates, signs and reconciliation.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Reporting / Standards
- Calculations decision: No XBRL generation or taxonomy registry; protect numerical cross-footing candidate.
- Acceptance gate: Supplied facts 60+40=100 reconcile; duplicate context detection external.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-075 — Advisory audit

- Screening: Direct Calculations rewrite
- Original rewrite keys: `audit`, `taxation`, `calculations/advisory`, `calculations/ratios_statements`.
- Original destination: Taxation determination; Audit independent examination; canonical ratios.
- Original acceptance: Correct ratio semantics and materiality evidence.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Audit / Taxation / Financial Math
- Calculations decision: Delegate ratios and generic sampling; no materiality judgement.
- Acceptance gate: Current assets 120 / current liabilities 60 =2; no audit conclusion from ratio.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-076 — Assurance evidence

- Screening: Direct Calculations rewrite
- Original rewrite keys: `audit`, `calculations/assurance`.
- Original destination: Audit engagement; Assurance evidence calculations.
- Original acceptance: Reliability, relevance, completeness and independence explicitly evaluated.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Audit / Statistics
- Calculations decision: Protect specialised monetary-unit sampling and misstatement projection pending equivalence.
- Acceptance gate: Empty population explicit; sample allocation cannot exceed population; evidence independence determined externally.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-077 — Credit risk and impairment

- Screening: Direct Calculations rewrite
- Original rewrite keys: `risk`, `receivables`, `accounting`, `calculations/market_risk`, `common/statistics`.
- Original destination: Risk PD/LGD/EAD; Accounting IFRS 9 measurement; Receivables exposures.
- Original acceptance: Versioned scenarios and horizons; distinguish risk from recognised impairment.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Market Risk / Risk / Accounting
- Calculations decision: Retain specialised credit-loss composition; supplied PD LGD EAD and scenarios.
- Acceptance gate: 1000*.1*.4=40 before discount; scenario weights must sum to one; not recognised impairment.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-078 — R&D tax credit

- Screening: Direct Calculations rewrite
- Original rewrite keys: `taxation`, `reporting`, `calculations/tax_reporting`.
- Original destination: Taxation statutory eligibility and determination; Tax Reporting presentation.
- Original acceptance: Effective jurisdiction and legislation; not confused with credit risk.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Tax / Taxation
- Calculations decision: Protect unique R&D credit arithmetic; no eligibility determination.
- Acceptance gate: Supplied eligible base 100 and rate .2 gives 20 before supplied caps; missing eligibility not assumed.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-079 — Inventory costing methods

- Screening: Direct Calculations rewrite
- Original rewrite keys: `inventory`, `assets`, `accounting`, `costing`, `common/units`, `calculations/performance_measures`.
- Original destination: Inventory cost layers; Units quantities; Accounting framework policy; canonical calculation.
- Original acceptance: Fractional quantities, exact money and framework-permitted methods.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Inventory / Costing / Units / Accounting
- Calculations decision: Preserve FIFO LIFO weighted average pending canonical owner and equivalence; no stock state.
- Acceptance gate: Layers 10 at 4 and 5 at 6; issue 12 FIFO cost 52, remaining 18; reject oversale and incompatible units.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-080 — Net realisable value

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common/valuation`, `costing`, `accounting`, `inventory`, `calculations/performance_measures`.
- Original destination: Valuation arithmetic; Costing costs; Accounting write-down policy.
- Original acceptance: Reject malformed amounts; exact output and documented measurement.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Valuation / Accounting
- Calculations decision: Delegate NRV; no write-down recognition.
- Acceptance gate: Selling price 100 less completion 15 and selling costs 5 gives 80; malformed amounts rejected.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-081 — Account classification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `accounting`, `common/classification`.
- Original destination: Accounting and Classification define semantics; Ledger Services resolves accounts.
- Original acceptance: Unknown classification rejected; journal suggestions not independent recognition.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Accounting / Classification / Ledger Services
- Calculations decision: No account resolution or classification.
- Acceptance gate: Unknown classification cannot be inferred from numeric sign; no account suggestion API.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-082 — Ledger precision

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `common`.
- Original destination: Exact Money authoritative; legacy conversion only at explicit compatibility boundary.
- Original acceptance: No float or arbitrary precision cap in authoritative validation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Common Money / Ledger Core
- Calculations decision: Exact Money; no duplicate precision validator or float authority.
- Acceptance gate: 0.1+0.2=0.3 exactly; internal precision distinct from journal wire boundary.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-083 — Accounting record authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters`, `application`.
- Original destination: Accounting recognition and journal preparation; one controlled writer; Ledger Core invariants.
- Original acceptance: Balanced statements including period profit; all writers enforce invariants and idempotency.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Accounting / Ledger Core
- Calculations decision: No journal preparation, commitment or record authority.
- Acceptance gate: Numerical output cannot claim posted status; no ledger dependency.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-084 — Misplaced ledger analytics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `kernel/ledger-services`, `analytics`, `payables`, `receivables`, `reporting`.
- Original destination: Move analytics to domains; Ledger Services inspection; Ledger Core exact validation.
- Original acceptance: No defective analytical validator used for commitment; correct metrics.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Analytics / Ledger Services
- Calculations decision: No ledger inspection or commitment validator.
- Acceptance gate: A numerical metric cannot authorise posting; no ledger imports.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-085 — Ageing duplication

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `accounting`, `payables`, `receivables`.
- Original destination: Canonical exclusive ageing rules; configurable reporting bands.
- Original acceptance: No overlapping buckets; reconcile total overdue amounts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Payables / Receivables / Calendar
- Calculations decision: No ageing policy; supplied exclusive buckets only if numerical aggregation required.
- Acceptance gate: Amounts 30 and 70 assigned once total 100; boundary policy external.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-086 — Integrity checks

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `audit`.
- Original destination: Ledger Services verifies authoritative snapshots using Ledger Core; external tolerance separate.
- Original acceptance: Exact financial integrity; provenance and snapshot evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Ledger Services / Ledger Core / Audit
- Calculations decision: No financial integrity verification; numerical conservation is not ledger integrity.
- Acceptance gate: 60+40=100 proves arithmetic only; no authenticity or commitment claim.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-087 — Financial lifecycle

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `workflow`, `security`, `platform/identity`, `accounting`, `application`.
- Original destination: Workflow approvals; Identity principal; Security delegation; writer commitment proof.
- Original acceptance: Posted status requires actual commitment; authenticated actor and delegation evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Workflow / Identity / Security / Application
- Calculations decision: No approval or posting lifecycle.
- Acceptance gate: Calculation success never implies approval or commitment; no actor state.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-088 — SHA-256 paths

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `kernel/ledger-core`, `security`, `platform/identity`.
- Original destination: Shared reviewed cryptographic primitive; Ledger Core canonical financial hashing.
- Original acceptance: One production primitive policy; independent verification permitted.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Common / Security / Ledger Core
- Calculations decision: No independent cryptographic primitive or ledger hash implementation.
- Acceptance gate: Dependency review excludes hashing engines; canonical evidence identifiers opaque.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-089 — Hash-chain trust

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `kernel/ledger-services`, `security`, `adapters`.
- Original destination: Ledger Core chain rules; database atomic advancement; Security protected checkpoints.
- Original acceptance: Authenticated checkpoints, versioned encoding and recovery evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Ledger Core / Security / Database
- Calculations decision: No hash-chain verification or checkpoint trust.
- Acceptance gate: Calculation accepts supplied data, never claims chain authenticity; no checkpoint state.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.

## OVL-090 — Reversal interfaces

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `adapters`.
- Original destination: Exact reversal canonical; database enforces uniqueness.
- Original acceptance: Repeated accounts handled; concurrent duplicate reversal rejected.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Proposed authority: Ledger Core / Database
- Calculations decision: No reversal transaction interface or uniqueness authority.
- Acceptance gate: Negation arithmetic does not create a reversal; repeated accounts and concurrency remain external.
- Status: open; verify canonical API, source/consumer mapping, applicable numerical tests and migration before retirement.
