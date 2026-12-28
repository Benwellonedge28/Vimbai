# Calendar — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Civil dates, business calendars and day-count conventions. Runtime clock and scheduling; Accounting periods.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-49 | Calendar | OVL-053, OVL-112 | LC-019, LC-021, LC-034, LC-044 | Own civil dates and versioned business calendars; Runtime supplies clock, Accounting periods. | Validate temporal evidence using canonical dates; no scheduler. | Invalid civil date refused; holiday revision cannot change historical effective date. |

## Acceptance counterexample

Reject invalid civil dates; preserve historical holiday editions.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-053 — Calendar

- Priority: P1 (provisional).
- Evidence: common/src/dates.rs: initial validation permits invalid civil dates.
- Proposed reconciliation and destination: Calendar canonical civil and business dates; Runtime clock; Accounting periods.
- Design rewrite keys: `common/calendar`, `accounting`, `runtime`.
- Future implementation acceptance: Reject invalid dates; version holidays and recurrence.
- Status: design pending; implementation deferred.


### OVL-057 — Internationalisation

- Priority: P2 (provisional).
- Evidence: Common design scope.
- Proposed reconciliation and destination: Internationalisation presentation; Currency and Calendar semantic values.
- Design rewrite keys: `common/internationalisation`, `common/currency`, `common/calendar`.
- Future implementation acceptance: Locale changes never alter authoritative values.
- Status: design pending; implementation deferred.


### OVL-068 — Cash forecast

- Priority: P0 (provisional).
- Evidence: Treasury cash_forecast.rs: ignored monthly/annual recurrence and incomplete runway.
- Proposed reconciliation and destination: Treasury forecast; Calendar recurrence; Financial Math/Statistics.
- Design rewrite keys: `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`.
- Future implementation acceptance: All supported recurrences included; runway reflects net cash flows.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


### OVL-112 — Calendar recurrence and execution identity

- Priority: P1 (provisional).
- Evidence: rust/apps/worker/src/lib.rs: due_at_of and repeat_of use f64; due_key formats fractional instants to six decimals; every_of documents month recurrence.
- Proposed reconciliation and destination: Common Calendar owns recurrence and exact instant representation; Automation defines business schedule and missed-run policy; Runtime computes due work through Calendar. Preserve historical run IDs through explicit migration.
- Design rewrite keys: `runtime`, `apps/worker`, `automation`, `common/calendar`.
- Future implementation acceptance: No collisions between distinct supported instants; explicit precision and timezone; month-end, leap-year, DST and missed-run tests; no silent skipped financial obligations.
- Status: design pending; implementation deferred.


### OVL-120 — Period policy and time representation

- Priority: P1 (provisional).
- Evidence: application/automation-hands/src/lib.rs: now f64, month/day derived by string slicing; period_of supports empty, last_month or named; depreciation checks length and hyphen. standard.rs uses first_of_next_month.
- Proposed reconciliation and destination: Calendar owns validated dates, recurrence and time zones; Accounting owns fiscal period and close policy; Books provides configuration; Runtime supplies trusted clock; Automation Hands resolves typed period references.
- Design rewrite keys: `application/automation-hands`, `accounting`, `common/calendar`, `platform/books`, `runtime`, `automation`.
- Future implementation acceptance: Invalid periods rejected; non-calendar fiscal periods and time zones supported; occurrence identity deterministic; no forced monthly closure for every Book type. Preserve existing defaults where applicable and approved.
- Status: design pending; implementation deferred.


### OVL-228 — Mandatory validated accounting date

- Priority: P0 (provisional).
- Evidence: Database src/lib.rs journal_month returns Option from entry_date and common dates::month_of; both create_family paths condition period check on Some(month). Upstream date validation not established.
- Proposed reconciliation and destination: Common Calendar owns date parsing; Accounting determines effective period; Database requires validated period identity for every financial commit. Refines OVL-214 and OVL-221.
- Design rewrite keys: `common/calendar`, `accounting`, `adapters/database`.
- Future implementation acceptance: Missing, invalid and boundary dates cannot bypass closed-period enforcement; concurrent closure tests.
- Status: design pending; implementation deferred.


### OVL-234 — Complete period history and valid effective dates

- Priority: P0 (provisional).
- Evidence: periods.rs closed_months and reopen_period list at most 4000 records; refusal_for returns Ok(None) when month_of fails. close_period compares month rather than exact end date and permits same-month closure.
- Proposed reconciliation and destination: Use indexed complete period queries and validated Calendar dates; Accounting explicitly defines permitted early closure policy, Database enforces committed period state. Refines OVL-228.
- Design rewrite keys: `accounting`, `adapters/database`, `common/calendar`.
- Future implementation acceptance: Invalid dates refused before posting; more than 4000 historical records cannot hide a closure; policy tests for same-month closure.
- Status: design pending; implementation deferred.


### OVL-243 — Prepayment schedule and release semantics

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: prepayment_release_receipt requires unique matching schedule share, exact positive movement, posted status, reference format and month-end date; apply_prepayment_release verifies schedule and rejects duplicate period in released and release_receipts arrays. Schedule verifier opening uses exact Money and unique period set; remaining body not reviewed. Pinned baseline.
- Proposed reconciliation and destination: Accounting owns schedule, allocation, release timing and history semantics; Common Calendar owns dates; Database atomically applies validated transition and enforces unique release identity. Do not infer that month-end-only policy supports all reporting requirements.
- Design rewrite keys: `accounting`, `common/calendar`, `adapters/database`, `application`.
- Future implementation acceptance: Exact allocation conservation, valid periods, partial reporting without forced close, concurrent release uniqueness, replay and historical policy version tests.
- Status: design pending; implementation deferred.


## Next qualification

Retrieve original design, reconcile every clause, qualify nested file ownership, dependencies, public types, migration and independent tests. No physical source inventory is approved.


## Batch 2 — foundational responsibility contracts

Proposed semantic module families, not approved physical paths or Cargo packages. Existing specialist designs must be recovered before replacement. Each row requires executable positive, negative and boundary tests.

| ID | Candidate module family | Contract | Acceptance counterexample |
|---|---|---|---|
| CA-01 | `civil/validation` | Validate calendar system, year/month/day and leap rules; explicit supported range or resource refusal, no fabricated dates. | 2025-02-29 refuses; 2024-02-29 accepts. |
| CA-02 | `business/editions` | Immutable versioned holiday and weekend definitions with jurisdiction and effective dates; no assumed universal weekend. | Holiday update cannot change historical calculation replay. |
| CA-03 | `business/adjustment` | Explicit following, preceding, modified conventions and bounded search with typed exhaustion. | Modified following crossing month selects preceding under declared convention. |
| CA-04 | `day_count/conventions` | Exact rational day-count fractions with named versioned convention, endpoint rules and schedule evidence. | Actual/365 fixed differs from Actual/Actual across leap year. |
| CA-05 | `temporal/zones` | Versioned timezone evidence and explicit ambiguity/nonexistence handling; no host-local default. Runtime supplies clock. | DST fold requires disambiguation; nonexistent local time refuses. |
| CA-06 | `intervals/boundaries` | Explicit inclusive/exclusive interval semantics and calendar identity; Accounting owns period eligibility, ledger owns recorded/effective evidence. | Adjacent half-open windows neither duplicate nor omit boundary events. |
| CA-07 | `compatibility/legacy` | Existing dates.rs facade delegates after validated migration; historical malformed dates quarantined, not silently corrected. | Invalid legacy date cannot become verified evidence. |


## Batch 2 — cross-component integration controls

- B2-01: Common root owns exact numerical operations and typed errors. Currency, Units and Calendar consume these primitives; no reverse specialist dependency in the root primitive layer. Semantic prerequisites do not approve Cargo edges.
- B2-02: Currency identity and settlement quantum are distinct from Money precision; ledger validates declared currency evidence and journal interchange, Banking approves rates and Accounting determines recognition.
- B2-03: Units supplies dimensional compatibility and conversion evidence; Commodities supplies reference identity, Catalogue commercial products and Inventory stock facts. No implicit conversion of quantity to money.
- B2-04: Calendar supplies versioned dates and day-count fractions; Runtime supplies clocks and scheduling; Accounting owns periods; ledger binds temporal evidence. Financial Mathematics and Actuarial consume declared conventions, never duplicate them.
- B2-05: Market Data owns observation semantics, not approved rates; Valuation consumes versioned currency, quantity and date evidence. No network fetch inside pure calculation.
- B2-06: Internationalisation formats values without changing canonical identity or precision. Jurisdiction and Standards supply versioned reference evidence, not executable accounting policy.
- B2-07: Preserve historical bytes, reject malformed new input, distinguish unknown evidence from zero. All migrations require consumer equivalence and independent verification.
- B2-08: No new ledger amendment identified by these proposed contracts. Existing six-decimal interchange and ADR packaging constraints remain controlling. No source execution or physical module approval.

## Batch 3 — collective reference controls

- B3-01: All four reference components use stable typed identities and immutable edition references. Common root owns generic identifiers, intervals, exact numbers and digest primitives; no duplicate primitive types.
- B3-02: Reference Data acquires, distributes and caches datasets; Common defines their semantic validation. Authenticity and trust decisions remain with authorized external owners. Offline missing or stale evidence is explicit, never fabricated.
- B3-03: Jurisdiction describes authority and adoption evidence; Standards describes framework editions; Taxation, Compliance and Accounting decide applicability and recognition. No statutory defaults or executable policy engine in Common.
- B3-04: Classification maps reference concepts; Accounting owns account classification and chart decisions. A crosswalk is evidence, not an authorization to reclassify committed entries.
- B3-05: Internationalisation is a presentation and explicit input-parsing boundary; canonical serialization and ledger commitment are locale-independent. Currency and Calendar retain semantic authority.
- B3-06: Reference editions may be superseded, never destructively rewritten. Effective time and recorded time remain distinct. Historical lookup requires the originally bound edition or explicit unavailable evidence.
- B3-07: Semantic prerequisites do not approve Cargo dependencies. Root primitives cannot depend on specialist modules; shared reference contracts must not create mutual imports.
- B3-08: All tests below are proposed acceptance obligations, not executed results. No ledger amendment is proposed; XO-48, XO-50, XO-51, XO-59 boundaries must be checked against the retained ledger register. Original specialist documents remain missing; no replacement approval.


## Batch 4 — collective economic semantics controls

- B4-01: Commodity identity, instrument identity, agreement revision and occurrence identity are distinct typed references. Common root owns generic identity primitives; no duplicate Money or Quantity representation.
- B4-02: Commodities owns grades and reference specifications; Catalogue owns commercial products, Inventory owns stock, Logistics owns delivery execution and Costing owns cost assignment.
- B4-03: Financial Instruments owns typed instrument terms; Contracts owns generic agreement terms. Instrument-specific terms reference agreement revisions without duplicating generic obligations or introducing reciprocal dependencies.
- B4-04: Domain Contracts owns lifecycle and enforceability workflows; Investment owns holdings; Accounting owns classification, recognition and measurement policy. Common structural validation is not a business approval.
- B4-05: Economic Events represents occurrences, not transport messages or journal entries. Platform Events owns delivery; Application orchestrates; ledger-core owns operation equivalence and commitment evidence.
- B4-06: Market Data observations and Valuation results reference immutable terms, grade, currency, quantity and calendar editions. No network acquisition, pricing engine or implicit currency conversion in these four components.
- B4-07: Preserve exact decimals and rational quantities, distinguish unknown from zero, retain historical evidence and explicit uncertainty. Six-decimal journal interchange remains a separate existing boundary.
- B4-08: Proposed module families and semantic prerequisites are not approved Cargo edges or physical files. No ledger amendment is identified by this batch; original specialist recovery, indirect master screening and executable qualification remain pending.


## Collective reconciliation — batch 5 mathematical integration

- **MC-25 — Single numerical owner:** Common root owns generic arithmetic and transcendental algorithms; specialists delegate. No competing decimal type.
- **MC-26 — Approximation evidence:** Every approximate result records method/version, input digest, precision, enclosure or justified error estimate, and convergence status. Estimates are not certified bounds.
- **MC-27 — Resource and failure:** Caller supplies resource budget; deterministic work accounting; exhausted budget returns incomplete outcome, never success or zero.
- **MC-28 — Monetary boundary:** Quantise only under explicit policy; preserve currency and residual; existing six-decimal journal interchange remains until approved amendment.
- **MC-29 — Model ownership:** Common owns reusable primitives; Calculations owns approved specialist measurement; domains own facts and decisions; Accounting recognition; ledger-core commitment.
- **MC-30 — Historical reproducibility:** Pin data, assumptions, calendar, method and precision versions; no implicit current time or network; historical evidence remains immutable.
- **MC-31 — Independent tests:** Use exact rational reference cases, independently derived bounds, metamorphic properties and adversarial cases; no float oracle for authoritative results.
- **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.

All contracts are proposed design obligations, not executable evidence. Original specialist designs remain unavailable; recover and reconcile before replacement. Remaining 240 indirect master findings are not qualified by this batch.

Consumer boundary: use versioned mathematical results only where applicable; do not implement competing algorithms or infer business authority from a mathematical result. No new dependency is implied.


## Collective reconciliation batch 6 — Market and valuation foundations

### Collective integration controls

- **MC-33 — Observation versus approval:** Market Data records evidence; Banking approves posting rates; Currency converts. Reject market quote substituted for approval.
- **MC-34 — Historical knowledge:** Separate effective and knowledge times; pin editions. Replay must exclude later revisions.
- **MC-35 — Single mathematical engine:** Valuation delegates generic numerical, probability and discount algorithms; no duplicate production pricing model pending ownership approval.
- **MC-36 — Measurement versus recognition:** Valuation returns evidence, Accounting selects recognition and ledger-core validates committed effects. No direct journal writer.
- **MC-37 — Precision and uncertainty:** No floats; distinguish numerical enclosure from model uncertainty; explicit quantisation with refusal on unresolved rounding.
- **MC-38 — Offline evidence:** Pure selection and measurement consume supplied snapshots; Integrations and Reference Data own transport; missing evidence is typed failure.
- **MC-39 — Resource and determinism:** Explicit budgets and stable ordering; exhaustion cannot produce certified result; no hardcoded business capacity.
- **MC-40 — Qualification:** Independent vectors, historical replay and consumer migration required; no implied Cargo package approval or D4 claim.

All module paths below are semantic candidates, not verified physical files. Original specialist designs remain missing; 240 indirect master findings remain pending. No repository rescan, code changes or ledger amendments. XO-52 and XO-53 remain controlling ledger interfaces.

Consumer boundary: preserve supplied observation and valuation evidence references when applicable; do not introduce market ingestion, valuation arithmetic or posting authority into this component. Existing component ownership remains unchanged.


## Collective reconciliation batch 7 — Indirect master findings, tranche 1

40 of 240 indirect findings individually assessed. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-002 — Payroll and HR

- Common interfaces: units, calendar, common.
- Proposed obligation: Represent leave quantities and dated remuneration inputs without implicit unit conversion.
- External ownership and acceptance: HR owns enrolment and leave; Payroll owns valuation; test hours versus days with explicit conversion evidence.
- Original master acceptance: One enrolment and leave authority; monetary payroll consumes verified facts.

#### OVL-003 — Tax obligations

- Common interfaces: currency, calendar, jurisdiction, common.
- Proposed obligation: Supply dated currency and jurisdiction references and exact amounts for statutory versus posted reconciliation.
- External ownership and acceptance: Taxation owns obligations; Accounting owns recognition; test reversal and effective-date mismatch without netting away differences.
- Original master acceptance: Reconcile statutory and posted balances with effective dates, reversals and provenance.

#### OVL-012 — Bank reconciliation

- Common interfaces: common, currency, calendar.
- Proposed obligation: Supply exact comparison and explicit tolerance primitives with dated currency context.
- External ownership and acceptance: Bank reconciliation owns matching; test tolerance does not authorize cross-currency equality.
- Original master acceptance: One matching authority, explicit tolerances, complete scoped data and historical migration.

#### OVL-027 — NPO volunteers

- Common interfaces: common, calendar.
- Proposed obligation: Provide opaque volunteer reference and dated service facts.
- External ownership and acceptance: HR/NPO own identity and service history; test Common stores no volunteer register.
- Original master acceptance: Single volunteer identity and service history.

#### OVL-031 — Budget profit and loss

- Common interfaces: common, financial_math, calendar.
- Proposed obligation: Represent dated scenarios and exact assumptions separately from observed facts.
- External ownership and acceptance: Budgeting owns forecasts; test scenario cannot be presented as actual.
- Original master acceptance: Actuals and forecasts clearly separated; applicable tax assumptions explicit.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-061 — Group tax

- Common interfaces: jurisdiction, calendar, standards.
- Proposed obligation: Supply dated jurisdiction and legislation references.
- External ownership and acceptance: Taxation owns determination; test different effective editions without duplicate tax computation.
- Original master acceptance: One tax determination with jurisdiction and effective dates.

#### OVL-065 — Foreign operation translation

- Common interfaces: currency, calendar, common.
- Proposed obligation: Supply dated rate evidence and exact conversion primitives.
- External ownership and acceptance: Group Accounting owns translation; test rate orientation and preserve translation versus remeasurement distinction.
- Original master acceptance: Distinguish remeasurement from translation; complete CTA reconciliation.

#### OVL-071 — Interim reporting

- Common interfaces: calendar, standards, common.
- Proposed obligation: Supply arbitrary date intervals and exact aggregation.
- External ownership and acceptance: Accounting and Reporting own interim facts; test partial periods without invented comparatives.
- Original master acceptance: Any period from actual records; no fabricated comparatives or fixed tax assumptions.

#### OVL-078 — R&D tax credit

- Common interfaces: jurisdiction, calendar, standards.
- Proposed obligation: Supply effective legislation and date references.
- External ownership and acceptance: Taxation owns eligibility; test R&D tax credit distinct from credit risk.
- Original master acceptance: Effective jurisdiction and legislation; not confused with credit risk.

#### OVL-085 — Ageing duplication

- Common interfaces: calendar, common.
- Proposed obligation: Supply interval boundary and exact amount primitives.
- External ownership and acceptance: Payables and Receivables own ageing; test boundary dates belong to exactly one bucket.
- Original master acceptance: No overlapping buckets; reconcile total overdue amounts.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-118 — Depreciation and period-close ordering

- Common interfaces: calendar, common.
- Proposed obligation: Provide effective dates, intervals and exact amounts.
- External ownership and acceptance: Accounting and Automation own depreciation ordering; test late facts without changing historical dates.
- Original master acceptance: Concurrent and restarted execution cannot close prematurely or duplicate depreciation; late entries follow authorised reopening or adjustment policy; reporting remains continuously available. Actual scheduler ordering unverified.

#### OVL-137 — Worker liveness and distributed execution

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked durations and occurrence identity.
- External ownership and acceptance: Runtime owns leases and recovery; elapsed time cannot prove exclusive execution.
- Original master acceptance: Stalled worker detected; restart and overlapping workers cannot duplicate financial effects; missed occurrences recover under explicit policy.

#### OVL-153 — Revenue recognition evidence and allocation

- Common interfaces: contracts, common, calendar.
- Proposed obligation: Provide agreement revisions, exact allocation and independent date values.
- External ownership and acceptance: Accounting owns revenue recognition; test residual conservation and zero denominator refusal.
- Original master acceptance: Preserve exact allocation; validate progress and denominators; reconcile residual allocation and cumulative versus incremental recognition; verify contract modifications, satisfaction evidence and independent billing dates before posting.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-166 — Period state and commit isolation

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact interval and revision comparisons.
- External ownership and acceptance: Accounting and Database own period eligibility and isolation; date comparison alone cannot authorize posting.
- Original master acceptance: Race closing, reopening and posting, including backdated entries; every outcome corresponds to an authorised serial order.

#### OVL-191 — Canonical accounting specification and continuous report contract

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact aggregation and arbitrary as-of intervals.
- External ownership and acceptance: Accounting owns reports; distinguish pending facts from committed revision.
- Original master acceptance: Report arbitrary as-of dates from one committed revision; pending operations excluded or explicitly labelled; no duplicate normative design.

#### OVL-201 — Autonomous reporting and pending financial effects

- Common interfaces: common, calendar, economic_events.
- Proposed obligation: Provide effective dates, exact amounts and occurrence references.
- External ownership and acceptance: Accounting owns continuous reporting; provisional effects must remain distinguishable.
- Original master acceptance: Reports before close are correct at a stated revision; missing policy refuses posting; provisional figures disclose pending effects.

#### OVL-202 — Executable automation and default rule ownership

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked due dates and operation identifiers.
- External ownership and acceptance: Automation owns scheduling and execution; identity alone cannot prove completion.
- Original master acceptance: Initialisation is idempotent; due actions are authorised and traceable; no duplicate posting; closing cannot precede required work.

#### OVL-203 — Book-owned measure definitions and source vocabulary

- Common interfaces: common, statistics, calendar.
- Proposed obligation: Provide exact ratios, aggregation and explicit intervals.
- External ownership and acceptance: Books owns measure definitions; undefined denominator must not become zero.
- Original master acceptance: Editable measures use canonical sources, explicit windows and visible errors; no hidden hardcoded industry branch or silent zero.

#### OVL-214 — Account and period precondition commitment

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked revision and date comparisons.
- External ownership and acceptance: Accounting, ledger-core and Database own preconditions; stale context must be revalidated before retry.
- Original master acceptance: Race account changes and period close against posting; no stale-policy commitment; retry revalidates.


Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-221 — Transactional predecessor and period enforcement

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked predecessor references and interval comparisons.
- External ownership and acceptance: Database owns coordination; stale date or head evidence cannot authorize append.
- Original master acceptance: Concurrent close versus append, separate connections, independent Books and stale predecessor tests; verify all period mutations share coordination.

#### OVL-233 — Period reopening semantic transition

- Common interfaces: common, calendar.
- Proposed obligation: Represent dated intervals and revision references without lifecycle policy.
- External ownership and acceptance: Accounting owns reopening and Database coordination; actor reference alone is not authorization.
- Original master acceptance: Concurrent close/reopen/append tests, stale reopen refusal and durable actor/reason evidence.

#### OVL-238 — Depreciation register transition and replay

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact amounts, period references and checked revisions.
- External ownership and acceptance: Assets and Database own depreciation transition; changed snapshot must not be equivalent.
- Original master acceptance: Concurrent and repeated depreciation requests produce one effect per authorised recognition identity; changed snapshot refuses.

#### OVL-240 — Prepayment release policy versus persistence

- Common interfaces: common, calendar, financial_math.
- Proposed obligation: Provide exact schedule fractions and explicit quantisation.
- External ownership and acceptance: Accounting owns release policy; Database owns atomic uniqueness and stale policy refusal.
- Original master acceptance: Exact scheduled release, duplicate refusal, changed policy and concurrent release parity across both backends.

#### OVL-250 — Automation depreciation completion evidence

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact charge amounts and asset-period references.
- External ownership and acceptance: Application requires durable financial evidence; successful calculation is not commitment.
- Original master acceptance: Trace downstream calls; demonstrate each completed asset-period has exactly one committed journal effect, including interruption and resume.

#### OVL-253 — Atomic depreciation lifecycle

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact depreciation amounts and dated occurrence references.
- External ownership and acceptance: Accounting and Database own atomic effects or explicit pending state; no false completion.
- Original master acceptance: Inject failure between writes; no double charge or false completion; receipt links journal and register.

#### OVL-254 — Depreciation uniqueness and complete enumeration

- Common interfaces: common, calendar.
- Proposed obligation: Provide scoped asset-period identity and checked cursor primitives.
- External ownership and acceptance: Database owns uniqueness and Assets complete enumeration; no fixed record cap.
- Original master acceptance: Test more than 1000 assets and charges, concurrent duplicate attempts and restart.

#### OVL-258 — Metadata ordering and protected namespaces

- Common interfaces: common, calendar.
- Proposed obligation: Provide deterministic version and timestamp comparison primitives.
- External ownership and acceptance: Offline Sync owns nonfinancial merge; never apply last-write-wins to financial history.
- Original master acceptance: Out-of-order and equal-time concurrent writes converge; protected namespaces cannot be changed by generic metadata operations.


Remaining indirect findings: 40. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 12 — Indirect master findings, tranche 6

240 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-284 — PostgreSQL active connection admission

- Common interfaces: common, calendar.
- Proposed obligation: Checked durations and resource counts.
- External ownership and acceptance: Database and Runtime own admission and cancellation; no unbounded thread growth.
- Original master acceptance: Concurrent load respects configured active limit, deadlines and cancellation; no unbounded thread growth.

#### OVL-285 — Monotonic database ordering

- Common interfaces: common, calendar.
- Proposed obligation: Separate wall-clock observations from monotonic ordering keys.
- External ownership and acceptance: Database owns cursor order and sync sequence; equal or regressed clocks cannot lose rows.
- Original master acceptance: Equal timestamps and clock regression do not skip or duplicate cursor results; sync sequence independently verified.

#### OVL-292 — Membership departure and audit atomicity

- Common interfaces: common, calendar.
- Proposed obligation: Versioned revocation evidence references and temporal comparison.
- External ownership and acceptance: Tenancy and Offline Sync own authority policy; Database commits audit evidence atomically.
- Original master acceptance: Crash between transition and evidence cannot lose audit; stale device cannot commit after revocation under defined offline policy.


Remaining indirect findings: 0. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Batch 13 — Collective ownership and duplication elimination

Proposed controlling allocation for the retained working designs, not a source-level duplication audit. Consumer names denote semantic use, not Cargo dependencies. Root must not import specialist packages under R1; opaque references or caller-supplied evidence avoid reverse dependencies. Existing APIs and historical requirements remain until migration is verified. No original specialist design is replaced.

| Contract | Authority | Consumers | Responsibility | Nonduplication boundary | Required counterexample |
|---|---|---|---|---|---|
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-10 | internationalisation | currency calendar classification | Locale presentation and parsing | Canonical encoding stays in root; labels never replace identity. | Changing locale cannot change canonical amount bytes. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-03 | root | units calendar financial_math | Fraction implementations | numeric/fractions | Preserve exact numerator and denominator; reject zero denominator. | One third multiplied by three equals one exactly. |
| DA-14 | calendar | financial_math actuarial | Day-count algorithms | day_count/conventions | Financial Math supplies convention selection, not calendar implementation. | Compare leap-year Actual/Actual and 30/360 fixtures. |
| DA-15 | calendar | jurisdiction standards contracts market_data | Date interval predicates | intervals/boundaries | Each specialist owns meaning of effective interval. | Adjacent half-open intervals never overlap. |
| DA-16 | calendar | internationalisation market_data | Timezone resolution | temporal/zones | Presentation remains Internationalisation; observed instant stays immutable. | Ambiguous local time requires explicit resolution. |
| DA-20 | internationalisation | currency calendar classification | Locale formatting | locale/identity | Canonical root encoding never uses locale. | Locale change leaves digest input unchanged. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/calendar/business/adjustment.rs` | CA-03 — Explicit following, preceding, modified conventions and bounded search with typed exhaustion. |
| `src/calendar/business/editions.rs` | CA-02 — Immutable versioned holiday and weekend definitions with jurisdiction and effective dates; no assumed universal weekend. |
| `src/calendar/business/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/civil/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/civil/validation.rs` | CA-01 — Validate calendar system, year/month/day and leap rules; explicit supported range or resource refusal, no fabricated dates. |
| `src/calendar/compatibility/legacy.rs` | CA-07 — Existing dates.rs facade delegates after validated migration; historical malformed dates quarantined, not silently corrected. |
| `src/calendar/compatibility/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/day_count/conventions.rs` | CA-04 — Exact rational day-count fractions with named versioned convention, endpoint rules and schedule evidence. |
| `src/calendar/day_count/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/intervals/boundaries.rs` | CA-06 — Explicit inclusive/exclusive interval semantics and calendar identity; Accounting owns period eligibility, ledger owns recorded/effective evidence. |
| `src/calendar/intervals/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/temporal/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/calendar/temporal/zones.rs` | CA-05 — Versioned timezone evidence and explicit ambiguity/nonexistence handling; no host-local default. Runtime supplies clock. |
| `test_vectors/calendar/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/calendar/contracts.rs` | Positive, negative and boundary cases for CA-01, CA-02, CA-03, CA-04, CA-05, CA-06, CA-07. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Specify calendar editions, day count, ambiguous local time and interval endpoints. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/calendar/TEMPORAL-CONVENTIONS.md`
- `src/calendar/business/adjustment.rs`
- `src/calendar/business/editions.rs`
- `src/calendar/business/mod.rs`
- `src/calendar/civil/mod.rs`
- `src/calendar/civil/validation.rs`
- `src/calendar/compatibility/legacy.rs`
- `src/calendar/compatibility/mod.rs`
- `src/calendar/day_count/conventions.rs`
- `src/calendar/day_count/mod.rs`
- `src/calendar/intervals/boundaries.rs`
- `src/calendar/intervals/mod.rs`
- `src/calendar/mod.rs`
- `src/calendar/temporal/mod.rs`
- `src/calendar/temporal/zones.rs`
- `test_vectors/calendar/vectors.json`
- `tests/calendar/contracts.rs`


## Batch 21 — individual specialist source contracts

### FC-179 — `src/calendar/business/adjustment.rs`

- **Responsibility:** Business-day convention application
- **Inputs:** Date, edition, convention, search budget
- **Outputs:** Adjusted date and evidence
- **Invariant:** Modified following respects original month
- **Failure:** No eligible date within budget
- **Semantic prerequisite:** calendar/business/editions.rs; calendar/civil/validation.rs
- **Acceptance:** Month-end holiday with next business day next month uses preceding under modified following

### FC-180 — `src/calendar/business/editions.rs`

- **Responsibility:** Versioned business calendar definition
- **Inputs:** Calendar ID, jurisdiction reference, holidays, weekend rules, validity
- **Outputs:** Immutable edition
- **Invariant:** No universal weekend assumption
- **Failure:** Conflicting rules or missing coverage
- **Semantic prerequisite:** primitives/identifiers; temporal
- **Acceptance:** Friday can be nonworking in one edition and working in another

### FC-181 — `src/calendar/business/mod.rs`

- **Responsibility:** Declare and curate calendar/business module
- **Inputs:** Qualified child declarations: src/calendar/business/adjustment.rs, src/calendar/business/editions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/adjustment.rs; src/calendar/business/editions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-182 — `src/calendar/civil/mod.rs`

- **Responsibility:** Declare and curate calendar/civil module
- **Inputs:** Qualified child declarations: src/calendar/civil/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/civil/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-183 — `src/calendar/civil/validation.rs`

- **Responsibility:** Calendar-specific civil date validation
- **Inputs:** Calendar system and year/month/day
- **Outputs:** Validated date
- **Invariant:** Apply explicit calendar leap rules
- **Failure:** Invalid date or unsupported system
- **Semantic prerequisite:** temporal/civil_date.rs
- **Acceptance:** Gregorian 1900-02-29 fails; 2000-02-29 succeeds

### FC-184 — `src/calendar/compatibility/legacy.rs`

- **Responsibility:** Legacy date facade
- **Inputs:** Historical date text and explicit convention
- **Outputs:** Validated date or preserved failure
- **Invariant:** No silent repair
- **Failure:** Malformed or ambiguous date
- **Semantic prerequisite:** calendar/civil/validation.rs; temporal/parsing.rs
- **Acceptance:** 2025-02-30 rejected without rewriting input

### FC-185 — `src/calendar/compatibility/mod.rs`

- **Responsibility:** Declare and curate calendar/compatibility module
- **Inputs:** Qualified child declarations: src/calendar/compatibility/legacy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/compatibility/legacy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-186 — `src/calendar/day_count/conventions.rs`

- **Responsibility:** Exact day-count convention
- **Inputs:** Dates, convention edition, schedule evidence
- **Outputs:** Rational year fraction
- **Invariant:** Endpoint and denominator rules explicit
- **Failure:** Missing schedule or invalid ordering
- **Semantic prerequisite:** calendar/civil/validation.rs; numeric/fractions
- **Acceptance:** ACT/365F for one day returns 1/365

### FC-187 — `src/calendar/day_count/mod.rs`

- **Responsibility:** Declare and curate calendar/day_count module
- **Inputs:** Qualified child declarations: src/calendar/day_count/conventions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/day_count/conventions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-188 — `src/calendar/intervals/boundaries.rs`

- **Responsibility:** Calendar-aware interval boundaries
- **Inputs:** Validated endpoints and inclusion policy
- **Outputs:** Interval or intersection
- **Invariant:** Delegate generic interval predicates; no period closure authority
- **Failure:** Inverted endpoints or incompatible calendars
- **Semantic prerequisite:** temporal/interval.rs; calendar/civil/validation.rs
- **Acceptance:** Adjacent half-open intervals share no day

### FC-189 — `src/calendar/intervals/mod.rs`

- **Responsibility:** Declare and curate calendar/intervals module
- **Inputs:** Qualified child declarations: src/calendar/intervals/boundaries.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/intervals/boundaries.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-190 — `src/calendar/mod.rs`

- **Responsibility:** Declare and curate calendar module
- **Inputs:** Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/mod.rs; src/calendar/civil/mod.rs; src/calendar/compatibility/mod.rs; src/calendar/day_count/mod.rs; src/calendar/intervals/mod.rs; src/calendar/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-191 — `src/calendar/temporal/mod.rs`

- **Responsibility:** Declare and curate calendar/temporal module
- **Inputs:** Qualified child declarations: src/calendar/temporal/zones.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/temporal/zones.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-192 — `src/calendar/temporal/zones.rs`

- **Responsibility:** Versioned local time resolution
- **Inputs:** Local time, zone ID, rules edition, disambiguation
- **Outputs:** Instant or ambiguity/nonexistence result
- **Invariant:** No host-local default
- **Failure:** Gap, overlap without choice, missing rules
- **Semantic prerequisite:** temporal/instant.rs; temporal/offset.rs
- **Acceptance:** DST overlap requires explicit choice


## Batch 26 — Supporting file contracts

### FC-455 — `specifications/calendar/TEMPORAL-CONVENTIONS.md`

- **Responsibility:** Maintain normative design for TEMPORAL-CONVENTIONS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 1900 leap day rejects; ACT/365F one day equals 1/365

### FC-456 — `test_vectors/calendar/vectors.json`

- **Responsibility:** Portable independent oracle dataset for calendar
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 1900 leap day rejects; ACT/365F one day equals 1/365

### FC-457 — `tests/calendar/contracts.rs`

- **Responsibility:** Execute calendar positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 1900 leap day rejects; ACT/365F one day equals 1/365


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `calendar` has 17 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 38 — Source reconciliation

Batch 38: SRC-008 requires real calendar validation, not string shape; see ../assurance/SOURCE-RECONCILIATION.md.

## Batch 39 source obligations

- SRC-013: Calendar: validated civil dates, checked arithmetic, typed integer instants; explicit offset semantics. Acceptance: Reject 2026-02-30, NaN and infinity; extreme offsets return typed error; leap-year roundtrip.
- SRC-014: Runtime supplies explicit clock evidence; pure Common receives typed instant; monotonic elapsed time distinct from wall time. Acceptance: Injected pre-epoch, rollback, equal timestamps and unavailable clock; replay independent of live time.
See `../assurance/SOURCE-RECONCILIATION.md` for evidence.


## Batch 43 — original design evidence

## calendar

Original: [CALENDAR-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/calendar/CALENDAR-DESIGN.md); blob `94e7f702d5e14c2a68409efc01699015f4f31e11`; retrieved text length 104705 characters.

Proposed contract: Separate civil date, instant, duration, calendar period and business calendar. Pin calendar and time-zone revisions; explicit ambiguity and gap policies. Runtime supplies clock evidence; pure calendar does not read wall time. Checked arithmetic and typed parse errors.

Acceptance vectors (not executed): Reject February 30 and nonfinite instants; leap-year century cases; offset validation; DST gap/fold; overflow; holiday revision; offline replay.

Migration: retain legacy public interfaces as adapters until consumer inventory and conformance pass; do not create a competing authority. Full original requirement mapping and approval remain pending.



## Batch 48 supplement
See `specifications/calendar/TEMPORAL-REPLAY-CONTRACT.md` for proposed interface, failure and replay requirements. Clock acquisition belongs to runtime; accounting owns fiscal policy; calendar owns date computation.


## Batch 79 — Calendar closure

Original and dates.rs retrieved at pinned commit; relevant opening sections reviewed. See assurance/CALENDAR-ORIGINAL-CLOSURE-REVIEW.md for nine proposed dispositions and temporal vectors.
