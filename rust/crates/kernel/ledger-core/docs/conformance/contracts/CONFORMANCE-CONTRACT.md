# Vimbai Ledger Core — Conformance Contract

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

What any implementation of the ledger's rules must agree on, so a second implementation (another platform, an auditor's tool) can be
checked against this one. Requirements: sections 34, 38 and 66 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md).

### Shared vectors

`test_vectors/canonicalisation/format-one-journal.json` holds entries with the exact bytes' digests they must produce. Every vector
has: the format, the facts, the expected stamp, and the predecessor. An implementation conforms when it reproduces every stamp exactly.
The vectors were produced by an encoder written separately from this crate, from the [commitment protocol](../../specifications/protocols/COMMITMENT-PROTOCOL.md)
alone, and the crate reproduces them (`tests/golden_vectors.rs`).

### Expected outcomes

For validation, an implementation conforms when it gives the same outcome, accepted or the same refusal kind, as this crate on every
case in `src/tests.rs` and `rust/tests/financial-integrity`. Refusal kinds are the `LedgerError` codes (`ledger.unbalanced` and so on);
messages may differ.

### Independent oracle rules

An expected outcome is never produced by running this crate and saving what it said. It comes from the protocol text, a hand
calculation or an independent implementation. Historical bytes are kept, never regenerated.

### Determinism

The same facts give the same bytes and outcome on every platform and run (LC-044). Map and set order never reaches the bytes: fields
are numbered and dimensions sorted by key.

### No competing validator

A conforming implementation is a checker, not a second authority: only the kernel's door decides what is posted (LC-008, LC-043).

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 34, 38, 66; latest alias dispositions control physical paths.

## Purpose and scope

Define shared exact vectors, expected outcomes, independent oracle rules and deterministic equivalence; no competing production validator.

## Specific contract and counterexample

Conformance vectors declare profile, exact decimal inputs, context, expected typed outcome and evidence scope. Compare semantic results across supported implementations; independent test oracles may use separately reviewed mathematics but cannot become production authority. Include balanced, unbalanced, repeated reversal, conflicting retry, stale predecessor and incomplete history cases.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 34. Independent verification

A verifier shall operate independently of API server, database connections and network. It consumes supplied evidence and reports each guarantee separately. Internal chain consistency is not proof of authenticity, completeness, authorisation or durability. A trusted checkpoint must come from an independently established authority, not merely from the history being checked.

| File under verification/ | Exclusive contract |
|---|---|
| mod.rs | Export verification interfaces. |
| request.rs | Specify scope, coverage, requested guarantees and evidence. |
| report.rs | Report verified, failed, incomplete or unsupported guarantees individually. |
| completeness.rs | Compare supplied coverage with declared trusted coverage. |
| assurance.rs | Distinguish structural, financial, cryptographic and externally evidenced assurance. |
| invariant_verifier.rs | Invoke canonical invariant catalogue. |
| journal_verifier.rs | Invoke journal validation under historical context. |
| transaction_verifier.rs | Invoke transaction and receipt contracts. |
| reversal_verifier.rs | Invoke exact correction predicates. |
| balance_verifier.rs | Invoke balance integrity predicates. |
| temporal_verifier.rs | Invoke temporal contracts. |
| chain_verifier.rs | Invoke versioned integrity chain checks. |
| checkpoint_verifier.rs | Invoke trusted checkpoint checks. |
| proof_verifier.rs | Invoke approved proof verification contracts. |
| snapshot_verifier.rs | Invoke persistence snapshot checks. |
| recovery_verifier.rs | Invoke recovery contracts. |
| migration_verifier.rs | Invoke compatibility verification. |
| scope_verifier.rs | Invoke canonical scope predicates. |
| evidence_bundle_verifier.rs | Compose requested checks without creating a competing verification engine. |

Acceptance: valid history, tampered record, replaced chain, truncated history, missing trusted anchor, unsupported proof, incomplete authority evidence and receipt mismatch must produce distinct results. A verifier must not certify unobserved persistence behaviour. Ledger Services orchestrates reads and persists verification findings under ADR-009; Audit consumes evidence without owning posting validation.

**Original requirement preservation review (34).** Independent verification means independence from the executing server and its assertions, not a second production posting authority. Verify individual guarantees against independently supplied trust anchors; missing evidence remains incomplete. External reference implementations may serve as test oracles but never as competing production authorities.

## 38. Testing architecture

The following existing proposed test inventory is retained. Each file is an executable integration test target or shared test support module, not an alternative production implementation. All financial fixtures use exact decimal strings and the Common Money constructor; no floating-point fixtures enter authoritative paths. Test failures must identify invariant, contract version and reproducible seed without disclosing customer data.

| Test file under `tests/` | Required coverage |
|---|---|
| foundation.rs | Typed identifiers, scope, version dispatch, evidence completeness and structured errors. |
| exact_money.rs | Arbitrary supported scale and magnitude, strict parsing, exact equality, rejected precision loss and no default zero. |
| double_entry.rs | Positive single-sided lines, minimum structure, exact totals, invalid references and imbalance. |
| compound_journals.rs | Multiple debit and credit lines, permutation semantics, conservation and indivisible effects. |
| journal_integrity.rs | Immutable payload, unique line identity, provenance and lifecycle bindings. |
| posting_contracts.rs | Intent-to-effect binding, stale preconditions, rejection and durable receipt distinction. |
| transaction_identity.rs | Scope-bound operation identity, canonical fingerprint and atomic group completeness. |
| idempotency.rs | Equivalent retry, conflicting reuse, existing outcome and uncertain outcome resolution contract. |
| currency_integrity.rs | Historical/current/future currency identifiers, denomination versions, functional currency and explicit conversion evidence. |
| allocation_conservation.rs | Exact residual assignment, split conservation and refusal of implicit rounding. |
| dimensions.rs | Versioned dimension references, scope, extensibility and canonical order. |
| accounting_constraints.rs | Applicable policy evidence, unsupported policy refusal and account-purpose bindings. |
| period_constraints.rs | Open/closed/adjustment periods, backdating and concurrent closure preconditions. |
| balance_integrity.rs | Exact signed movements, opening/closing conservation and derived projection discrepancies. |
| exact_reversals.rs | Exact multiset matching including duplicate lines, currency, dimensions, scope and original identity. |
| adjustments.rs | Append-only correction, reclassification conservation and restatement linkage. |
| canonicalisation.rs | Versioned bytes, type boundaries, optional fields, exact decimals and deterministic ordering. |
| hash_chains.rs | Historical vectors, genesis, predecessor continuity, duplicates, forks and altered records. |
| merkle_proofs.rs | Inclusion and consistency, malformed proofs and unsupported algorithms, conditional on approved format. |
| checkpoints.rs | Trusted reference binding, sequence/scope mismatch and untrusted checkpoint refusal. |
| temporal_integrity.rs | Effective versus recorded time, corrections and historical policy binding. |
| concurrency_contracts.rs | Expected state, read dependencies, fencing and stale validation refusal. |
| persistence_contracts.rs | Pure atomicity, uniqueness, durability evidence and receipt verification contracts. |
| distributed_contracts.rs | Participant completeness, partial outcomes, authority epochs and finality evidence. |
| offline_contracts.rs | Standalone authority, delegated shared authority, provisional effects and divergent history. |
| security_contracts.rs | Exact approved intent, scope, evidence freshness, replay and modified payload refusal. |
| reconciliation_contracts.rs | Movement/control totals, completeness and discrepancy evidence; no independent reconciliation engine. |
| recovery_contracts.rs | Replay equivalence, snapshot/checkpoint binding, missing history and activation refusal. |
| interoperability.rs | Portable identities, versioned manifests, import/export equivalence and unsupported versions. |
| resource_exhaustion.rs | Explicit budget refusal, bounded working sets, cancellation and no partial success. |
| deterministic_execution.rs | Same input/context/version yields same output across supported targets and execution orders. |
| compatibility.rs | Historical hash and receipt vectors, deprecated facade delegation and migration equivalence. |
| property_tests.rs | Generated balanced journals, conservation, exact reversal involution and mutation rejection. |
| regression_tests.rs | Every confirmed historical defect with a minimal reproducer and corrected expected result. |

### 38.1 Shared test support

`tests/support/` retains `mod.rs` (controlled test exports), `fixtures.rs` (versioned synthetic fixtures), `journals.rs` (valid and deliberately invalid journal builders), `amounts.rs` (exact decimal constructors), `policies.rs` (explicit synthetic policy evidence), `snapshots.rs` (state and period snapshots), `histories.rs` (ordered and corrupted histories), `checkpoints.rs` (trusted and untrusted reference fixtures), `generators.rs` (reproducible property generators), and `assertions.rs` (invariant-aware assertions). Builders must call production constructors for valid values; malformed fixtures must be isolated at the actual decoding or validation boundary. No test helper may be linked as a production authority.

### 38.2 Required adversarial tests

Extremely large and tiny amounts must remain exact within explicit budgets; unsupported scale at a versioned interchange boundary must be rejected, not rounded. Unbalanced compound journals, duplicate reversal multiplicity mismatch, changed approved payload, altered predecessor, invalid currency combination, conflicting operation identity, stale period evidence, unauthorised cross-Book effects, malformed proofs and unsupported versions must fail. Truncation and full history replacement must be detected against independently trusted evidence; without it completeness and authenticity remain unestablished. Excessive input must yield explicit exhaustion. Historical migration must preserve original meaning and commitments. Add cases for invalid decimal becoming zero, historical redenomination ambiguity, missing receipt evidence, duplicate concurrent reversal, partial distributed finality, stale delegated authority and cancellation during streaming verification.

### 38.3 Cross-repository test ownership

Core owns exact accounting properties and financial proof semantics; Common owns monetary representation; Database owns actual races, deadlocks, isolation, atomicity, durable uniqueness and power-loss tests; Security/Application own authorization bypass and commit enforcement; Tenancy/Application own tenant isolation; distributed infrastructure and Offline Sync own network partitions and replication; Local Runtime and Offline Sync own device recovery; backup and persistence components own restoration execution; Application owns complete accounting workflows; Accounting owns regulatory conformance. Approved cryptographic providers own primitive conformance, with Core testing financial commitment bindings. Shared conformance vectors shall be consumed rather than independently redefined. SQLite and PostgreSQL must pass the same applicable financial contract cases, with backend-specific failure injection and explicit capability refusal. A pure test cannot establish physical durability.

### 38.4 Qualification evidence register

Retain the original 25 qualification gates, each initially unestablished for this replacement design until actual evidence is attached:

1. Exact monetary arithmetic.
2. Double-entry property tests.
3. Compound journal conservation.
4. Currency and rounding integrity.
5. Exact reversal multiplicity.
6. Accounting constraint validation.
7. Canonical encoding determinism.
8. Historical hash compatibility.
9. Trusted checkpoint verification.
10. Merkle inclusion and consistency (if approved and enabled).
11. History replacement detection.
12. Independent evidence verification.
13. SQLite conformance.
14. PostgreSQL conformance.
15. Concurrent period closure.
16. Idempotency and replay.
17. Security evidence binding.
18. Offline history reconciliation.
19. Distributed outcome verification.
20. Crash and power-loss integration tests.
21. Corruption and restoration tests.
22. Schema migration verification.
23. Fuzz and resource exhaustion tests.
24. Performance and endurance tests.
25. Complete accounting workflow verification.

Each gate records owning component, invariant IDs, test identifier, commit, toolchain, configuration, reproducible command, result and evidence location. Conditional capabilities may be marked not applicable only with explicit rationale and proof that unavailable capabilities cannot be advertised or used. Existing tests are not presumed absent. No gate is marked passed by this document alone.

## 66. Independent conformance specifications

Publish backend-neutral input/output fixtures and normative assertions, not a second production ledger. SQLite and PostgreSQL suites must exercise identical exact posting, scope, predecessor, period, reversal, idempotency, atomic account creation, receipt and recovery contracts. Unsupported backend capability fails closed. Independent verifiers may implement published specifications outside the production kernel for assurance; their results cannot become competing posting authority. Portable evidence includes format version, scope, coverage, commitments and trust references. Conformance reports identify tested commit, backend version, configuration, vector hashes and failures. No certification from a mock alone. Cross-backend results must agree on financial semantics, not physical storage layout.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.


## Individual qualification — batch 3

These obligations refine the controlling design; they do not establish executed evidence or transfer external ownership.

### CC-Q01 — Shared oracle

**Parent invariants:** LC-001, LC-002, LC-044.

**Normative requirement:** Use canonical exact predicates and independently specified expected vectors; compare normalized semantic outcomes.

**Minimum acceptance scenario:** Two backends agreeing on an incorrect amount fail the oracle.

**Evidence status:** pending execution and independent review.

### CC-Q02 — Concurrency schedules

**Parent invariants:** LC-021, LC-024.

**Normative requirement:** Exercise conflicting and independent operations with controlled interleavings and compare to permitted serial outcomes.

**Minimum acceptance scenario:** Two conflicting operations cannot both commit against one protected version.

**Evidence status:** pending execution and independent review.

### CC-Q03 — Retry equivalence

**Parent invariants:** LC-022, LC-023.

**Normative requirement:** Test identical retries, conflicting payloads and lost responses with durable operation lookup.

**Minimum acceptance scenario:** Conflicting payload reuse must not return an unrelated success.

**Evidence status:** pending execution and independent review.

### CC-Q04 — Recovery equivalence

**Parent invariants:** LC-025, LC-029, LC-030.

**Normative requirement:** Compare recovered history, receipts and complete effects to the permitted durable prefix.

**Minimum acceptance scenario:** Recovery cannot omit a committed effect.

**Evidence status:** pending execution and independent review.

### CC-Q05 — Profile compatibility

**Parent invariants:** LC-033, LC-049.

**Normative requirement:** Run the same historical vectors under their original profiles and reject unsupported profiles explicitly.

**Minimum acceptance scenario:** Unknown profile cannot default to current semantics.

**Evidence status:** pending execution and independent review.

### CC-Q06 — Evidence reproducibility

**Parent invariants:** LC-047, LC-050.

**Normative requirement:** Record suite revision, backend version, configuration, seed, schedule, expected and observed results.

**Minimum acceptance scenario:** Skipped required cases remain unqualified.

**Evidence status:** pending execution and independent review.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| CC-Q01 | LC-001, LC-002, LC-044 | `tests/deterministic_execution.rs`, `tests/double_entry.rs`, `tests/exact_money.rs` |
| CC-Q02 | LC-021, LC-024 | `tests/concurrency_contracts.rs`, `tests/posting_contracts.rs` |
| CC-Q03 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| CC-Q04 | LC-025, LC-029, LC-030 | `tests/hash_chains.rs`, `tests/merkle_proofs.rs`, `tests/recovery_contracts.rs` |
| CC-Q05 | LC-033, LC-049 | `tests/canonicalisation.rs`, `tests/compatibility.rs` |
| CC-Q06 | LC-047, LC-050 | `tests/regression_tests.rs` |

## Cross-document consistency qualification — pass 3

Run the negative scenarios against the canonical entry point and every supported adapter/backend; compare typed refusal or incomplete evidence and absence of financial effects.

| Obligation | Parent invariant | Canonical predicate | Minimum test |
|---|---|---|---|
| JG-01 | LC-005 | `src/invariants/double_entry/non_negative.rs` | `tests/double_entry.rs` |
| JG-02 | LC-006 | `src/invariants/double_entry/line_structure.rs` | `tests/double_entry.rs` |
| JG-03 | LC-007 | `src/invariants/double_entry/line_structure.rs` | `tests/compound_journals.rs` |
| JG-04 | LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` |

#### JG-01 — LC-005

For conventional debit/credit representation both exact amounts must be nonnegative. Reject a negative side even if net totals balance. A signed external movement must be explicitly normalized by its owning adapter before validation; never take absolute values silently.

Negative acceptance: Debit -1, credit 0; debit 0, credit -1; balanced journal containing negative lines: all refuse.

#### JG-02 — LC-006

Exactly one side of a monetary line must be strictly positive and the other exactly zero. Do not net two positive sides into one or accept them because the journal balances.

Negative acceptance: Debit 10 and credit 10 on one line refuses; separate debit and credit lines may pass this predicate only.

#### JG-03 — LC-007

A monetary line with both sides zero is invalid; an empty monetary journal cannot establish a financial posting. Nonmonetary metadata belongs outside monetary lines. Do not discard invalid lines to manufacture a successful validation.

Negative acceptance: Zero-only line among valid lines, empty journal, and decimal zero with trailing zeros refuse as monetary movements.

#### JG-04 — LC-011

Every monetary line requires authoritative account evidence bound to its identifier, book, applicable effective policy and protected dependency version. Missing, foreign or mismatched evidence cannot verify; stale evidence requires revalidation or refusal. Account creation and lifecycle remain external; approved provisional creation must be bound to the same atomic effect set.

Negative acceptance: Unknown account, same identifier in another book, stale account version and unbound provisional account all prevent verified commitment.

Execution evidence remains pending.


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


## Common specialist integration scenarios

- XO-44: Redenomination with reused code must not merge historical balances; absent approved rate refuses recognition. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-45: A changed instrument category alone cannot establish valid recognition; missing terms refuse verified status. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-46: Mass and volume cannot be added without evidenced conversion; allocation residual remains explicit. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-47: Same product label with different commodity grade cannot silently replace committed evidence. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-48: Changed jurisdiction registry does not rewrite historical tax recognition. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-49: Invalid civil date refused; holiday revision cannot change historical effective date. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-50: Renamed classification label cannot change committed account identity. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-51: Unknown edition cannot be reported as verified; historical edition remains resolvable. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-52: Revised market quote cannot silently replace committed valuation evidence. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-53: Missing price cannot become zero or fabricated gain; valuation approximation explicitly disclosed. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-54: Nonterminating division requires explicit precision policy; residual reconciles. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-55: Missing mortality assumption is not zero; changed assumptions require new recognition evidence. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-56: Duplicate event delivery cannot duplicate journal effects; event occurrence alone is not a receipt. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-57: Amendment cannot mutate original commitment; stale protected revision refuses commit. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-58: Invalid scenario weights or missing probability cannot be silently accepted as verified recognition. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.
- XO-59: Locale switch changes display only; ambiguous decimal input requires explicit parsing before validation. Record input versions, exact effects, outcome and evidence; execute against applicable supported profiles.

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


## External finding qualification — batch 1

### 88.33 Individual external finding qualification — batch 1

This design-level review refines 88.13 for the first 40 external findings. Original master ownership and acceptance remain binding. XO references are supporting contracts, not new dependency permissions. LC references resolve through 88.11 and subsequent canonical alias dispositions. External-only findings do not require new kernel APIs. All acceptance evidence is pending.

| Finding | Supporting ownership contracts | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-001 | XO-08, XO-60, XO-68 | LC-010,LC-041 | Bind authenticated operator and economic party as distinct scoped references; never authenticate in Core. | Substitute an economic party identifier for authenticated operator; refuse authority evidence. |
| OVL-002 | XO-03, XO-26 | LC-019,LC-024 | Consume approved remuneration effects, not leave or workforce plans. | Change leave evidence after preparation; require refreshed recognition before commitment. |
| OVL-003 | XO-03, XO-25 | LC-019,LC-025 | Validate scoped recognized tax effects and correction linkage, not statutory assessment. | Reconcile dated tax adjustment to immutable original and posted outcome. |
| OVL-004 | XO-31, XO-29 | LC-043 | External lifecycle only; no kernel order registry. Any later recognition uses XO-03. | Demonstrate one purchase order identity across fulfilment; no order status creates journal. |
| OVL-005 | XO-32, XO-33, XO-16 | LC-043 | External lifecycle only; no fleet or shipment registry. | Repeated consignment update cannot create a second trip or implicit journal. |
| OVL-006 | XO-16, XO-17 | LC-019,LC-043 | Consume recognized stock effects only; no asset stock register. | Migrated stock and asset records reconcile without duplicate recognized balance. |
| OVL-007 | XO-17, XO-03, XO-81 | LC-018,LC-019 | Check exact allocation conservation and supplied recognition evidence; not stock valuation method. | Reject missing allocation residual in recognized inventory effects. |
| OVL-008 | XO-18, XO-03 | LC-019,LC-024 | Bind issuance effects to scoped ownership facts; no legal register. | Repeated issuance fact cannot create a second committed effect set. |
| OVL-009 | XO-19, XO-18, XO-37 | LC-019,LC-043 | Validate recognized capital allocation effects, not partnership agreement lifecycle. | Reconcile partner allocation totals to recognized capital without competing balances. |
| OVL-010 | XO-20 | LC-043 | External holdings and advisory boundary; no portfolio registry. | Finance reads investment holdings without independent authoritative copy. |
| OVL-011 | XO-21 | LC-043 | External debt and funding lifecycle; financial posting remains XO-03. | Treasury funding view reconciles to debt schedule without creating debt records. |
| OVL-012 | XO-22, XO-03 | LC-019,LC-029 | Verify scoped committed cash evidence; no bank matching algorithm. | Incomplete history cannot be reported as fully reconciled. |
| OVL-013 | XO-18, XO-21, XO-03 | LC-019,LC-024 | Validate complete recognized conversion effects with protected source references. | Debt conversion cannot commit only the equity leg of declared effects. |
| OVL-014 | XO-18, XO-03, XO-04 | LC-019,LC-011 | Validate supplied account evidence and exact issuance amounts; no nominal value policy. | Missing account evidence refuses even when issuance amounts balance. |
| OVL-015 | XO-20, XO-21 | LC-043 | External planning versus funding boundary. | Forecast funding decision does not itself produce a committed entry. |
| OVL-016 | XO-23, XO-24 | LC-043 | External insurance and pension lifecycle only. | Linked coverage and entitlement retain separate identities without duplicated entitlement. |
| OVL-017 | XO-20, XO-23 | LC-043 | External claim lifecycle; settlement recognition uses canonical posting separately. | Unverified policy terms cannot establish settlement approval. |
| OVL-018 | XO-24, XO-55, XO-82, XO-83, XO-03 | LC-009,LC-019 | Consume exact recognized pension effects with versioned measurement evidence; no actuarial engine. | Absent measurement cannot be substituted with zero and treated as verified. |
| OVL-019 | XO-39, XO-40 | LC-043 | External risk register and compliance assessment only. | Compliance references risk identity without creating competing risk register. |
| OVL-020 | XO-13, XO-39 | LC-029 | Supply scoped financial verification evidence only; no compliance conclusion. | Empty assessment cannot yield complete financial assurance. |
| OVL-022 | XO-27, XO-21 | LC-043 | External fiscal planning and debt lifecycle; no sovereign debt registry. | Budget and debt views reference single authoritative obligation. |
| OVL-023 | XO-03, XO-28, XO-27 | LC-019,LC-010 | Validate scoped fund effects and supplied restriction evidence. | Donor restricted effect cannot use evidence for another fund. |
| OVL-024 | XO-28, XO-27 | LC-043 | External budget version ownership. | Programme references approved budget version without creating competing budget. |
| OVL-025 | XO-28, XO-13, XO-39 | LC-029 | Provide financial evidence completeness status, not audit conclusion. | Missing financial history remains incomplete in audit evidence. |
| OVL-026 | XO-28 | LC-043 | External programme/project linkage; Projects remains owner per master, no new Core interface. | Programme and project records link without duplicating project lifecycle. |
| OVL-027 | XO-28, XO-26 | LC-043 | External volunteer administration and assignment only. | One volunteer identity and service history across assignments. |
| OVL-028 | XO-28, XO-16, XO-03, XO-13 | LC-019,LC-029 | Verify recognized facts and completeness; no mission metric computation. | Statement derived from incomplete history cannot claim completeness. |
| OVL-029 | XO-41, XO-20, XO-27, XO-21, XO-40, XO-58 | LC-009,LC-029 | Verify committed inputs where used; forecasts remain external. | Scenario output cannot masquerade as committed balance. |
| OVL-030 | XO-42, XO-67, XO-109 | LC-023,LC-022 | Require durable outcome evidence for financial compensation; no workflow execution. | Lost compensation response resolves original operation before retry. |
| OVL-031 | XO-27, XO-03, XO-41, XO-25 | LC-019,LC-029 | Distinguish committed actuals from forecast evidence. | Forecast cannot be used as proof of recognized actuals. |
| OVL-032 | XO-34, XO-35, XO-17 | LC-019,LC-004 | Validate exact recognized invoice effects and rounding evidence; no promotion policy. | Invoice rounding residual must be explicit and conserved. |
| OVL-033 | XO-37, XO-57 | LC-009 | Reuse typed contract references; no lifecycle storage in Core or Common. | Historical contract version remains identifiable after amendment. |
| OVL-034 | XO-17, XO-03 | LC-019,LC-010 | Validate supplied allocation scope; Departmental owns hierarchy per master. | Cross-department effect with wrong scope evidence refuses. |
| OVL-035 | XO-17, XO-03, XO-27 | LC-018,LC-022,LC-023 | Validate allocation conservation and operation identity; no allocation driver selection. | Repeated allocation operation yields original durable outcome, not duplicate effects. |
| OVL-036 | XO-93, XO-94, XO-103, XO-109 | LC-023,LC-030 | Verify financial restoration equivalence; Data owns policy per master. | Metadata-only restore cannot pass financial activation verification. |
| OVL-037 | XO-42, XO-109 | LC-023 | Require actual durable evidence only when transformation commits financial effects; Data owns lineage. | Transformation completion flag cannot substitute for financial receipt. |
| OVL-038 | XO-41, XO-58 | LC-009,LC-029 | No percentile algorithm in Core; verify committed input provenance if claimed. | Invalid percentile rejected by Statistics; Core does not certify analytical method. |
| OVL-039 | XO-38, XO-16, XO-21, XO-03 | LC-019,LC-043 | Validate recognized environmental financial effects, not emissions or obligation measurement. | Operational emissions record cannot independently create recognized liability. |
| OVL-041 | XO-29, XO-40, XO-03 | LC-019,LC-024 | Validate recognized allowance effects and versioned evidence; no risk grade model. | Changed risk evidence requires revalidation before commitment. |
| OVL-042 | XO-35, XO-34, XO-70, XO-29 | LC-043 | External customer billing and platform entitlement separation. | Platform entitlement change cannot create customer invoice or alter history. |


## External finding qualification — batch 2
The next 40 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-043 | XO-36, XO-97 | LC-019, LC-023 | Bind external payment evidence to complete recognized effects and durable outcome; no custody. | Lose response after commit; retry resolves original receipt, not another sale. |
| OVL-044 | XO-66 | LC-043 | External document and extraction lifecycle only; no Core OCR API. | Reprocess same scan; preserve document lineage without creating a journal. |
| OVL-045 | XO-70, XO-109 | LC-023 | Consume approved evidence only, never extraction confidence as commitment proof. | Submit high-confidence extraction without recognized effects; no receipt. |
| OVL-046 | XO-31, XO-32, XO-43 | LC-019 | Validate recognized trade effects and scope, not customs or order lifecycle. | Repeat customs update; no duplicate recognized liability. |
| OVL-047 | XO-43 | LC-043 | External instrument and risk lifecycle only; settlement requires canonical posting if recognized. | Mark trade settled without receipt; no authoritative financial settlement. |
| OVL-048 | XO-80 | LC-019, LC-009 | Validate exact recognized amounts and method references, not time-value algorithms. | Change compounding assumption; stale recognition evidence cannot be reused. |
| OVL-049 | XO-80 | LC-019, LC-009 | No Core solver; consume explicitly selected approved measurement. | Multiple roots or no solution must not silently become a recognized zero. |
| OVL-050 | XO-52, XO-53, XO-58, XO-85, XO-91 | LC-019, LC-009 | Validate recognized valuation effects, not pricing or Greeks. | Supply sensitivity in incompatible units; external calculation rejects before recognition. |
| OVL-051 | XO-85 | LC-019, LC-009 | No probability implementation in Core; reuse canonical measurement evidence. | Compare shared CDF consumers against same reference vectors. |
| OVL-052 | XO-44, XO-52 | LC-019, LC-009 | Bind currency identity, rate provenance and measurement date. | Substitute current rate for historical rate; reject mismatched evidence. |
| OVL-053 | XO-49, XO-109 | LC-019, LC-023, LC-009 | Consume validated effective dates and protected period evidence, not calendar engine. | Change holiday version; historical commitment remains unchanged. |
| OVL-054 | XO-48, XO-50, XO-51 | LC-009 | Consume versioned semantic references, no registry duplication. | Unknown standards edition cannot be represented as verified policy. |
| OVL-055 | XO-46, XO-47 | LC-019, LC-009 | Validate monetary effects and quantity reference compatibility, not commodity registry. | Fractional quantity conversion preserves exact recognized total. |
| OVL-057 | XO-59 | LC-019, LC-009 | Canonical financial values independent of locale. | Switch decimal display locale; canonical commitment bytes unchanged. |
| OVL-058 | XO-02, XO-45, XO-54, XO-55, XO-77 | LC-009 | Reuse Common primitives; no specialist algorithm migration into Core. | Compare old and replacement calculation fixtures before activation. |
| OVL-059 | XO-83, XO-87 | LC-019, LC-029, LC-009 | Verify recognized elimination effects and scoped evidence, not consolidation policy. | Missing subsidiary evidence prevents complete consolidation claim. |
| OVL-060 | XO-82, XO-83 | LC-019, LC-009 | Validate recognized allocation effects, not buyout calculation. | Buyout and profit allocation remain separately identified and conserved. |
| OVL-061 | XO-25, XO-89, XO-90 | LC-019, LC-029, LC-009 | Validate recognized tax effects and dated policy evidence, not group tax determination. | Duplicate jurisdiction tax effect cannot commit as same operation twice. |
| OVL-062 | XO-25, XO-40, XO-89, XO-90 | LC-019, LC-029, LC-009 | No exposure model in Core; validate recognized effects only. | Unrecognized tax risk scenario creates no journal. |
| OVL-063 | XO-30, XO-81, XO-92 | LC-019, LC-009 | Validate exact recognized variance allocations, not variance algorithm. | Components with inconsistent sign convention fail external reconciliation. |
| OVL-064 | XO-17, XO-30, XO-81 | LC-019, LC-009 | No target-cost engine; validate recognized effects if any. | Infeasible target cost remains scenario, not posted amount. |
| OVL-065 | XO-83, XO-91 | LC-019, LC-009 | Validate complete recognized FX effects and dated references. | Omit declared translation adjustment; refuse incomplete effect set. |
| OVL-066 | XO-86 | LC-019, LC-009 | Require explicit rate availability for recognized conversion evidence. | Missing historical rate cannot default to one or zero. |
| OVL-067 | XO-03 (conditional recognition boundary) | LC-009 | External forecasting only; no Core statistical model. | Forecast with missing parameters cannot create committed balance. |
| OVL-068 | XO-03 (conditional recognition boundary) | LC-009 | External cash forecast only; no Core recurrence engine. | Omitted recurring cash flow fails forecast reconciliation, not ledger mutation. |
| OVL-069 | XO-02, XO-77 | LC-019, LC-009 | Preserve historical commitment versions; corrected calculation requires explicit recognition. | Recalculate historical amount; original committed bytes remain unchanged. |
| OVL-070 | XO-37, XO-84 | LC-019, LC-009 | Validate complete lease recognition effects and protected references. | Commit only liability leg of declared lease effects; refuse. |
| OVL-071 | XO-84, XO-87 | LC-019, LC-029, LC-009 | Verify scoped committed facts and completeness evidence, not statement composition. | Request arbitrary period; missing comparatives remain missing. |
| OVL-072 | XO-84, XO-87 | LC-019, LC-029, LC-009 | Consume scoped segment references, not segment threshold policy. | Zero denominator cannot fabricate segment eligibility or complete coverage. |
| OVL-073 | XO-41, XO-87 | LC-029, LC-009 | Verify source completeness; no ratio engine. | Undefined ratio cannot be reported as verified zero. |
| OVL-074 | XO-88, XO-90 | LC-019, LC-029, LC-009 | Verify committed facts and scope, not taxonomy generation. | Duplicate reporting context fails external reconciliation without rewriting history. |
| OVL-075 | XO-78, XO-87 | LC-019, LC-029, LC-009 | No audit materiality or tax ratio engine; supply scoped evidence. | Incorrect ratio definition fails audit calculation acceptance. |
| OVL-076 | XO-79 | LC-029, LC-009 | Supply integrity evidence without asserting audit independence. | Valid hash alone cannot establish sufficient audit evidence. |
| OVL-077 | XO-40, XO-85 | LC-019, LC-009 | Validate recognized impairment effects, not PD/LGD/EAD models. | Risk scenario without approved recognition produces no journal. |
| OVL-078 | XO-25, XO-90 | LC-019, LC-029, LC-009 | Validate recognized tax effects, not statutory eligibility. | Wrong effective legislation fails external policy evidence validation. |
| OVL-079 | XO-17, XO-86 | LC-019, LC-009 | Validate exact recognized inventory effects, not costing method. | Fractional quantity allocation reconciles without silent rounding. |
| OVL-080 | XO-86 | LC-019, LC-009 | Validate recognized write-down effects and explicit measurement evidence. | Malformed amount cannot become zero-valued write-down. |
| OVL-081 | XO-50 | LC-019, LC-029, LC-009 | Validate account scope and eligibility evidence, not account suggestion engine. | Unknown classification cannot authorize a suggested journal. |
| OVL-087 | XO-68, XO-97 | LC-019, LC-023, LC-041, LC-029 | Require actual durable outcome and trusted delegation evidence. | Approval status without receipt cannot be marked posted. |
| OVL-091 | XO-93 | LC-019, LC-029 | Consume scoped account evidence, not indexed chart lookup. | Eligible account beyond first page remains discoverable; incomplete lookup cannot prove absence. |


## External finding qualification — batch 3
The next 40 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-092 | XO-03 (conditional recognition boundary) | LC-019, LC-029 | Consume complete scoped subsidiary evidence; do not implement reconciliation policy. | Omit one subsidiary snapshot; reconciliation cannot claim completeness. |
| OVL-093 | XO-03 (conditional recognition boundary) | LC-029, LC-009 | Reuse exact accumulation and validate replay evidence, not subsidiary movement policy. | Malformed movement must not become zero during replay. |
| OVL-094 | XO-07, XO-60, XO-68, XO-75, XO-97 | LC-023, LC-041 | Consume authoritative combined authorization evidence, never evaluate roles independently. | Mandatory security obligation unmet despite role grant; no commitment. |
| OVL-095 | XO-09, XO-60, XO-63, XO-73, XO-75 | LC-031, LC-041 | Consume membership and authority evidence independently of replication status. | Revoked member with synchronized copy cannot authorize new effects. |
| OVL-096 | XO-14, XO-67, XO-69, XO-76 | LC-043 | External delivery lifecycle only; no webhook engine in Core. | Retry webhook without creating another journal. |
| OVL-097 | XO-67, XO-93, XO-97, XO-109 | LC-023 | Bind committed effect identity to durable outcome; outbox execution remains Database and Events. | Crash after commit before publication; recover event without reposting. |
| OVL-098 | XO-67, XO-75, XO-109 | LC-023, LC-041 | Require scoped committed evidence; delivery ordering is external. | Reconnect with another book cursor; deny cross-scope delivery. |
| OVL-099 | XO-62, XO-109 | LC-023 | No alert rule evaluator in Core; protected financial actions require canonical commitment. | Override alert without posting authority; no financial mutation. |
| OVL-100 | XO-62, XO-67, XO-72 | LC-043 | External communication and classification only. | Repeated notification does not change ledger state. |
| OVL-101 | XO-64, XO-109 | LC-019, LC-023, LC-041 | Require authoritative protected versions, never cached balances as commitment evidence. | Stale cache after concurrent posting cannot authorize stale plan. |
| OVL-102 | XO-08, XO-60, XO-63, XO-68, XO-73, XO-75 | LC-031, LC-041 | Verify scoped history and authority evidence; lifecycle and replication external. | Restore another book's encrypted history; reject scope mismatch. |
| OVL-104 | XO-66, XO-93 | LC-041 | Consume approved document evidence only; no recognition or storage engine. | Fabricated OCR confidence cannot establish financial validity. |
| OVL-105 | XO-69, XO-97 | LC-019, LC-023, LC-009 | Validate recognized effects and actual outcome, not connector execution. | Missing rate or failed persistence cannot produce success receipt. |
| OVL-106 | XO-08, XO-60, XO-61, XO-63, XO-65, XO-71 | LC-041 | Consume trusted authorization evidence; entitlement and availability remain external. | Enabled capability without permission cannot commit. |
| OVL-107 | XO-74 | LC-019, LC-009 | Bind historical semantic versions; no reference registry in Core. | Update currency dataset; old commitment retains original meaning. |
| OVL-108 | XO-10, XO-15, XO-99, XO-100, XO-101, XO-102, XO-109 | LC-023, LC-031 | Keep pure financial semantics independent of host runtime and topology. | Same validated input across supported hosts yields equivalent plan. |
| OVL-109 | XO-10, XO-99, XO-100, XO-101, XO-109 | LC-023, LC-031, LC-029 | Distinguish cancellation from durable outcome; runtime owns deadline enforcement. | Timeout after durable commit resolves original outcome. |
| OVL-111 | XO-94, XO-98, XO-102, XO-109 | LC-023 | Require stable financial operation identity and protected fencing evidence. | Crash after worker commit before completion; resumed run cannot repost. |
| OVL-112 | XO-49, XO-102, XO-109 | LC-023, LC-009 | Consume validated occurrence identity and effective time, not recurrence algorithm. | Distinct supported instants cannot collapse into one operation identity. |
| OVL-113 | XO-10, XO-68, XO-94, XO-99, XO-100, XO-101, XO-102, XO-109 | LC-023, LC-031, LC-041 | Consume validated context and budgets; no environment configuration in Core. | Invalid host configuration fails before protected posting. |
| OVL-114 | XO-61, XO-63, XO-65, XO-95, XO-100, XO-101, XO-109 | LC-023, LC-031 | No routing or capability catalogue in Core; same invariants across profiles. | Reduced deployment profile cannot bypass authorization or validation. |
| OVL-115 | XO-97, XO-109 | LC-023 | Expose pure validation contracts; Application owns use-case orchestration. | Equivalent recognized effects from different routes use same predicates. |
| OVL-116 | XO-80, XO-97 | LC-019, LC-023, LC-009 | Validate exact recognized effects, not specialist calculations or routes. | Identical typed inputs yield equivalent recognized amounts without float conversion. |
| OVL-117 | XO-14, XO-60, XO-97, XO-98, XO-109 | LC-019, LC-023, LC-041 | Require scoped authority and operation identity for protected effects. | Unsupported automated action cannot manufacture a commitment receipt. |
| OVL-118 | XO-97, XO-98, XO-109 | LC-019, LC-023 | Validate protected period and effect evidence, not scheduling or close policy. | Incomplete required adjustment blocks configured close; reporting remains available. |
| OVL-119 | XO-06, XO-63, XO-94, XO-97, XO-98 | LC-023 | No automation template registry in Core; recognized actions use stable operation identity. | Concurrent template installation and rename cannot duplicate scheduled financial effects. |
| OVL-120 | XO-63, XO-98, XO-109 | LC-019, LC-023, LC-009 | Consume validated period and occurrence references, not calendar policy. | Non-calendar fiscal period remains valid; invalid period cannot authorize posting. |
| OVL-122 | XO-12, XO-94, XO-96 | LC-019, LC-023, LC-009 | Reuse exact Common Money and versioned wire semantics. | Malformed or absent required decimal never becomes zero; large exact amount round-trips. |
| OVL-123 | XO-07, XO-60, XO-63, XO-75, XO-94, XO-97 | LC-019, LC-023, LC-041 | Validate book scope and trusted authority evidence, not membership policy. | Revoked caller cannot commit to shared book; authorized members see same facts externally. |
| OVL-125 | XO-15, XO-94, XO-99, XO-100, XO-101, XO-102, XO-109 | LC-023, LC-031 | Require atomic persistence capability and durable receipt evidence, not backend selection. | Separate processes contend on same operation; only one financial effect commits. |
| OVL-126 | XO-09, XO-63, XO-94 | LC-023 | Verify historical equivalence and activation evidence; migration execution external. | Interrupted schema migration cannot silently erase committed history. |
| OVL-127 | XO-63, XO-94 | LC-023 | Verify scoped completeness and exact historical commitments; export transport external. | Missing record kind or edge prevents complete restoration claim. |
| OVL-128 | XO-60, XO-68, XO-75, XO-95, XO-99, XO-100, XO-101 | LC-023, LC-031, LC-041 | Consume trusted ingress evidence, not route matching or token verification. | Forged identity header cannot authorize protected posting. |
| OVL-129 | XO-12, XO-96, XO-97 | LC-019, LC-023, LC-009 | Validate exact recognized effects; no wire-specific calculation implementation. | Equivalent native and HTTP inputs yield equivalent typed outcomes. |
| OVL-130 | XO-12, XO-94, XO-96, XO-97 | LC-023, LC-029, LC-009 | Verify actual durable outcome; request echoes are not receipts. | Failed persistence with echoed payload cannot claim commitment. |
| OVL-131 | XO-15, XO-94, XO-99, XO-101, XO-102, XO-104, XO-106 | LC-023, LC-031 | Require backend capability and scope evidence; deployment store selection external. | Split store configuration fails integration qualification before posting. |
| OVL-132 | XO-95, XO-106, XO-108 | LC-023, LC-041 | No network policy implementation in Core; application authority still required. | Permitted network flow without financial authorization cannot commit. |
| OVL-133 | XO-61, XO-104, XO-106, XO-107, XO-109 | LC-023 | Emit safe typed diagnostics; no monitoring discovery or fabricated health. | Absent telemetry cannot be represented as verified healthy ledger. |
| OVL-134 | XO-104, XO-107, XO-109 | LC-023 | No dashboard provisioning in Core; diagnostics have explicit units and scope. | Metric unit mismatch fails monitoring conformance without changing financial state. |
| OVL-135 | XO-107, XO-109 | LC-023 | No operational alert threshold engine in Core; resource budget evidence remains explicit. | Missing capacity cannot be reported as healthy or authorize unbounded validation. |


## External finding qualification — batch 4
The next 40 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-136 | XO-104, XO-105, XO-106, XO-108 | LC-041 | Release provenance is external; historical verification must remain compatible with approved releases. | Rollback to verified image must not reinterpret existing commitments. |
| OVL-137 | XO-98, XO-102, XO-106, XO-107, XO-109 | LC-023 | Require stable operation identity and fencing evidence, not replica-count assumptions. | Overlapping workers after restart cannot commit the same effect twice. |
| OVL-138 | XO-15, XO-99, XO-101, XO-104, XO-105, XO-106, XO-107 | LC-023, LC-031 | No deployment probe engine in Core; typed financial outcomes remain distinct from health. | Missing store prevents commitment success even when process is live. |
| OVL-139 | XO-68, XO-94, XO-104, XO-106, XO-108 | LC-023, LC-041 | Consume trusted authority evidence; no secret provisioning or rotation engine. | Missing production credentials cannot yield authenticated posting evidence. |
| OVL-140 | XO-07, XO-60, XO-68, XO-95, XO-97 | LC-023, LC-041 | Consume verified factor evidence bound to protected operation; no MFA implementation. | Replayed challenge cannot authorize a second protected effect. |
| OVL-141 | XO-60, XO-65, XO-68, XO-97 | LC-023, LC-041 | Require current scoped authority evidence under approved freshness policy. | Revoked grant cannot authorize a new commitment outside permitted freshness bounds. |
| OVL-142 | XO-68, XO-94, XO-95, XO-109 | LC-023, LC-041 | Consume session-derived authority evidence, not session lifecycle implementation. | Concurrent rotation cannot resurrect revoked authority for posting. |
| OVL-143 | XO-60, XO-68, XO-75, XO-94 | LC-023, LC-041, LC-029 | Bind grant evidence to scope and revision; no RBAC assignment store. | Colliding grant identifiers cannot substitute another book's authority. |
| OVL-144 | XO-60, XO-96 | LC-041, LC-009 | Consume typed authorization outcome; exact Money remains Common-owned. | Threshold above 2^53 with fractional difference must not be collapsed by float conversion. |
| OVL-146 | XO-68, XO-108, XO-109 | LC-023, LC-041 | No password hashing or recovery policy in Core; consume verified assurance evidence. | Recovery without mandatory assurance cannot authorize a protected effect. |
| OVL-147 | XO-07, XO-60, XO-68, XO-75, XO-94, XO-97 | LC-023, LC-041, LC-029 | Require operation-bound decision and fulfilled obligations; no second policy evaluator. | Conflicting deny or missing approval prevents protected commitment. |
| OVL-148 | XO-83 | LC-019, LC-009 | Validate exact recognized impairment effects and allocation evidence, not IAS 36 valuation models. | Loss allocation with missing evidence or nonconserved residual cannot be accepted as verified. |
| OVL-149 | XO-45, XO-51, XO-84 | LC-019, LC-009 | Consume versioned classification evidence; no instrument classification algorithm. | Unsupported classification cannot be represented as verified recognition. |
| OVL-150 | XO-54, XO-58, XO-84 | LC-019, LC-009 | Validate recognized impairment effects, not credit stage or probability models. | Missing scenario evidence cannot be substituted with zero loss. |
| OVL-151 | XO-45, XO-53, XO-54, XO-84 | LC-019, LC-009 | Validate exact recognized movements and measurement references; no effective-interest engine. | Fabricated market observation cannot establish verified valuation provenance. |
| OVL-152 | XO-84 | LC-019, LC-009 | Consume recognized obligation and measurement evidence, not probability or tax policy. | Missing obligation evidence cannot be represented as verified provision recognition. |
| OVL-153 | XO-84 | LC-019, LC-009 | Validate exact allocation conservation and recognized effects; no revenue recognition engine. | Residual allocation mismatch prevents complete verified effect set. |
| OVL-154 | XO-25, XO-90 | LC-019, LC-029, LC-009 | Validate recognized tax effects and reconciliation evidence; no tax rate or recoverability model. | Opening-to-closing tax movements must reconcile exactly without silently mixing balances and movements. |
| OVL-155 | XO-109, XO-111 | LC-023, LC-009 | No dependency classifier in Core; enforce approved lower-level dependency boundaries externally. | New nested package cannot bypass forbidden Core dependency checks. |
| OVL-157 | XO-111 | LC-043 | External graph qualification only; no new Core interface. | Incomplete resolved graph cannot pass architecture qualification. |
| OVL-158 | XO-12, XO-94, XO-95, XO-96, XO-97, XO-111 | LC-023, LC-009 | Keep Core independent of persistence and transport implementations. | Negative dependency fixture rejects a direct database import into Core. |
| OVL-159 | XO-95, XO-97, XO-111 | LC-023 | External operation ownership register; no route registry in Core. | Unattributed mutation route cannot pass ownership gate. |
| OVL-160 | XO-96, XO-97, XO-99, XO-111 | LC-023, LC-009 | Pure Core validation is not proof of authenticated route reachability. | Exported validator alone cannot qualify an end-to-end posting path. |
| OVL-161 | XO-109, XO-111 | LC-023 | External workspace maturity and membership tracking only. | Design-only package cannot be counted as implemented Core functionality. |
| OVL-162 | XO-94, XO-110, XO-111 | LC-023 | External locked build and conformance gates; no readiness claim from design alone. | Skipped mandatory backend test prevents qualification. |
| OVL-163 | XO-94, XO-97, XO-99 | LC-019, LC-023 | Require stable operation identity, payload equivalence and durable outcome evidence. | Concurrent changed-payload retry conflicts rather than returning unrelated receipt. |
| OVL-166 | XO-94, XO-97 | LC-019, LC-023, LC-041 | Bind protected period revision to commitment preconditions; no close policy engine. | Concurrent close and posting must resolve to an authorized serial order. |
| OVL-167 | XO-67, XO-94, XO-97, XO-109 | LC-019, LC-023 | Validate complete financial effect set and durable receipt contract; orchestration external. | Crash between journal and required business state cannot be reported as atomic success. |
| OVL-169 | XO-94, XO-97, XO-109 | LC-023, LC-029 | Verify recovered history and receipt evidence; database recovery execution external. | Acknowledged commitment missing after restoration fails recovery qualification. |
| OVL-170 | XO-97, XO-99, XO-100, XO-101, XO-109, XO-111 | LC-023, LC-031 | Keep financial semantics independent of app composition and transport assembly. | Local and server profiles cannot apply different financial invariants to identical evidence. |
| OVL-171 | XO-60, XO-111 | LC-041, LC-009 | Reuse Common exact typed values; no ABAC predicate engine. | Currency mismatch cannot satisfy monetary authorization threshold. |
| OVL-172 | XO-63, XO-73, XO-75, XO-97 | LC-023, LC-031, LC-041 | Consume authoritative membership evidence; no membership or replication ownership. | Synchronized stale membership cannot override revocation policy. |
| OVL-173 | XO-96, XO-97, XO-99, XO-111 | LC-023, LC-009 | Use one typed validation contract across native and HTTP dispatch. | Equivalent recognized inputs cannot diverge because of transport-specific rounding. |
| OVL-175 | XO-68, XO-111 | LC-041 | External identity document consolidation only; no new Core interface. | Supersession must preserve original identity requirements and provenance. |
| OVL-176 | XO-68, XO-111 | LC-041 | External canonical document path governance only. | Renamed reference cannot create a competing identity authority. |
| OVL-177 | XO-68, XO-97 | LC-019, LC-023, LC-041 | Consume authenticated evidence and policy obligations; no authentication engine. | Caller assertion without verified evidence cannot authorize recognized effects. |
| OVL-180 | XO-60, XO-68, XO-75, XO-97 | LC-023, LC-041 | Require complete operation-bound enforcement evidence; no policy enumeration in Core. | Incomplete policy enumeration cannot produce verified permit evidence. |
| OVL-181 | XO-60, XO-75, XO-97 | LC-023, LC-041 | Do not invent integration API; retain conditional evidence boundary until source contract verified. | Unknown contract version prevents interface qualification. |
| OVL-182 | XO-60, XO-63, XO-73, XO-75, XO-97 | LC-023, LC-031, LC-041 | Consume scoped membership revision and authority evidence; no book lifecycle engine. | Revoked membership cannot be replaced by stale offline membership evidence. |
| OVL-183 | XO-63, XO-68, XO-73, XO-94 | LC-023, LC-031, LC-041, LC-029 | Verify scoped snapshot commitments and restoration equivalence; no backup or encryption engine. | Wrong-book or incomplete snapshot cannot pass activation verification. |


## External finding qualification — batch 5
The next 40 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-185 | XO-08, XO-60, XO-63, XO-65, XO-71 | LC-041 | Consume applicable book and protective decision evidence; entitlement is not financial authority. | New book type cannot bypass scoped posting authorization or require a new kernel policy engine. |
| OVL-187 | XO-03 (conditional recognition boundary) | LC-019, LC-009 | Validate recognized measurement effects and versioned evidence, not valuation algorithms. | Unsupported measurement basis cannot pass verified recognition even when journal balances. |
| OVL-189 | XO-63, XO-73, XO-75, XO-94, XO-95, XO-99 | LC-023, LC-031, LC-041 | Require scoped current authority; association and membership remain external. | Stale replicated membership cannot authorize a cross-book commitment. |
| OVL-190 | XO-75, XO-94, XO-95, XO-97 | LC-023, LC-041 | Bind scope to intent, preconditions and receipt; storage isolation remains Database-owned. | Identical operation IDs in separate tenants cannot disclose or substitute receipts. |
| OVL-194 | XO-62, XO-63, XO-67, XO-70, XO-72 | LC-029 | No financial measure nudges or dashboard policy in Core; distinguish integrity diagnostics from advice. | Operational integrity failure may be reported without introducing financial threshold recommendations. |
| OVL-196 | XO-63, XO-94 | LC-019, LC-023, LC-029 | Require eligible account evidence; no chart initialization in Core. | Missing control account refuses complete posting rather than inventing an account. |
| OVL-197 | XO-94, XO-111 | LC-019, LC-023, LC-029, LC-009 | Consume resolved immutable account identity and purpose evidence; no role resolver in Core. | Renaming an account preserves valid posting while ambiguous purpose evidence refuses. |
| OVL-198 | XO-94, XO-104, XO-106, XO-109 | LC-023 | Define persistence capability preconditions, not backend selection. | Backend lacking required atomic capability cannot acknowledge successful commitment. |
| OVL-199 | XO-94, XO-108 | LC-023, LC-041 | Verify historical equivalence across migration; schema execution remains external. | Interrupted migration cannot activate a history missing acknowledged entries. |
| OVL-200 | XO-44, XO-52 | LC-019, LC-029, LC-009 | Validate exact recognized currency effects and dated rate references, not rate selection. | Rate revision cannot silently reinterpret a previously committed exchange difference. |
| OVL-201 | XO-97, XO-109 | LC-019, LC-023, LC-029 | Expose verified history revision and effective-time semantics, not statement generation. | Open-period report can reference committed revision without treating pending effects as committed. |
| OVL-202 | XO-63, XO-98, XO-102, XO-109 | LC-019, LC-023 | Require stable operation identity and durable receipt for recognized automated effects. | Repeated initialization and scheduled execution cannot duplicate a journal. |
| OVL-203 | XO-63, XO-70 | LC-019, LC-029 | Supply exact scoped financial facts; measure evaluation remains external. | Missing source evidence cannot become a verified zero measure. |
| OVL-204 | XO-02, XO-77, XO-96, XO-110, XO-111 | LC-009 | Use Common exact types and independent specification vectors; no alternate monetary implementation. | Independent Rust vectors detect rounding loss without relying on obsolete Python oracle. |
| OVL-205 | XO-97, XO-109, XO-111 | LC-023, LC-009 | Preserve one canonical Money and identifier contract; package governance external. | Proposed package split cannot introduce a competing authoritative monetary representation. |
| OVL-206 | XO-61, XO-65, XO-104, XO-106, XO-109, XO-111 | LC-023 | Keep financial validation topology-independent; no route catalogue in Core. | Identical evidence yields identical validation across deployment profiles. |
| OVL-207 | XO-75, XO-94, XO-95, XO-96, XO-97, XO-99, XO-111 | LC-023, LC-041, LC-009 | Require canonical typed operation identity and exact interchange; transport and pagination external. | Retry through alternate transport preserves payload identity and durable outcome. |
| OVL-208 | XO-36, XO-69, XO-71 | LC-019 | Validate recognized external payment facts only; no custody or execution authority. | External payment notification alone cannot fabricate a committed financial receipt. |
| OVL-209 | XO-65, XO-68, XO-69, XO-95, XO-97 | LC-023, LC-041 | No deferred developer product API in Core; integration governance external. | Unapproved product scope cannot become a mandatory kernel dependency. |
| OVL-210 | XO-02, XO-77, XO-111 | LC-009 | External index normalization only; no new Core interface. | All original calculation finding identifiers survive canonical index consolidation. |
| OVL-216 | XO-94, XO-97 | LC-019, LC-023 | Consume scoped draft identity when required; draft lookup remains Database-owned. | Large draft population cannot cause promotion of a different draft or false absence. |
| OVL-217 | XO-94, XO-97 | LC-019, LC-023 | Bind draft revision and consumption to complete commitment plan. | Concurrent edit and promotion cannot commit stale draft effects or duplicate receipt. |
| OVL-218 | XO-94, XO-97 | LC-019, LC-023 | Preserve typed failure versus absence in commitment outcomes. | Unavailable backend cannot be treated as absent draft and trigger alternate posting. |
| OVL-224 | XO-94, XO-97 | LC-019, LC-023 | Require atomic effect, draft consumption and receipt evidence for applicable variants. | Crash after draft consumption cannot leave an acknowledged incomplete financial effect. |
| OVL-228 | XO-94 | LC-019, LC-023, LC-009 | Require validated effective period and revision; Calendar parsing external. | Invalid date or concurrent closure cannot bypass posting preconditions. |
| OVL-230 | XO-94, XO-97 | LC-019, LC-023 | Verify durable receipt binding and complete effect set across supported variants. | Lost response followed by retry returns original outcome without duplicate effects. |
| OVL-231 | XO-94, XO-97, XO-109 | LC-023 | Distinguish safe rejection from uncertain commitment; retry scheduling external. | Unknown outcome cannot be retried as new operation before durable resolution. |
| OVL-233 | XO-94, XO-97 | LC-019, LC-023, LC-041, LC-029 | Bind authorized period transition evidence to revision and protected posting preconditions. | Stale reopen evidence cannot authorize append after a later closure. |
| OVL-234 | XO-94 | LC-019, LC-023, LC-009 | Require validated period evidence; no capped historical period lookup or closure policy in Core. | Closure outside a paginated window still prevents unauthorized posting. |
| OVL-238 | XO-94, XO-97 | LC-019, LC-023 | Validate recognized depreciation effects and stable recognition identity, not asset calculation. | Concurrent depreciation of same authorized asset-period cannot commit twice. |
| OVL-240 | XO-94, XO-97 | LC-019, LC-023 | Validate exact scheduled release effect and transition evidence; schedule policy external. | Concurrent release cannot consume the same recognized entitlement twice. |
| OVL-241 | XO-94, XO-97 | LC-019, LC-023, LC-029 | Verify original journal linkage and restoration equivalence; no new posting for register-only repair. | Ambiguous original evidence refuses restoration; successful repair leaves journal unchanged. |
| OVL-243 | XO-94, XO-97 | LC-019, LC-023, LC-009 | Validate exact allocation conservation and versioned release evidence; timing policy external. | Partial reporting does not force release or closure; duplicate release conflicts. |
| OVL-244 | XO-94, XO-97 | LC-019, LC-023, LC-029 | Require explicit historical linkage for register-only repair; legacy inference external. | Conflicting historical links cannot justify new cash or journal movement. |
| OVL-250 | XO-14, XO-94, XO-97, XO-98 | LC-019, LC-023 | Require durable commitment receipt for each recognized automated asset effect. | Interrupted run cannot mark an asset-period financially complete without its receipt. |
| OVL-251 | XO-94, XO-97, XO-98, XO-109 | LC-023 | Preserve typed committed, refused and uncertain outcomes; run checkpoints external. | Resume after lost response resolves original operation before further posting. |
| OVL-252 | XO-97, XO-98 | LC-023 | Require complete evidence for any claimed atomic effect set; population enumeration external. | Malformed or incomplete eligible snapshot cannot qualify whole-run completion. |
| OVL-254 | XO-94, XO-98 | LC-023 | Bind stable asset-period recognition identity to financial operation; indexing external. | Concurrent duplicates across large paginated register produce at most one authorized effect. |
| OVL-255 | XO-16 | LC-019, LC-009 | Validate exact recognized amounts and evidence; physical disposal and rate policy external. | Fully depreciated active asset is not silently treated as disposed; invalid rate cannot become zero. |
| OVL-256 | XO-73, XO-94, XO-97 | LC-023, LC-031, LC-041 | Bind immutable envelope identity, scope and digest to operation evidence; replication external. | Same scoped ID with changed content conflicts; identical retry resolves original receipt. |


## External finding qualification — batch 6
The remaining 38 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-257 | XO-73, XO-75, XO-97 | LC-023, LC-031, LC-041 | Require authoritative scope before exposing financial sequence evidence; empty requests confer no authority. | Unauthorized empty and nonempty requests return no financial head or receipt evidence. |
| OVL-258 | XO-68, XO-73, XO-94 | LC-023, LC-031, LC-041 | Keep metadata merge outside Core; immutable financial commitments cannot be overwritten by metadata policy. | Concurrent metadata changes leave committed financial bytes and protected key references unchanged. |
| OVL-260 | XO-73, XO-94, XO-97 | LC-023, LC-031, LC-029 | Require complete financial effect and durable outcome evidence for any claimed atomic batch; replication orchestration external. | Failure between financial and replication writes cannot yield a falsely complete batch receipt. |
| OVL-261 | XO-73, XO-94, XO-109 | LC-023, LC-031 | Consume exact scoped sequence evidence; allocation remains Database-owned. | Concurrent allocation cannot bind two distinct committed entries to the same authoritative sequence. |
| OVL-262 | XO-73, XO-94 | LC-023, LC-031 | Bind financial preconditions to expected revisions; conflict planning external. | Two plans based on the same protected revision cannot both consume it. |
| OVL-263 | XO-73 | LC-031 | Require current evidence for each dependent financial transition; batch state tracking external. | Three successive revisions cannot validate the third against the first when the second changed its preconditions. |
| OVL-265 | XO-73, XO-94 | LC-023, LC-031, LC-009 | Use Common exact checked sequence and version types; no fractional coercion. | Malformed or overflowing version evidence refuses validation rather than wrapping or defaulting. |
| OVL-266 | XO-63, XO-73 | LC-031, LC-041 | Refuse destructive financial conflict resolution; nonfinancial merge policy external. | A newer timestamp cannot overwrite a committed journal or silently authorize a changed draft. |
| OVL-267 | XO-60, XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041 | Bind verified scope to financial intent and receipt; Database enforces every mutation door. | A valid receipt from another Book cannot authorize or verify this operation. |
| OVL-268 | XO-75, XO-94, XO-97 | LC-023, LC-041, LC-029 | No cross-Book discovery engine in Core; only consume explicitly authorized scoped evidence. | Membership discovery cannot expose unrelated financial history through verification interfaces. |
| OVL-269 | XO-73, XO-94 | LC-023, LC-031, LC-041 | Require immutable committed identity and scope; generic record mutation external. | Changing stored ownership or identity cannot preserve a valid commitment binding. |
| OVL-270 | XO-75, XO-95, XO-97, XO-99 | LC-023, LC-041 | No route exemptions in Core; require applicable verified authority evidence regardless of transport. | An exempt route prefix cannot substitute for financial authorization evidence. |
| OVL-271 | XO-75, XO-95, XO-97, XO-99, XO-109 | LC-023, LC-041 | Require trusted operation-bound actor and scope; credential verification external. | Forged client headers cannot satisfy the financial authorization precondition. |
| OVL-272 | XO-63, XO-75, XO-94, XO-97, XO-99 | LC-023, LC-041 | Require existing authorized financial scope; bootstrap lifecycle external. | Ordinary posting cannot create a missing Book as a side effect of validation. |
| OVL-273 | XO-75, XO-94, XO-97 | LC-023, LC-041 | Bind immutable financial identity to scope and canonical content; backend field enforcement external. | Mismatched indexed and serialized identity cannot qualify a financial record as verified. |
| OVL-274 | XO-73, XO-94, XO-97 | LC-023, LC-031 | Require revision-bound commitment preconditions; compare-and-update execution external. | A stale financial plan cannot receive a successful durable receipt after a competing update. |
| OVL-276 | XO-73, XO-94, XO-97 | LC-023, LC-031 | Use bounded resumable financial verification with explicit completeness; indexed queries external. | Exhausting a page budget cannot produce a complete-history verification result. |
| OVL-277 | XO-94 | LC-023, LC-029 | Consume canonical scoped read identities and snapshot evidence; cursor implementation external. | A mismatched record identity or missing page prevents complete financial verification. |
| OVL-280 | XO-94 | LC-019, LC-023, LC-029 | Require unambiguous resolved account evidence; chart numbering policy external. | Duplicate account numbers cannot cause silent selection of a different account for posting. |
| OVL-282 | XO-94 | LC-023, LC-041 | Refuse inconsistent canonical financial identity evidence; global record policy external. | Stored scope or ID disagreement with committed content prevents verified history. |
| OVL-283 | XO-94, XO-109 | LC-023, LC-029 | Require historical equivalence and supported schema evidence before activation; migration execution external. | Interrupted rollback cannot qualify a mixed schema/version state as recovered financial history. |
| OVL-284 | XO-94, XO-109 | LC-023 | No connection pool in Core; consume typed persistence outcomes and execution budgets. | Connection timeout cannot be translated into a successful or absent financial commitment. |
| OVL-285 | XO-73, XO-94, XO-109 | LC-023, LC-031 | Require explicit authoritative ordering evidence; timestamps alone do not establish causality. | Equal timestamps or clock regression cannot silently omit a committed entry from verified history. |
| OVL-286 | XO-94, XO-108 | LC-023, LC-041 | No transport implementation in Core; require trusted provenance where financial evidence crosses boundaries. | An unverified remote connection cannot be used to claim trusted financial persistence evidence. |
| OVL-287 | XO-73, XO-94, XO-109 | LC-023, LC-031 | Distinguish initial sequence from missing or unavailable evidence. | Failed sequence retrieval cannot be interpreted as genesis or permit a conflicting append. |
| OVL-288 | XO-63, XO-68, XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Require valid scope and authority before financial activation; bootstrap orchestration external. | Partially initialized Book cannot accept an authoritative financial commitment. |
| OVL-289 | XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Consume current membership authority evidence; owner transition policy external. | A revoked or superseded owner revision cannot authorize a new financial commitment. |
| OVL-290 | XO-68, XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Require applicable activation and authority evidence; invitation and key delivery external. | An incomplete encrypted membership activation cannot authorize financial posting. |
| OVL-291 | XO-68, XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Bind applicable device and principal authority evidence to operation scope; enrolment external. | A revoked device cannot claim current shared financial authority using an old enrolment receipt. |
| OVL-292 | XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Require valid authority revision and durable financial outcomes; departure and audit orchestration external. | A stale membership after departure cannot authorize a shared append under the approved authority policy. |
| OVL-293 | XO-73, XO-94, XO-97, XO-109 | LC-023, LC-031 | Require complete scoped verification windows and explicit continuation; sync pagination external. | Malformed cursor or interrupted traversal cannot yield a complete verified financial history. |
| OVL-294 | XO-68, XO-97, XO-99 | LC-023, LC-041 | Consume verified actor evidence, not raw ingress assertions. | Identical forged headers across direct and gateway ingress cannot satisfy financial authorization. |
| OVL-295 | XO-75, XO-97, XO-99 | LC-023, LC-041 | Bind target Book to operation evidence; invitation exceptions external. | Header and path scope disagreement cannot authorize posting to either unintended Book. |
| OVL-296 | XO-94, XO-99 | LC-023, LC-041 | No API cursor implementation in Core; require scope and snapshot binding for supplied history evidence. | A cursor from another Book cannot establish completeness of the target financial history. |
| OVL-297 | XO-94, XO-99, XO-109 | LC-023, LC-041 | Return typed redacted financial errors; public envelope and protected diagnostics external. | Backend failure cannot leak credentials or private financial content through Core diagnostics. |
| OVL-298 | XO-94, XO-97, XO-99, XO-109 | LC-023 | Require declared persistence capabilities for authoritative commitment; backend selection external. | Read-only legacy storage cannot issue a valid authoritative financial commitment receipt. |
| OVL-299 | XO-94, XO-99, XO-109 | LC-023, LC-029 | Verify complete historical commitments and restoration equivalence; export enumeration external. | A truncated large migration cannot qualify as complete even if its exported subset balances. |
| OVL-300 | XO-94, XO-97, XO-99, XO-109 | LC-023, LC-029 | Require verified recovery and explicit activation evidence; migration lifecycle external. | Failure before verification leaves destination nonauthoritative and preserves original financial history. |



## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-01:** Common Money is arbitrary precision; six decimal places constrain the active interchange profile only. Legacy ten-place float behavior is historical, not new posting authority. Acceptance: Reject nonzero seventh fractional digit at old wire boundary; preserve exact internal value and historical bytes.
- **SC-02:** Currency identity includes version and denomination; exact rational subdivision metadata does not authorize a second Money representation. Nonterminating decimal conversion requires explicit approved policy. Acceptance: A redenomination or one-third subdivision cannot silently change committed amount or currency.
- **SC-03:** Allocation residual is an explicit conserved component, not an unrecorded tolerance. If posted, it must be included exactly once in the complete effect set. Acceptance: Reject allocations whose rounded parts plus authorized residual do not equal the original.
- **SC-04:** Full reversal matches original line multiset with exchanged sides and atomic uniqueness. Partial reversal remains conditional; compensation is a new authorized operation. Acceptance: Two concurrent full reversals cannot both commit; aggregated lines cannot substitute for exact multiplicity.
- **SC-05:** Validation certificate binds intent and preconditions, not durability. Only authoritative persistence execution can supply durable receipt evidence; Core verifies its binding. Acceptance: Crash after validation but before persistence must not return committed status.
- **SC-06:** Unknown outcome is not rejection. Retry requires authoritative outcome resolution or atomic idempotency enforcement; receipt disclosure requires current authorization. Acceptance: Lost response plus revoked actor must not duplicate effects or disclose receipt.
- **SC-07:** Standalone offline authority is distinct from provisional shared-scope processing. Finality requires evidence under the applicable authority and participant protocol. Acceptance: Partitioned stale epoch cannot produce final shared-scope commitment.
- **SC-08:** Effective date and recording order are independent. Arbitrary reporting windows do not imply permission to post into a protected period. Acceptance: Backdated adjustment changes applicable report view without rewriting prior recording order.
- **SC-09:** Digest validity, completeness, trusted anchor and activation are distinct claims. Core verifies evidence; external recovery owns restoration and activation. Acceptance: Valid digest of incomplete history cannot establish complete trusted recovery.
- **SC-10:** Resource exhaustion is explicit incomplete verification, not success. Resume binds prior coverage, profile, scope and cumulative budget. Acceptance: Resuming after exhaustion cannot reset cumulative accounting or skip unchecked records.
- **SC-11:** Identity, access and protective policy decisions are external authoritative evidence. Core binds evidence to operation and scope; it does not infer permission from balanced entries. Acceptance: Valid balanced journal with mismatched scope or stale authorization refuses commitment eligibility.
- **SC-12:** Independent verification is not a competing production writer. Design traceability and proposed scenarios are not executable evidence or D4 qualification. Acceptance: Missing backend fault-injection results block D4 even if every design identifier is mapped.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-13 — Validated types:** Public raw inputs and decoded evidence are untrusted; only the canonical validator constructs a validated posting. Private fields and controlled constructors preserve bindings; deserialization must revalidate, not restore authority. Acceptance: Attempt to deserialize a forged validated posting or mutate its amount after validation; neither can yield a usable plan. (Main design: 41.1–41.3; 12–13; 75.)
- **SC-14 — Shared type ownership:** Common owns Money, shared identifiers and primitive versions; Core owns ledger-specific semantic wrappers and predicates. Wrappers preserve exact values and do not introduce independent monetary arithmetic or identity generation. Acceptance: Round-trip a large exact amount and typed identifier through Core without conversion to float or a second monetary representation. (Main design: 14; 41; 44; XO-01.)
- **SC-15 — Commitment interface:** Pure preparation binds the validated effect set and expected state. Database executes the complete plan atomically; receipt verification checks evidence rather than minting a receipt. Final signature names remain subject to consumer review. Acceptance: A caller with only a prepared plan cannot obtain a committed outcome without authoritative persistence evidence. (Main design: 41.2; 75; 83.)
- **SC-16 — Dependency direction:** Core cannot import Services, Database, domains, Platform or Application, directly or through transitive dependencies. Services database exception does not propagate to Core. Proposed Common specialists require classification approval. Acceptance: Reject a resolved Core dependency graph that reaches Database through an intermediate helper or enabled feature. (Main design: 44; 84–85; ADR-002/003/009.)
- **SC-17 — Canonical schema ownership:** Common supplies generic encoding primitives, Core specifies financial commitment schema, Wire maps transport. Transport normalization cannot alter committed semantics or substitute transport bytes for historical commitment bytes. Acceptance: Different transport encodings of equivalent inputs yield the same commitment under the same profile; historical bytes remain verifiable. (Main design: 21; 35; 41.3.)
- **SC-18 — Version dispatch:** Select canonicalization and hash rules by explicit supported historical profile; do not fall back to current rules on unknown versions. Preserve meaningful order, multiplicity and absent/null distinctions as specified by that profile. Acceptance: Unknown profile refuses verification; reordered meaningful movements cannot pass by accidental sorting. (Main design: 21; 22; 60; 65.)
- **SC-19 — Error propagation:** Core exposes typed deterministic failures; Wire and Application map them to the existing error envelope without losing refusal, incomplete verification or uncertain commitment semantics. Proposed codes require existing convention review. Acceptance: A backend timeout after possible commit is not mapped to definite rejection or successful commitment. (Main design: 36; 41.3; ADR-004.)
- **SC-20 — Concurrency interface:** Plan binds all financial read dependencies and effect set; persistence protects them through invariant-preserving isolation. Core specifies predicates, not locks or MVCC. Fresh context is required when dependencies change. Acceptance: Concurrent period closure and posting cannot both succeed in an ordering that violates period eligibility. (Main design: 24; 25; 83.)
- **SC-21 — Retry and resource interface:** Runtime owns scheduling and cancellation; Core receives explicit deterministic budgets and context. Retry equivalence uses the canonical idempotency predicate. Cancellation does not establish rollback or reset cumulative verification budget. Acceptance: Cancel after possible commit, retry same identity and resolve outcome without duplicate effects or falsely reporting rollback. (Main design: 13; 24; 32; 41.)
- **SC-22 — Trust boundary:** External identity and policy decisions are evidence bound to actor, operation, scope and applicable revision. Core does not implement policy evaluation; Application and persistence enforce authoritative context and commit-time conditions. Acceptance: A valid decision for another operation or obsolete authority revision cannot authorize this plan. (Main design: 28; 42.4; 77.)
- **SC-23 — Verification interface:** Verification report distinguishes checked range, completeness, predicate results and independent trust. A valid partial proof or digest cannot imply full history coverage; read errors must propagate rather than terminate iteration as success. Acceptance: Inject a read failure between valid records; report incomplete or error, never complete verified history. (Main design: 34; 41.1; 64.)
- **SC-24 — Consumer migration:** Existing facades remain historical compatibility surfaces until approved migration. No new authoritative float path; breaking changes require approved version and consumer transition. Verify actual consumers before choosing final signatures. Acceptance: Legacy input cannot bypass exact validation; incompatible change without version and consumer evidence blocks release. (Main design: 41.3; 35; 65; ADR-004.)
- **SC-25 — Single implementation ownership:** Historical alias paths preserve obligations but are not additional physical implementations. Facades delegate to canonical predicates; independent test oracles are not production authorities. Acceptance: Architecture and call-path review finds two production balance or reversal predicates; qualification fails even if outputs agree on samples. (Main design: 87; 88.14–88.18; 85.)
- **SC-26 — Diagnostics boundary:** Core returns safe structured diagnostic values and stable semantic categories; external monitoring owns collection and alerts. Detailed evidence disclosure requires external authorization; no raw confidential journal in public errors. Acceptance: Trigger cross-scope validation failure and inspect public error and telemetry for leaked financial data. (Main design: 36; 28; 42.)


## Physical responsibility uniqueness — section 88.41

- **SC-27:** `posting/batch/dependencies.rs` / `transaction/dependencies.rs`. Consolidate delegation-only path. Batch supplies its dependency graph to the canonical graph validator; preserve batch scope and cycle rejection. Acceptance (pending): A cyclic batch fails through the same predicate as a cyclic transaction.
- **SC-28:** `transaction/effect.rs` / `posting/effect.rs`. Consolidate delegation-only path. Transaction envelope references the canonical exact financial effect; no second effect type or arithmetic. Acceptance (pending): A substituted effect cannot pass transaction binding; exact amount survives without conversion.
- **SC-29:** `posting/verification/receipt_binding.rs` / `transaction/verification/outcome.rs`. Consolidate delegation-only path. Posting supplies expected intent and effects to canonical outcome verification; never infer durability from preparation. Acceptance (pending): Receipt for a different effect set or scope fails.
- **SC-30:** `transaction/idempotency/receipt_binding.rs` / `transaction/verification/outcome.rs`. Retain distinct composition candidate: bind prior outcome to original operation and payload using canonical receipt verification; do not implement receipt checks again. Acceptance (pending): Valid receipt for a different operation fails retry equivalence.
- **SC-31:** `posting/provenance.rs` / `transaction/provenance.rs`. Retain pending type review: posting binds source recognition evidence; transaction binds envelope-level authority and operation provenance. Shared fields must reuse types; no independent authority engine. Acceptance (pending): Correct transaction authority with substituted source evidence fails posting binding.
- **SC-32:** `recovery_contracts/snapshot_verification.rs` / `persistence_contracts/snapshot_contract.rs`. Retain composition candidate only for recovery-specific history coverage and snapshot linkage; delegate snapshot predicates. Do not equate a valid snapshot with activation eligibility. Acceptance (pending): Valid snapshot with missing subsequent history cannot establish complete recovery.
- **SC-33:** `resource_management/streaming_budget.rs` / `resource_management/consumption.rs`. Retain streaming composition candidate: cumulative accounting across chunks uses one consumption mechanism; no separate resettable budget. Acceptance (pending): Split identical work into chunks; total consumption and exhaustion semantics remain equivalent.
- **SC-34:** `resource_management/verification.rs` / `verification/completeness.rs`. Retain resource-specific evidence predicate; completeness composes its result with history and requested coverage, not a second resource counter. Acceptance (pending): Work within budget but missing records cannot be declared complete.
- **SC-35:** `canonicalisation/verification.rs` / `canonicalisation/encoding.rs`. Retain verification composition for supplied historical bytes; use canonical versioned encoding and compare evidence without independent serializer. Acceptance (pending): Unknown historical format or changed meaningful ordering cannot pass.
- **SC-36:** `verification/recovery_verifier.rs` / `recovery_contracts/activation_verification.rs`. Retain portable recovery composition distinct from activation gate, as in 88.18; reuse all canonical predicates. Acceptance (pending): Portable verification succeeds for requested coverage but activation is refused when authority evidence is absent.
- **SC-37:** `verification/scope_verifier.rs` / `invariants/scope/cross_scope.rs`. Retain scope composition across book, organisation, account and cross-scope predicates; never treat cross-scope check alone as complete. Acceptance (pending): Substituted account within otherwise valid organisation and book fails.
- **SC-38:** `verification/evidence_bundle_verifier.rs` / `verification/report.rs`. Retain orchestration candidate; report is result model, not independent verifier. Dispatch requested guarantees to canonical predicates and preserve incomplete results. Acceptance (pending): One successful proof cannot mask an unsupported requested guarantee.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-39:** `src/monetary/rounding/conservation.rs` / `src/monetary/conservation.rs`. Consolidate delegation-only path; rounding evidence retains policy and residual binding, but exact conservation is checked by the canonical predicate. Acceptance (pending): A residual omitted from rounded allocations fails exact conservation.
- **SC-40:** `src/monetary/sign.rs` / `src/invariants/double_entry/line_structure.rs`. Retain only as composition candidate if a monetary profile requires sign interpretation distinct from conventional debit/credit; conventional line structure and non_negative predicates remain authoritative. Acceptance (pending): A negative debit cannot become valid through an alternative sign interpretation.
- **SC-41:** `src/journal/identity.rs` / `src/invariants/identity/journal_identity.rs`. Retain composition candidate only for journal envelope identity and source/line bindings; reuse canonical identity checks. Acceptance (pending): Duplicate line identity fails even with a unique journal identity.
- **SC-42:** `src/accounting_constraints/verification.rs` / `src/accounting_constraints/evaluation.rs`. Retain reporting boundary only if it adds evidence coverage distinct from evaluation; evaluation owns predicate composition and unknown constraint refusal. Acceptance (pending): An unsupported recognition constraint cannot be reported verified.
- **SC-43:** `src/concurrency_contracts/write_effects.rs` / `src/posting/effect_set.rs`. Retain only for concurrency-specific write footprint and dependency binding; no second effect set or plan. Acceptance (pending): A changed write footprint invalidates the expected-state evidence.
- **SC-44:** `src/persistence_contracts/predecessor_requirements.rs` / `src/integrity/history/predecessor.rs`. Retain backend obligation boundary for atomic predecessor protection; delegate actual predecessor comparison. Acceptance (pending): A valid predecessor at preparation but stale at commit must conflict.
- **SC-45:** `src/distributed_contracts/fencing_requirements.rs` / `src/concurrency_contracts/fencing.rs`. Retain only for distributed authority and participant applicability; fence comparison uses canonical concurrency predicate. Acceptance (pending): An obsolete authority epoch cannot establish distributed finality.
- **SC-46:** `src/offline_contracts/duplicate_equivalence.rs` / `src/transaction/idempotency/duplicate_equivalence.rs`. Consolidate delegation-only path; offline origin binding supplies canonical scoped identity and payload, without redefining equivalence. Acceptance (pending): Same offline operation with changed payload is conflicting reuse, not a retry.
- **SC-47:** `src/offline_contracts/history_segment.rs` / `src/distributed_contracts/replication/segment_contract.rs`. Consolidate delegation-only path; offline transport references canonical segment contract and separately supplies authority and origin evidence. Acceptance (pending): An imported segment with a missing boundary cannot become complete by offline relabeling.
- **SC-48:** `src/offline_contracts/local_ledger_identity.rs` / `src/distributed_contracts/ledger_identity.rs`. Consolidate delegation-only path; permanent lineage is unchanged by device or connectivity transition. Acceptance (pending): Reconnection cannot silently substitute a new lineage identity.
- **SC-49:** `src/offline_contracts/conflict_classification.rs` / `src/concurrency_contracts/conflict_classification.rs`. Retain composition candidate only for combining canonical concurrency and divergent-history categories with offline authority status; no independent conflict resolver. Acceptance (pending): A divergent committed branch cannot be resolved by treating it as a stale draft.
- **SC-50:** `src/offline_contracts/replica_identity.rs` / `src/distributed_contracts/replica_reference.rs`. Consolidate delegation-only path; device identity and delegated authority remain distinct evidence from replica reference. Acceptance (pending): A valid replica reference alone cannot authorize posting.


## Portable, recovery and integrity ownership — section 88.43

- **SC-51:** `src/interoperability/history_segment.rs` / `src/distributed_contracts/replication/segment_contract.rs`. Consolidate. Portable envelope references canonical segment; preserve declared coverage and boundary evidence. Acceptance (pending): A missing predecessor fails portable and replication verification alike.
- **SC-52:** `src/interoperability/migration_equivalence.rs` / `src/compatibility/verification.rs`. Consolidate. Use canonical pre/post migration comparison; portable transport supplies evidence without a second equivalence algorithm. Acceptance (pending): Equal totals with changed record identity fail equivalence.
- **SC-53:** `src/compatibility/version_negotiation.rs` / `src/interoperability/version_negotiation.rs`. Consolidate. One pure compatibility selection rule; transport negotiation remains external and historical verification uses recorded version. Acceptance (pending): Unsupported version cannot silently downgrade.
- **SC-54:** `src/verification/recovery_verifier.rs` / `src/recovery_contracts/activation_verification.rs`. Consolidate. Route activation requests to canonical activation checks; general recovery requests compose recovery predicates through verification entry point, not activation alone. Acceptance (pending): Valid backup without complete replay cannot authorize activation.
- **SC-55:** `src/compatibility/legacy_hash_chain.rs` / `src/integrity/hash_chains/legacy.rs`. Consolidate. Historical format implementation owns original hash semantics; compatibility facade only if consumer evidence warrants it. Acceptance (pending): Legacy bytes verify under recorded version, never rewritten current encoding.
- **SC-56:** `src/verification/scope_verifier.rs` / `src/invariants/scope/cross_scope.rs`. Consolidate. Dispatch requested scope checks to canonical book, organisation, account and cross-scope predicates; preserve coverage reporting at verification entry point. Acceptance (pending): Matching account identifier in a different Book fails.
- **SC-57:** `src/reconciliation_contracts/balance_evidence.rs` / `src/balance_integrity/verification.rs`. Retain conditional. Reconciliation binds external observation and cutoff to verified ledger balance; canonical balance verification owns arithmetic. Acceptance (pending): Equal balances at different cutoffs cannot establish reconciliation.
- **SC-58:** `src/security_contracts/integrity_requirements.rs` / `src/integrity/commitment.rs`. Retain conditional. Security supplies required evidence profile; commitment verification owns digest semantics; neither substitutes authorization for integrity. Acceptance (pending): Authentic authorization with altered committed bytes fails.
- **SC-59:** `src/performance/streaming_commitments.rs` / `src/integrity/hash_chains/verification.rs`. Retain conditional. Streaming composition must preserve versioned ordering and cumulative resource budget; no alternative hash predicate. Acceptance (pending): Chunk boundary changes cannot change verification result for identical ordered history.
- **SC-60:** `src/performance/incremental_verification.rs` / `src/verification/completeness.rs`. Retain conditional. Reuse prior verified coverage only with matching immutable reference and version; completeness remains canonical. Acceptance (pending): Changed head invalidates stale coverage claim.
- **SC-61:** `src/diagnostics/error_codes.rs` / `src/foundation/errors.rs`. Retain conditional. Stable diagnostic mapping may be separate from typed error representation; no second error taxonomy with contradictory outcomes. Acceptance (pending): Incomplete evidence cannot map to successful verification.
- **SC-62:** `src/recovery_contracts/backup_manifest_binding.rs` / `src/interoperability/integrity_manifest.rs`. Retain conditional. Bind backup manifest to restoration scope and trusted history; reuse integrity manifest types and checks. Acceptance (pending): Manifest from another lineage cannot establish restoration eligibility.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

Test each gate’s negative scenario and verify canonical predicate reuse; compare optimized and reference outcomes. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Use independently established expected results across implementations. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Test approved public facades without internal bypass helpers. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Exercise approved public interfaces and forged evidence rejection. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Exercise old/new interfaces and cross-backend exact outcomes. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Distinct tests require independent expected outcomes and negative coverage. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Develop conformance tests alongside subjects. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 63 distinct explicit Rust/JSON path references: 52 canonical and 11 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes executable conformance and negative cases to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
