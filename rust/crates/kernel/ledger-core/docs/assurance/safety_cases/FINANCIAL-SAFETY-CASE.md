# Vimbai Ledger Core — Financial Safety Case

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Top claim

A Book's ledger never shows an amount, balance or history that its committed entries do not support, and says so when it cannot tell.
Requirements: sections 69 and 70 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md).

| Claim | Argument | Evidence | Assumption | Status |
| --- | --- | --- | --- | --- |
| C1 Every posted entry balances | The one door refuses any unbalanced entry before it is stamped, and Accounting stamps only through it | LC-001, LC-008 in the [invariant catalogue](../../specifications/invariants/INVARIANT-CATALOGUE.md) | Nobody writes to the store around Accounting | Supported |
| C2 Amounts are exact | Money is exact decimal; seven places are refused; nothing rounds | LC-002 to LC-004 | — | Supported |
| C3 Posted history is not changed unseen | Each entry commits its facts and its predecessor | LC-012, LC-026, PO-03 | SHA-256 collision resistance | Supported |
| C4 Missing or rebuilt history is seen | A trusted checkpoint catches both | LC-028, LC-029, PO-06 | A checkpoint is kept apart and signed | Supported in the kernel; not yet in operation |
| C5 Corrections are honest | Whole reversals only, once, in the same money | LC-013 to LC-016 | — | Supported |
| C6 Repeats post once | Same operation, same content posts once | LC-022 | Operations are unique per request | Supported |
| C7 Balances shown are the entries' balances | A kept balance is checked against its entries and the entries win | PO-05 | — | Supported |
| C8 Offline and multi-device work cannot finalise a partial state | — | — | — | Open |

### Residual risks

1. Checkpoints are not yet taken or kept apart, so C4 does not hold in operation (see the [threat model](../threat_models/THREAT-MODEL.md), T-02, T-03).
2. C8 is open until Offline Sync and distributed contracts are built.
3. Six invariants are open in the catalogue.

### Review

Written from the code and tests on 2027-01-01 by the team building P17. It has not been reviewed by anyone independent; an
independent review is a qualification requirement in [QUALIFICATION-CRITERIA.md](../qualification/QUALIFICATION-CRITERIA.md).

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 69–70; latest alias dispositions control physical paths.

## Purpose and scope

Record claims, arguments, evidence, assumptions, residual risks and reviewer; unproven claims remain open.

## Specific contract and counterexample

Top claim: authoritative financial history is correct within declared scope and assumptions. Subclaims cover exact balance, immutable history, atomic effects, idempotency, trusted evidence and recoverability. Each requires linked tests and independent review. Current evidence is design-only; all executable claims remain open. A valid hash alone cannot discharge the top claim.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 69. Financial assurance and safety cases

Top claim: authoritative financial effects preserve exact ledger invariants within declared trust, durability and authority assumptions. Subclaims: exact arithmetic; immutable history; atomic durable effects; concurrency safety; evidence binding; offline/distributed authority; historical verification; safe recovery; resource-aware refusal. For each claim record argument, supporting tests/proofs, responsible owner, assumptions, residual risk and independent reviewer. Distinguish financial consistency from source-fact truth, authorization, confidentiality and infrastructure availability. Compromised trust anchors, unavailable historical evidence and unsupported backend capabilities limit assurance. No universal guarantee from hash chains or signatures alone. Changes invalidate affected evidence and require requalification. Safety takes precedence over availability when authoritative correctness cannot be established.

## 70. Final implementation and D4 qualification gates

D4 is a target subject to the repository's authoritative readiness definition. Require approved design and ADR reconciliation; complete per-file contracts; resolved dependency graph and boundary checks; exact-only authoritative paths; all LC and F predicates verified; historical compatibility; both supported backend conformance suites; security and tenancy integration; offline and distributed contracts for supported deployment modes; fault recovery; deterministic cross-platform vectors; independent verification; performance evidence; full consumer and generic-writer reachability audit; and independent review. Record each gate with owner, commit, test command, result and evidence hash. Unsupported optional capabilities must be explicitly excluded from qualification scope, not marked passed. Run repository-required formatting, lint, build, tests and CI under applicable instructions; no failing code pushed. No implementation, proof execution, benchmark or D4 certification is asserted by this design extension. Preserve one pure kernel and all original ownership boundaries.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.


## Individual qualification — batch 3

These obligations refine the controlling design; they do not establish executed evidence or transfer external ownership.

### SC-Q01 — Exact financial safety

**Parent invariants:** LC-001, LC-002, LC-009.

**Normative requirement:** Require a claim tree linking each accepted journal to exact Common Money predicates and scoped conservation.

**Minimum acceptance scenario:** A balanced floating-point journal must not discharge exactness.

**Evidence status:** pending execution and independent review.

### SC-Q02 — Atomic effect safety

**Parent invariants:** LC-021, LC-024.

**Normative requirement:** Bind the safety claim to backend atomic execution and protected dependency evidence, not a successful validation alone.

**Minimum acceptance scenario:** Crash after staging one effect must expose neither a partial committed group nor a success receipt.

**Evidence status:** pending execution and independent review.

### SC-Q03 — Outcome assurance

**Parent invariants:** LC-022, LC-023.

**Normative requirement:** Require durable operation identity and outcome resolution before claiming exactly-once financial effects.

**Minimum acceptance scenario:** Lost response followed by retry must return the original outcome.

**Evidence status:** pending execution and independent review.

### SC-Q04 — History trust

**Parent invariants:** LC-025, LC-028, LC-029.

**Normative requirement:** Separate continuity, completeness and anchor trust claims; disclose the interval and missing evidence.

**Minimum acceptance scenario:** A self-consistent truncated chain cannot establish complete history.

**Evidence status:** pending execution and independent review.

### SC-Q05 — Recovery and finality

**Parent invariants:** LC-030, LC-032.

**Normative requirement:** Keep restoration and distributed activation claims open until authority and replay equivalence are evidenced.

**Minimum acceptance scenario:** A valid snapshot with stale authority must not activate.

**Evidence status:** pending execution and independent review.

### SC-Q06 — Residual risk and review

**Parent invariants:** LC-047, LC-050.

**Normative requirement:** Record claim ID, scope, assumptions, evidence digest, owner, reviewer and open defeaters; invalidate affected claims on changes.

**Minimum acceptance scenario:** An unexecuted test or unresolved defeater cannot yield a passed safety claim.

**Evidence status:** pending execution and independent review.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| SC-Q01 | LC-001, LC-002, LC-009 | `tests/double_entry.rs`, `tests/exact_money.rs` |
| SC-Q02 | LC-021, LC-024 | `tests/concurrency_contracts.rs`, `tests/posting_contracts.rs` |
| SC-Q03 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| SC-Q04 | LC-025, LC-028, LC-029 | `tests/checkpoints.rs`, `tests/hash_chains.rs`, `tests/merkle_proofs.rs` |
| SC-Q05 | LC-030, LC-032 | `tests/distributed_contracts.rs`, `tests/recovery_contracts.rs` |
| SC-Q06 | LC-047, LC-050 | `tests/regression_tests.rs` |


## Cross-crate ownership qualification (88.26)

The controlling interface contracts are in `LEDGER-DESIGN.md` section 88.26. The following acceptance scenarios are mandatory for this document’s scope; evidence remains pending.

- XO-01 (Common): Equivalent decimal representations produce the same versioned financial meaning; unsupported precision fails explicitly.
- XO-03 (Accounting): An otherwise balanced but incomplete declared effect set cannot be committed.
- XO-05 (Database): Crash after commit before response resolves the original outcome without duplicate effects.
- XO-07 (Security and access control): A valid authorization for a different book cannot authorize commitment.
- XO-11 (Offline-sync): Two divergent provisional histories cannot both become final by local validation alone.
- XO-13 (Audit and reporting): A valid hash chain with an untrusted anchor cannot be reported as independently authenticated.


## Specialised domain interface qualification (section 88.27)

- XO-16 (Assets): Fully depreciated active asset remains active; explicit disposal uses a distinct event; invalid rate cannot become zero.
- XO-17 (Inventory and Costing): Fractional stock issue with missing residual or unsupported valuation policy fails; stock eligibility is established externally.
- XO-18 (Equity and Ownership): Missing issuance terms or wrong-book account fails; no fixed nominal value or duplicate shareholder register.
- XO-19 (Partnerships): Allocation omitting a residual fails; a capital posting does not change legal ownership by itself.
- XO-20 (Investment and Finance): A forecast or unapproved valuation cannot become a committed holding or recognised balance.
- XO-21 (Liabilities and Treasury): Concurrent settlement against stale obligation evidence is refused; a funding forecast is not a debt balance.
- XO-22 (Banking): An unmatched statement item cannot be silently treated as reconciled; tolerance does not excuse unbalanced posting.
- XO-23 (Insurance): Caller-supplied coverage without authoritative evidence cannot validate settlement; duplicate claim retry cannot duplicate effects.
- XO-24 (Pensions): Actual zero return remains distinct from absent return; missing measurement cannot be accepted as zero.
- XO-25 (Taxation): Missing applicable rate fails; current/deferred balance versus movement and OCI/equity effects reconcile without default rate.
- XO-26 (Payroll and HR): Missing enrolment or stale leave evidence blocks applicable commitment; net pay and deductions reconcile exactly.
- XO-27 (Public Finance and Budgeting): A budget allocation alone cannot create a committed expense; required stale appropriation evidence blocks commitment.
- XO-28 (NPO): Missing liabilities or depreciation cannot be replaced by fabricated balances.
- XO-29 (Payables and Receivables): Concurrent settlement or allocation cannot consume the same protected obligation twice; equivalent retry resolves original outcome.

All scenarios require external fact-owner evidence, canonical Core validation and, where commitment is involved, durable backend outcome evidence. No scenario has been executed. Missing evidence blocks qualification.


## Operational and supporting domain interfaces (XO-30–XO-43)

These proposed contracts refine XO-03, XO-06 and XO-14. Application assembles trusted evidence; Accounting determines recognition; Core validates financial integrity; Database protects dependency versions and commits atomically. External eligibility checks are not implemented in Core. Master anchors indicate relevant findings, not proof of existing source interfaces. All acceptance scenarios are unexecuted. No new source paths or dependencies are authorised.

| ID | Owner boundary | Master anchors | LC anchors | External responsibility | Core interface | Minimum acceptance scenario |
|---|---|---|---|---|---|---|
| XO-30 | Manufacturing | OVL-063, OVL-064 | LC-018, LC-019, LC-024 | Production orders, output, scrap and work-in-progress facts; Costing owns allocation policy and Accounting recognition. | Bind production event, quantities, allocation evidence and complete declared effects; do not calculate production schedules. | Reject missing scrap allocation or stale production version; no output fact alone creates a journal. |
| XO-31 | Procurement and Purchases | OVL-004, OVL-046 | LC-010, LC-021, LC-024 | Procurement owns sourcing; Purchases owns acquisition orders; Contracts owns agreements; Inventory owns receipt and Payables obligations. | Bind order/receipt/obligation versions and recognised effects; do not infer liability from an order alone. | Duplicate receipt retry cannot duplicate liability; partial delivery cannot silently settle entire order. |
| XO-32 | Transport and Logistics | OVL-005, OVL-046 | LC-010, LC-019, LC-024 | Transport owns carriage, fleet and trips; Logistics owns shipments and distribution. | Bind trip or shipment identity and recognised charge evidence; no routing or consignment state machine. | Trip completion without recognised charge evidence cannot fabricate revenue; repeated shipment event is idempotent. |
| XO-33 | Maintenance | OVL-005, OVL-006 | LC-019, LC-021, LC-034 | Maintenance owns condition and work orders; Assets owns asset register; Accounting decides expense or capitalisation. | Bind work-order and asset evidence and recognised effects. | Completed repair does not automatically capitalise expenditure; stale asset version is rejected where protected. |
| XO-34 | Catalogue and Sales | OVL-032 | LC-003, LC-004, LC-019 | Catalogue owns offers and promotions; Sales owns negotiated prices; Costing owns feasibility. | Validate exact declared financial effects and policy references, not price selection. | Expired offer or unsupported price is rejected by external owner; rounding residual cannot disappear from committed effects. |
| XO-35 | Invoicing | OVL-032, OVL-040, OVL-041 | LC-010, LC-018, LC-024 | Invoicing applies approved price and discount terms and owns document lifecycle; Accounting recognises receivables and adjustments. | Bind document revision, exact totals, tax evidence and complete effects. | Invoice revision cannot rewrite committed history; repeated issuance cannot duplicate recognised receivable. |
| XO-36 | Payments and POS | OVL-043, OVL-208 | LC-022, LC-023, LC-024 | Record external payment evidence and till facts only; Application coordinates relevant domains. No custody or transfer execution. | Validate scoped settlement effects and durable receipt evidence; external payment reference is not a ledger receipt. | Caller-supplied synced flag cannot establish commitment; lost response resolves original operation before retry. |
| XO-37 | Contracts | OVL-033, OVL-070 | LC-019, LC-021, LC-034 | Common supplies typed primitives; Contracts owns agreement lifecycle; Accounting determines recognition. | Bind agreement version and applicable financial policy; no contract lifecycle or lease measurement engine. | Amended terms cannot change historical journal meaning; missing applicable agreement evidence fails closed. |
| XO-38 | Environmental | OVL-039 | LC-016, LC-019, LC-043 | Environmental owns operational emissions and resource facts; Assets and Liabilities own respective recognised items; Accounting recognises effects. | Bind measurement provenance and monetary recognition evidence; physical quantities are not money. | Emissions quantity cannot be summed with currency or treated as a recognised liability without policy evidence. |
| XO-39 | Compliance | OVL-019, OVL-020 | LC-019, LC-020, LC-041 | Compliance owns obligations and assessments; Audit owns independent assurance; Risk owns risk register. | Consume applicable authoritative policy evidence, not compliance scoring or certification. | Empty assessment cannot certify compliance; absent required evidence cannot yield verified posting. |
| XO-40 | Risk | OVL-019, OVL-062, OVL-077 | LC-019, LC-034, LC-043 | Risk owns methodology, exposures and scenario assessment; Accounting owns recognised impairment; Calculations supplies algorithms. | Bind approved measurement evidence and exact effects; no risk score engine. | Forecast loss cannot silently become posted impairment; historical scenario version remains traceable. |
| XO-41 | Analytics | OVL-084, OVL-085, OVL-073 | LC-008, LC-043, LC-044 | Analytics owns analytical models; Ledger-services supplies committed read evidence; Reporting presents results. | Expose verification contracts, not ratios, ageing or forecasting engines. | Analytical estimate cannot mutate balances or override failed double-entry validation. |
| XO-42 | Workflow and Automation | OVL-030, OVL-178 | LC-012, LC-013, LC-022, LC-024 | Workflow owns approvals and compensation processes; Automation triggers; Runtime executes; Application orchestrates. | Validate new correction effects and operation identity; workflow status is not commitment evidence. | Simulated compensation cannot mark financial reversal complete; retry must resolve durable outcome. |
| XO-43 | Trade | OVL-046, OVL-047 | LC-016, LC-019, LC-024 | Trade owns customs, origin and import/export evidence; order and shipment authorities remain external; Finance owns instruments. | Bind recognised duty, currency and instrument evidence where applicable. | Customs clearance alone cannot create settlement; missing currency provenance fails applicable validation. |

Evidence status: specified, not executed. See main design section 88.28 for controlling integration evidence requirements.


## Common specialist safety boundaries

- XO-44 (Currency): Redenomination with reused code must not merge historical balances; absent approved rate refuses recognition.
- XO-45 (Financial instruments): A changed instrument category alone cannot establish valid recognition; missing terms refuse verified status.
- XO-46 (Units): Mass and volume cannot be added without evidenced conversion; allocation residual remains explicit.
- XO-47 (Commodities): Same product label with different commodity grade cannot silently replace committed evidence.
- XO-48 (Jurisdiction): Changed jurisdiction registry does not rewrite historical tax recognition.
- XO-49 (Calendar): Invalid civil date refused; holiday revision cannot change historical effective date.
- XO-50 (Classification): Renamed classification label cannot change committed account identity.
- XO-51 (Standards): Unknown edition cannot be reported as verified; historical edition remains resolvable.
- XO-52 (Market data): Revised market quote cannot silently replace committed valuation evidence.
- XO-53 (Valuation): Missing price cannot become zero or fabricated gain; valuation approximation explicitly disclosed.
- XO-54 (Financial mathematics): Nonterminating division requires explicit precision policy; residual reconciles.
- XO-55 (Actuarial): Missing mortality assumption is not zero; changed assumptions require new recognition evidence.
- XO-56 (Economic events): Duplicate event delivery cannot duplicate journal effects; event occurrence alone is not a receipt.
- XO-57 (Contracts primitives): Amendment cannot mutate original commitment; stale protected revision refuses commit.
- XO-58 (Statistics): Invalid scenario weights or missing probability cannot be silently accepted as verified recognition.
- XO-59 (Internationalisation): Locale switch changes display only; ambiguous decimal input requires explicit parsing before validation.

See LEDGER-DESIGN.md section 88.29. Proposed design obligations; no executed evidence.


## Platform interface qualification (XO-60–XO-76)

See `LEDGER-DESIGN.md` section 88.30 for controlling ownership and master anchors. These are unexecuted design obligations.

- **XO-60 — access-control:** Bind scoped decision and protected version; never evaluate roles independently. Acceptance: Revoked grant between preparation and commitment refuses stale plan. Invariants: LC-010, LC-021, LC-041.
- **XO-61 — admin:** Require ordinary financial validation for any financial effect; no privileged bypass. Acceptance: Administrator cannot rewrite committed journal or manufacture receipt. Invariants: LC-012, LC-023, LC-041.
- **XO-62 — alerts:** Expose typed integrity failure only; no alert policy engine. Acceptance: Alert acknowledgement cannot clear failed financial verification. Invariants: LC-019, LC-037, LC-043.
- **XO-63 — books:** Bind book identity, policy revision and authority scope. Acceptance: Book closure or configuration change cannot silently invalidate historical commitments. Invariants: LC-010, LC-021, LC-034.
- **XO-64 — cache:** Require authoritative evidence for posting; cached views are not financial truth. Acceptance: Stale cached balance cannot authorize conflicting commitment. Invariants: LC-021, LC-043.
- **XO-65 — capabilities:** Consume externally enforced capability evidence where required; no catalogue. Acceptance: Enabled capability cannot bypass financial invariant failure. Invariants: LC-019, LC-041.
- **XO-66 — documents:** Bind immutable evidence digest and version; no document parser. Acceptance: Replacing an invoice attachment cannot alter committed evidence digest. Invariants: LC-026, LC-034.
- **XO-67 — events:** Bind operation identity and complete effects; no broker. Acceptance: Repeated delivery produces one durable financial outcome; acknowledgement alone proves nothing. Invariants: LC-022, LC-023, LC-024.
- **XO-68 — identity:** Consume verified actor and device references, never client assertions as proof. Acceptance: Forged device claim cannot satisfy required evidence. Invariants: LC-010, LC-041.
- **XO-69 — integrations:** Require validated intent and authoritative context; no connector execution. Acceptance: Repeated external import with changed payload is conflicting reuse. Invariants: LC-022, LC-043.
- **XO-70 — intelligence:** Treat recommendations as uncommitted inputs; no recognition or scoring engine. Acceptance: Suggested account or amount cannot bypass missing account evidence. Invariants: LC-011, LC-019, LC-043.
- **XO-71 — monetization:** No subscription logic; preserve committed history and financial integrity. Acceptance: Entitlement change cannot mutate journal or fabricate financial receipt. Invariants: LC-012, LC-023, LC-041.
- **XO-72 — notifications:** Expose sanitized outcome references only; no delivery implementation. Acceptance: Failed notification after commit cannot cause duplicate posting. Invariants: LC-022, LC-037.
- **XO-73 — offline-sync:** Validate causal, authority and finality evidence; no sync engine. Acceptance: Partitioned shared writer cannot claim finality without authority evidence. Invariants: LC-031, LC-032, LC-042, LC-045.
- **XO-74 — reference-data:** Bind authoritative reference identity and version; no duplicate registry. Acceptance: Updated reference value cannot rewrite historical monetary meaning. Invariants: LC-016, LC-034.
- **XO-75 — tenancy:** Bind book and organization scope and protected authority revision. Acceptance: Cross-tenant replay refuses even with otherwise balanced journal. Invariants: LC-010, LC-021, LC-041.
- **XO-76 — webhooks:** Accept only validated financial intents through application; no webhook listener. Acceptance: Replayed webhook cannot duplicate committed effects. Invariants: LC-022, LC-023, LC-041.


## Calculations interface qualification (XO-77–XO-92)


The following proposed contracts refine XO-02 and the Common specialist boundaries. The wildcard is a shared contract, not a seventeenth package or a physical path. Exact design filenames remain discovery-required in the master. Accounting owns recognition and policy selection; Calculations owns reusable methods; Common owns primitives; ledger-core owns financial integrity; Database owns atomic execution. No new dependency is authorized.

| ID | Calculations index key | Master anchors | LC anchors | External responsibility | Core interface | Minimum acceptance scenario |
|---|---|---|---|---|---|---|
| XO-77 | `calculations/*` | OVL-058, OVL-069, OVL-204, OVL-210 | LC-002, LC-003, LC-044, LC-048 | Shared deterministic calculation contracts, explicit precision and dependency boundaries | Bind method version, input provenance and exact effects; no duplicate algorithms | Different partition orders produce equivalent exact effects; unsupported precision refuses. |
| XO-78 | `calculations/advisory` | OVL-075 | LC-019, LC-043 | Scenario and advisory calculations | Treat recommendations as non-authoritative until recognized and validated | A forecast cannot create a journal or receipt. |
| XO-79 | `calculations/assurance` | OVL-076 | LC-020, LC-029, LC-050 | Reusable assurance calculations and sampling methods | Verify actual financial evidence; sampling cannot establish complete history | A sample with omitted entries cannot yield complete verification. |
| XO-80 | `calculations/capital_valuation` | OVL-048, OVL-049, OVL-116 | LC-003, LC-004, LC-019 | Discounted cash flows and capital valuation methods | Bind approved valuation evidence and exact recognized amounts | Missing discount assumption refuses recognition rather than defaulting to zero. |
| XO-81 | `calculations/cost_accounting` | OVL-063, OVL-064 | LC-001, LC-018 | Cost allocation and costing calculations | Check exact allocation conservation and complete effects | Allocation residual must be explicitly assigned under policy; missing residual refuses. |
| XO-82 | `calculations/equity_payroll` | OVL-018, OVL-060 | LC-001, LC-022, LC-024 | Equity compensation and payroll calculations | Validate complete remuneration effects and operation identity | Retry of payroll settlement produces one durable outcome. |
| XO-83 | `calculations/group_accounting` | OVL-018, OVL-059, OVL-060, OVL-065, OVL-148 | LC-010, LC-017, LC-024 | Consolidation and elimination calculations | Validate scoped effects without merging unrelated books or currencies | Cross-book elimination cannot bypass authority or currency evidence. |
| XO-84 | `calculations/ifrs` | OVL-070, OVL-071, OVL-072, OVL-149, OVL-150, OVL-151, OVL-152, OVL-153 | LC-019, LC-034 | Reusable standards-specific measurement algorithms | Bind applicable approved policy and method edition; no recognition engine | New standards edition cannot silently reinterpret historical commitment. |
| XO-85 | `calculations/market_risk` | OVL-050, OVL-051, OVL-077 | LC-003, LC-019, LC-043 | Risk exposure and sensitivity calculations | Distinguish estimates from recognized financial effects | Stress loss alone cannot become committed impairment. |
| XO-86 | `calculations/performance_measures` | OVL-066, OVL-079, OVL-080 | LC-019, LC-043 | Book-defined performance measure calculations | Consume committed facts; no financial threshold policy or posting authority | Measure change cannot mutate historical journals. |
| XO-87 | `calculations/ratios_statements` | OVL-059, OVL-071, OVL-072, OVL-073, OVL-075 | LC-017, LC-020, LC-043 | Ratio and statement calculation primitives | Require scoped complete financial evidence; no reporting engine | Zero denominator produces explicit undefined result, not fabricated zero. |
| XO-88 | `calculations/reporting` | OVL-074 | LC-029, LC-034, LC-043 | Reusable report calculations | Expose committed evidence with effective and recording cutoffs | Arbitrary report window cannot require artificial period closure. |
| XO-89 | `calculations/tax` | OVL-061, OVL-062 | LC-004, LC-019, LC-034 | Tax calculation methods | Bind jurisdiction, applicable rate version and exact effects | Historical tax recalculation uses original applicable evidence. |
| XO-90 | `calculations/tax_reporting` | OVL-061, OVL-062, OVL-074, OVL-078, OVL-154 | LC-017, LC-020, LC-043 | Tax reporting aggregation and reconciliation methods | Validate recognized effects, not statutory filing conclusions | Incomplete tax evidence cannot be represented as complete verified totals. |
| XO-91 | `calculations/treasury_fx` | OVL-050, OVL-065 | LC-016, LC-017, LC-018 | Treasury and foreign exchange calculations | Bind approved rate evidence and exact functional currency effects | Missing rate refuses conversion; market observation cannot silently replace approved rate. |
| XO-92 | `calculations/variance` | OVL-063 | LC-018, LC-043 | Variance decomposition calculations | Verify conservation only for recognized effects; no variance posting policy | Unexplained residual cannot disappear from recognized allocation. |

All monetary outputs use Common Money, exact decimal or exact rational intermediates with explicit quantisation; approximation methods declare precision, error and version. No authoritative floating-point money, implicit rounding, default zero for missing evidence, or fixed internal scale. The existing versioned six-decimal interchange contract remains unchanged. Actuarial methods remain within approved Common/Calculations ownership; no separate Calculations package is inferred. Tests must record method version, input evidence, scope, exact effects and outcome; read-only calculations must demonstrate no financial mutation, while posting scenarios require durable receipt or explicit non-commit evidence. Independent verification may reproduce results without becoming a competing production authority.



## Operational infrastructure and composition — XO-93 through XO-111

| ID | Master index key | Master anchors | LC anchors | External responsibility | Core interface | Minimum acceptance scenario |
|---|---|---|---|---|---|---|
| XO-93 | `adapters` | OVL-036, OVL-083, OVL-089, OVL-090, OVL-091, OVL-097, OVL-104 | LC-039, LC-043, LC-048 | Adapter-wide translation and capability boundaries | Accept typed evidence only; no alternate writer or financial predicate | Attempt raw adapter posting; reject before durable effects. |
| XO-94 | `adapters/database` | OVL-110, OVL-111, OVL-113, OVL-119, OVL-121, OVL-122, OVL-123, OVL-124, OVL-125, OVL-126, OVL-127, OVL-130, OVL-131, OVL-139, OVL-142, OVL-143, OVL-147, OVL-156, OVL-158, OVL-162, OVL-163, OVL-164, OVL-165, OVL-166, OVL-167, OVL-168, OVL-169, OVL-174, OVL-183, OVL-184, OVL-186, OVL-188, OVL-189, OVL-190, OVL-191, OVL-192, OVL-195, OVL-196, OVL-197, OVL-198, OVL-199, OVL-207, OVL-211, OVL-212, OVL-214, OVL-215, OVL-216, OVL-217, OVL-218, OVL-219, OVL-220, OVL-221, OVL-222, OVL-223, OVL-224, OVL-225, OVL-226, OVL-227, OVL-228, OVL-229, OVL-230, OVL-231, OVL-232, OVL-233, OVL-234, OVL-235, OVL-236, OVL-237, OVL-238, OVL-239, OVL-240, OVL-241, OVL-242, OVL-243, OVL-244, OVL-245, OVL-246, OVL-247, OVL-248, OVL-249, OVL-250, OVL-251, OVL-253, OVL-254, OVL-256, OVL-258, OVL-259, OVL-260, OVL-261, OVL-262, OVL-265, OVL-267, OVL-268, OVL-269, OVL-272, OVL-273, OVL-274, OVL-275, OVL-276, OVL-277, OVL-278, OVL-279, OVL-280, OVL-281, OVL-282, OVL-283, OVL-284, OVL-285, OVL-286, OVL-287, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-293, OVL-296, OVL-297, OVL-298, OVL-299, OVL-300 | LC-021, LC-022, LC-023, LC-024, LC-032 | Atomic persistence, isolation, fencing and durable outcomes | Supply deterministic plan and verify receipt binding; database rechecks protected dependencies atomically | Crash after commit before response; retry resolves same receipt and one effect set. |
| XO-95 | `adapters/gateway` | OVL-114, OVL-128, OVL-132, OVL-140, OVL-142, OVL-158, OVL-159, OVL-189, OVL-190, OVL-207, OVL-209, OVL-270, OVL-271 | LC-010, LC-041, LC-043 | Trusted ingress, routing and authenticated context propagation | Consume authoritative scoped context via application; never trust caller headers | Spoof book and user headers; no cross-book commitment. |
| XO-96 | `adapters/wire` | OVL-122, OVL-129, OVL-130, OVL-144, OVL-158, OVL-160, OVL-173, OVL-184, OVL-204, OVL-207 | LC-003, LC-033, LC-044, LC-049 | Versioned decimal-string and evidence serialization | Bind canonical financial bytes independently of transport representation | Round-trip historical decimal and reject unsupported precision without truncation. |
| XO-97 | `application` | OVL-043, OVL-083, OVL-087, OVL-094, OVL-097, OVL-103, OVL-105, OVL-110, OVL-115, OVL-116, OVL-117, OVL-118, OVL-119, OVL-121, OVL-123, OVL-124, OVL-129, OVL-130, OVL-140, OVL-141, OVL-147, OVL-158, OVL-159, OVL-160, OVL-163, OVL-164, OVL-165, OVL-166, OVL-167, OVL-169, OVL-170, OVL-172, OVL-173, OVL-177, OVL-178, OVL-180, OVL-181, OVL-182, OVL-186, OVL-190, OVL-191, OVL-195, OVL-201, OVL-205, OVL-207, OVL-209, OVL-211, OVL-214, OVL-215, OVL-216, OVL-217, OVL-218, OVL-220, OVL-223, OVL-224, OVL-225, OVL-226, OVL-229, OVL-230, OVL-231, OVL-233, OVL-236, OVL-238, OVL-240, OVL-241, OVL-242, OVL-243, OVL-244, OVL-246, OVL-247, OVL-248, OVL-249, OVL-250, OVL-251, OVL-252, OVL-253, OVL-256, OVL-257, OVL-260, OVL-264, OVL-267, OVL-268, OVL-270, OVL-271, OVL-272, OVL-273, OVL-274, OVL-276, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-293, OVL-294, OVL-295, OVL-298, OVL-300 | LC-019, LC-020, LC-021, LC-024, LC-043 | Orchestrate business facts, authorization, validation and persistence | Return validated plan or typed rejection; no domain orchestration in core | Change protected policy after preparation; stale plan cannot commit. |
| XO-98 | `application/automation-hands` | OVL-111, OVL-117, OVL-118, OVL-119, OVL-120, OVL-121, OVL-137, OVL-202, OVL-250, OVL-251, OVL-252, OVL-253, OVL-254 | LC-022, LC-024, LC-043 | Execute approved scheduled business actions and retry orchestration | Validate each recognized effect set with stable operation identity | Redeliver scheduled action after lost response; no duplicate posting. |
| XO-99 | `apps/api-server` | OVL-108, OVL-109, OVL-110, OVL-113, OVL-125, OVL-128, OVL-131, OVL-138, OVL-160, OVL-163, OVL-170, OVL-173, OVL-189, OVL-207, OVL-248, OVL-270, OVL-271, OVL-272, OVL-294, OVL-295, OVL-296, OVL-297, OVL-298, OVL-299, OVL-300 | LC-010, LC-022, LC-041 | Compose authenticated API and enforce scope and request contracts | Use application commitment path; no handler-local financial validation | Submit identical operation through route alias; one durable outcome. |
| XO-100 | `apps/local-runtime` | OVL-108, OVL-109, OVL-113, OVL-114, OVL-125, OVL-128, OVL-170 | LC-045, LC-046, LC-031 | Compose offline device execution and local storage | Validate offline evidence and distinguish standalone authority from provisional shared effects | Disconnect network; standalone authorized posting works, shared unauthorized finality fails. |
| XO-101 | `apps/sync-server` | OVL-108, OVL-109, OVL-113, OVL-114, OVL-125, OVL-128, OVL-131, OVL-138, OVL-170 | LC-031, LC-032, LC-025 | Compose replication transport and conflict orchestration | Verify causal and authority evidence without implementing replication | Deliver divergent histories; no silent overwrite or false finality. |
| XO-102 | `apps/worker` | OVL-108, OVL-111, OVL-112, OVL-113, OVL-125, OVL-131, OVL-137, OVL-202 | LC-022, LC-024, LC-036 | Execute queued work with retry and resource controls | Use canonical plan and operation identity; cancellation is not rollback evidence | Terminate worker during commitment; resolve durable outcome before retry. |
| XO-103 | `infrastructure` | OVL-036 | LC-039, LC-043, LC-048 | Deployment-wide operational composition | No deployment-specific financial semantics or dependencies | Change deployment topology; canonical validation result unchanged. |
| XO-104 | `infrastructure/compose` | OVL-131, OVL-133, OVL-134, OVL-136, OVL-138, OVL-139, OVL-198, OVL-206 | LC-023, LC-030, LC-032 | Local multi-service deployment and persistent volume configuration | Require durable evidence and verified recovery regardless of topology | Restart database and application containers; committed receipt and history remain verifiable. |
| XO-105 | `infrastructure/docker` | OVL-136, OVL-138 | LC-038, LC-044, LC-048 | Reproducible container packaging and isolation | No container-specific financial policy or unsafe bypass | Run same versioned vector on native and container hosts; identical canonical result. |
| XO-106 | `infrastructure/kubernetes` | OVL-131, OVL-132, OVL-133, OVL-136, OVL-137, OVL-138, OVL-139, OVL-198, OVL-206 | LC-021, LC-023, LC-032 | Orchestration, rollout, failover and workload fencing | Require current authority and protected state at commitment | Fail over while old writer remains alive; stale epoch cannot commit. |
| XO-107 | `infrastructure/monitoring` | OVL-133, OVL-134, OVL-135, OVL-137, OVL-138 | LC-023, LC-037, LC-050 | Operational telemetry and incident signals | Emit bounded redacted diagnostics; health metrics are not financial proof | Inject failed commitment and healthy service probe; no success receipt or financial readiness claim. |
| XO-108 | `infrastructure/security` | OVL-132, OVL-136, OVL-139, OVL-145, OVL-146, OVL-199, OVL-286 | LC-027, LC-028, LC-037, LC-041 | Deployment secrets, network isolation and trust configuration | Consume versioned trust evidence; no key custody or network policy engine | Rotate trust configuration; unsupported downgrade or untrusted anchor cannot verify. |
| XO-109 | `runtime` | OVL-030, OVL-036, OVL-037, OVL-045, OVL-053, OVL-097, OVL-098, OVL-099, OVL-101, OVL-108, OVL-109, OVL-110, OVL-111, OVL-112, OVL-113, OVL-114, OVL-115, OVL-117, OVL-118, OVL-120, OVL-125, OVL-133, OVL-134, OVL-135, OVL-137, OVL-142, OVL-146, OVL-155, OVL-161, OVL-165, OVL-167, OVL-169, OVL-170, OVL-198, OVL-201, OVL-202, OVL-205, OVL-206, OVL-221, OVL-231, OVL-246, OVL-251, OVL-261, OVL-271, OVL-283, OVL-284, OVL-285, OVL-287, OVL-293, OVL-297, OVL-298, OVL-299, OVL-300 | LC-021, LC-036, LC-044, LC-045 | Scheduling, cancellation, concurrency and execution budgets | Pure deterministic validation with cumulative budget and typed incomplete outcome | Vary worker count and chunk size; same result or explicit resource exhaustion, never partial success. |
| XO-110 | `workflows` | OVL-162, OVL-168, OVL-204 | LC-038, LC-048, LC-050 | CI build, test and release gates | Publish reproducible conformance evidence; no readiness by workflow presence | Fail a required invariant test; release qualification remains blocked. |
| XO-111 | `xtask` | OVL-155, OVL-156, OVL-157, OVL-158, OVL-159, OVL-160, OVL-161, OVL-162, OVL-164, OVL-168, OVL-170, OVL-171, OVL-173, OVL-174, OVL-175, OVL-176, OVL-179, OVL-192, OVL-193, OVL-197, OVL-204, OVL-205, OVL-206, OVL-207, OVL-210 | LC-008, LC-039, LC-040, LC-048 | Dependency and architectural enforcement tooling | Keep one financial predicate authority and approved dependency graph | Introduce prohibited domain or database dependency in core; architecture gate fails. |

All anchors are inherited from the master reverse index, not individually adjudicated interface links. The adapters and infrastructure umbrella entries are shared architectural boundaries, not additional packages. Existing XO contracts remain binding; these refinements do not authorize new dependencies. Each scenario requires initial state, protected versions, observed outcome, resulting state and durable evidence or explicit unresolved status. No test has been executed.


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-11:** Identity, access and protective policy decisions are external authoritative evidence. Core binds evidence to operation and scope; it does not infer permission from balanced entries. Acceptance: Valid balanced journal with mismatched scope or stale authorization refuses commitment eligibility.
- **SC-12:** Independent verification is not a competing production writer. Design traceability and proposed scenarios are not executable evidence or D4 qualification. Acceptance: Missing backend fault-injection results block D4 even if every design identifier is mapped.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-16 — Dependency direction:** Core cannot import Services, Database, domains, Platform or Application, directly or through transitive dependencies. Services database exception does not propagate to Core. Proposed Common specialists require classification approval. Acceptance: Reject a resolved Core dependency graph that reaches Database through an intermediate helper or enabled feature. (Main design: 44; 84–85; ADR-002/003/009.)
- **SC-22 — Trust boundary:** External identity and policy decisions are evidence bound to actor, operation, scope and applicable revision. Core does not implement policy evaluation; Application and persistence enforce authoritative context and commit-time conditions. Acceptance: A valid decision for another operation or obsolete authority revision cannot authorize this plan. (Main design: 28; 42.4; 77.)
- **SC-26 — Diagnostics boundary:** Core returns safe structured diagnostic values and stable semantic categories; external monitoring owns collection and alerts. Detailed evidence disclosure requires external authorization; no raw confidential journal in public errors. Acceptance: Trigger cross-scope validation failure and inspect public error and telemetry for leaked financial data. (Main design: 36; 28; 42.)


## Physical responsibility uniqueness — section 88.41

- **SC-36:** `verification/recovery_verifier.rs` / `recovery_contracts/activation_verification.rs`. Retain portable recovery composition distinct from activation gate, as in 88.18; reuse all canonical predicates. Acceptance (pending): Portable verification succeeds for requested coverage but activation is refused when authority evidence is absent.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-42:** `src/accounting_constraints/verification.rs` / `src/accounting_constraints/evaluation.rs`. Retain reporting boundary only if it adds evidence coverage distinct from evaluation; evaluation owns predicate composition and unknown constraint refusal. Acceptance (pending): An unsupported recognition constraint cannot be reported verified.


## Portable, recovery and integrity ownership — section 88.43

- **SC-57:** `src/reconciliation_contracts/balance_evidence.rs` / `src/balance_integrity/verification.rs`. Retain conditional. Reconciliation binds external observation and cutoff to verified ledger balance; canonical balance verification owns arithmetic. Acceptance (pending): Equal balances at different cutoffs cannot establish reconciliation.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

Gate completion requires its recorded evidence; no documentary coverage establishes production safety. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


## G0/G1 prerequisite qualification (main design 88.47)

Apply the canonical prerequisite register to this specification. Common owns exact monetary primitives; ledger vocabulary binds scope, currency, version and evidence without a competing representation. Resource budgets are cumulative; diagnostics cannot determine financial success. Historical currency and effective/recorded time must remain distinct. Verify this document’s applicable predicates against their existing acceptance obligations before dependent gates qualify. The register is a proposed semantic dependency subset, not a verified import graph. No new path or public export is approved by this update.


## G2 financial predicate prerequisites (main design 88.48)

Apply the G2 register to the applicable obligations in this document. Reuse exact Common monetary primitives and canonical scope, double-entry and conservation predicates. Corrections preserve original history and full reversal uniqueness; partial reversal remains unapproved. Period evidence is revision-bound and atomic enforcement belongs to persistence, not pure validation. Unsupported policy evidence must not be represented as verified. Qualification requires negative cases for mismatched scope, amounts, multiplicity and stale revisions. The proposed semantic prerequisites do not establish actual imports or executable conformance.


## G3 canonical evidence prerequisites (main design 88.49)

Apply the G3 register to applicable obligations in this document. Preserve versioned canonical bytes and exact decimal amounts; bind cryptographic evidence to scope, lineage and algorithm version. Trusted checkpoints require independently established trust; inclusion does not establish completeness. Security evidence must bind the actor, operation, policy revision and freshness without duplicating external authorization or key custody. Reject unsupported algorithms, substituted evidence and incomplete verification. Conditional privacy proof providers require approved capabilities. Proposed prerequisites do not establish executable conformance.


## G4 posting and atomic commitment prerequisites (main design 88.50)

Apply the G4 register to applicable obligations in this document. Pure validation and commitment planning must not claim persistence. Bind exact effects, scope, operation identity, payload and expected revisions to the plan; Database must enforce atomic preconditions and return durable evidence. Reject partial effects, stale revisions, conflicting reuse and fabricated receipts. Resolve uncertain outcomes before retry. Preserve exact decimal amounts and immutable history. Proposed prerequisites do not establish executable conformance.


## G5 distributed processing and recovery prerequisites (main design 88.51)

Apply the G5 register to applicable obligations in this document. Bind evidence to ledger lineage, scope, operation, authority and historical version. Provisional effects and partial cross-ledger outcomes are not final commitments. Reject stale fencing, incomplete replication, lossy conversion and unsupported versions. Reconciliation does not post; recovery must preserve acknowledged effects and verify replay equivalence before activation. General recovery verification remains distinct from activation. External components execute replication, persistence and restoration. Proposed prerequisites do not establish executable conformance.


## G6/G7 verification and public integration prerequisites (main design 88.52)

Apply the canonical prerequisite register to applicable obligations in this document. Full and incremental results must agree on exact financial effects, coverage and canonical evidence; vary partitions and chunk boundaries, invalidate stale context and preserve cumulative budgets. Independent verification requires independently trusted inputs and explicit completeness and assurance. Legacy facades delegate to canonical predicates and cannot authorize lossy posting. Public export and consumer migration qualification remain pending; no new public API is approved by this register.


## Qualification artifact alignment (88.53)

Do not promote design coverage to a safety claim. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Assurance claims require actual evidence; no public assurance escalation. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Assurance derives from evidence and coverage, not caller labels. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

No readiness claim without migration and cutover evidence. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Do not infer readiness from inventory completeness. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Do not infer D4 from schedule completion. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 16 distinct explicit Rust/JSON path references: 16 canonical and 0 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes safety case and unresolved hazards to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
