# Economic Events — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Occurrence representation and identity. Domain lifecycle, Platform Events delivery, ledger commitment.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-56 | Economic events | OVL-056 | LC-022, LC-023, LC-024 | Own occurrence representation; domains own lifecycle and Platform Events delivery. | Bind occurrence identity to operation and effect set; delivery acknowledgement is not commitment. | Duplicate event delivery cannot duplicate journal effects; event occurrence alone is not a receipt. |

## Acceptance counterexample

Delivery acknowledgement cannot establish financial commitment.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-056 — Economic events

- Priority: P1 (provisional).
- Evidence: Common Economic Events and Platform Events design scope.
- Proposed reconciliation and destination: Common occurrence representation; domain lifecycle; Events delivery; Ledger Core financial integrity.
- Design rewrite keys: `common/economic_events`, `platform/events`, `kernel/ledger-core`, `accounting`.
- Future implementation acceptance: Separate event occurrence, delivery and financial commitment.
- Status: design pending; implementation deferred.


## Next qualification

Retrieve original design, reconcile every clause, qualify nested file ownership, dependencies, public types, migration and independent tests. No physical source inventory is approved.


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

## Batch 4 — detailed economic_events contracts

Ledger boundary: XO-56. Proposed semantic module families relative to this component; not physical source approval.

### EE-01 — `identity/occurrence/`

**Responsibility:** Stable occurrence identity scoped to originating authority; distinguish occurrence from delivery and ledger operation.

**Acceptance counterexample:** Redelivery cannot create a new occurrence identity.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### EE-02 — `taxonomy/kinds/`

**Responsibility:** Extensible versioned economic event vocabulary; Classification owns generic schemes.

**Acceptance counterexample:** Unknown event kind remains explicit, never mapped silently.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### EE-03 — `facts/resources/`

**Responsibility:** Represent parties, resources, quantities and monetary facts with provenance; domains own fact validity.

**Acceptance counterexample:** Absent amount cannot become zero.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### EE-04 — `temporal/occurrence/`

**Responsibility:** Distinguish occurrence, effective, observation and recording times using Calendar and root primitives.

**Acceptance counterexample:** Late observation cannot rewrite occurrence time.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### EE-05 — `relationships/causality/`

**Responsibility:** Represent causal, correction and correlation references; ledger owns commitment causality verification.

**Acceptance counterexample:** Correlation alone cannot prove causal dependency.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### EE-06 — `evidence/provenance/`

**Responsibility:** Bind source references, schema editions and uncertainty; no authentication or trust decision.

**Acceptance counterexample:** Unverified source cannot be marked authoritative.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### EE-07 — `effects/references/`

**Responsibility:** Reference intended economic effects without generating postings; Accounting determines recognition and ledger owns atomic effects.

**Acceptance counterexample:** Delivery acknowledgement cannot prove durable financial commitment.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

**Qualification:** All acceptance obligations are proposed and unexecuted. Original specialist clauses must be recovered before replacement.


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

#### OVL-004 — Procurement and Purchases

- Common interfaces: contracts, economic_events, common.
- Proposed obligation: Supply agreement revision and fulfilment occurrence references with stable identifiers.
- External ownership and acceptance: Procurement/Purchases/Contracts/Payables/Inventory retain lifecycles; test distinct order and receipt identities.
- Original master acceptance: One order lifecycle and explicit fulfilment contracts.

#### OVL-005 — Transport and Logistics

- Common interfaces: units, economic_events, common.
- Proposed obligation: Represent distance, duration and trip/consignment references without equating them.
- External ownership and acceptance: Transport and Logistics own distinct lifecycles; test one trip carrying multiple consignments.
- Original master acceptance: No duplicate trip or consignment authority.

#### OVL-030 — Automation and Workflow

- Common interfaces: common, economic_events.
- Proposed obligation: Provide operation identifiers and occurrence references, not execution receipts.
- External ownership and acceptance: Automation/Workflow own execution; test occurrence alone cannot certify compensation.
- Original master acceptance: Actual execution evidence; no simulated compensation success.

#### OVL-040 — Bad debts

- Common interfaces: common, economic_events.
- Proposed obligation: Provide opaque operation identity and occurrence references.
- External ownership and acceptance: Receivables/Accounting/ledger own writeoff and commitment; test distinct same-day operations remain distinct.
- Original master acceptance: Operation identity not debtor/day; verified writeoff and recovery commitment.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-096 — Event and webhook subscriptions

- Common interfaces: common, economic_events.
- Proposed obligation: Supply canonical byte and digest primitives and occurrence references.
- External ownership and acceptance: Events and Webhooks own delivery; test occurrence identity distinct from delivery identity.
- Original master acceptance: One external delivery lifecycle; preserve shared signing.

#### OVL-097 — Durable events

- Common interfaces: common, economic_events.
- Proposed obligation: Supply operation and event identifiers with versioned encoding.
- External ownership and acceptance: Database and Events own outbox; test identifier cannot prove atomic publication.
- Original master acceptance: Commit and event atomicity; recover delivery after outage; durable acknowledgements.

#### OVL-100 — Notification semantics

- Common interfaces: classification, economic_events.
- Proposed obligation: Supply versioned event taxonomy and occurrence references.
- External ownership and acceptance: Notifications owns communication; test classification does not imply threshold breach.
- Original master acceptance: Correct event classification; domain thresholds not transport policy.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-117 — Automation action binding and enforcement

- Common interfaces: common, economic_events.
- Proposed obligation: Provide distinct operation, actor and occurrence identifiers.
- External ownership and acceptance: Automation owns execution; identifier alone cannot prove authorization.
- Original master acceptance: Every action has typed input, authenticated execution identity, scoped permission, durable operation identity and structured outcome; unsupported actions fail explicitly. Actual enforcement path remains to verify.

#### OVL-152 — Provision recognition evidence

- Common interfaces: contracts, economic_events, financial_math, statistics, common.
- Proposed obligation: Provide obligation references, dated facts, discounting and uncertainty inputs.
- External ownership and acceptance: Accounting owns provision recognition; missing probability or obligation evidence remains indeterminate.
- Original master acceptance: Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts.

#### OVL-163 — Universal financial operation identity

- Common interfaces: common, economic_events.
- Proposed obligation: Provide canonical encoding and distinct operation and occurrence identities.
- External ownership and acceptance: Application and Database own durable idempotency; changed payload must not be equivalent retry.
- Original master acceptance: Exercise every financial source, concurrent duplicates, changed payloads and restart after commit; no duplicate economic effect.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-167 — Atomic business operation and durable receipt

- Common interfaces: common, economic_events.
- Proposed obligation: Distinguish operation identity, occurrence identity and evidence references.
- External ownership and acceptance: Database owns atomic outcomes; no identifier proves durable success.
- Original master acceptance: Inject failures before and after each durable boundary; recover without partial recognised transactions or duplicate events; reconcile unknown commit outcomes.

#### OVL-178 — Ledger lifecycle versus workflow authority

- Common interfaces: common, economic_events.
- Proposed obligation: Represent occurrence and transition references without executing lifecycle transitions.
- External ownership and acceptance: Workflow and ledger-core retain distinct authority; generic transition cannot post.
- Original master acceptance: Each transition has one authority and durable evidence; no generic state transition can bypass posting invariants.

#### OVL-201 — Autonomous reporting and pending financial effects

- Common interfaces: common, calendar, economic_events.
- Proposed obligation: Provide effective dates, exact amounts and occurrence references.
- External ownership and acceptance: Accounting owns continuous reporting; provisional effects must remain distinguishable.
- Original master acceptance: Reports before close are correct at a stated revision; missing policy refuses posting; provisional figures disclose pending effects.

#### OVL-208 — External payment records and POS scope

- Common interfaces: common, economic_events.
- Proposed obligation: Provide external payment occurrence references and exact amounts.
- External ownership and acceptance: Payments and Accounting own records; Common must not execute settlement or custody.
- Original master acceptance: No custody or settlement execution introduced; external payment evidence and accounting receipts remain traceable.


Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-237 — Opening balance lifecycle and durable uniqueness

- Common interfaces: common, economic_events.
- Proposed obligation: Provide scoped opening occurrence and operation identities.
- External ownership and acceptance: Accounting and Database own uniqueness; retry identity alone cannot prove completion.
- Original master acceptance: Concurrent opening attempts yield one effect; retry returns original receipt; corrections use authorised journal entries.

#### OVL-249 — Encrypted replication is not journal commitment

- Common interfaces: common, economic_events.
- Proposed obligation: Distinguish occurrence, transport envelope and financial operation references.
- External ownership and acceptance: Offline Sync and Database own distinct receipts; transport acknowledgement is not posting.
- Original master acceptance: Test replay, changed payload under same identity, revoked device, conflicting financial operations and distinct sync versus posting receipts.


Remaining indirect findings: 40. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 12 — Indirect master findings, tranche 6

240 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-264 — Authoritative conflict classification

- Common interfaces: common, economic_events.
- Proposed obligation: Distinguish occurrence identity from declared effect category and transport receipt.
- External ownership and acceptance: Offline Sync and ledger-core classify protected effects; missing declarations cannot authorize posting.
- Original master acceptance: Mismatched or missing declarations cannot authorise financial mutation; encrypted replication acknowledgement never substitutes for financial commitment.


Remaining indirect findings: 0. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Batch 13 — Collective ownership and duplication elimination

Proposed controlling allocation for the retained working designs, not a source-level duplication audit. Consumer names denote semantic use, not Cargo dependencies. Root must not import specialist packages under R1; opaque references or caller-supplied evidence avoid reverse dependencies. Existing APIs and historical requirements remain until migration is verified. No original specialist design is replaced.

| Contract | Authority | Consumers | Responsibility | Nonduplication boundary | Required counterexample |
|---|---|---|---|---|---|
| CO-08 | classification | commodities financial_instruments economic_events standards | Generic scheme and mapping semantics | Specialists own their vocabulary and evidence, not independent crosswalk engines. | Broader mapping cannot be treated as exact equivalence. |
| CO-12 | contracts | financial_instruments economic_events actuarial | Generic contractual rights, obligations and revisions | Instrument-specific terms extend shared references; domain Contracts owns lifecycle. | Amendment retains original revision and evidence. |
| CO-14 | economic_events | contracts financial_instruments commodities | Economic occurrence semantics | No delivery queue, recognition decision or commitment receipt; reference effects only. | Duplicate delivery cannot create a second authoritative occurrence by itself. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-18 | classification | commodities financial_instruments economic_events | Generic crosswalk logic | mappings/crosswalk | Specialists own vocabulary; mapping is not business classification decision. | Partial mapping cannot become exact. |
| DA-22 | contracts | financial_instruments economic_events actuarial | Generic rights and obligations | terms/rights | Instrument-specific payoffs remain Financial Instruments. | Amendment preserves prior revision. |
| DA-23 | contracts | financial_instruments economic_events | Agreement revision lineage | amendments/lineage | No lifecycle approval or persistence in Common. | Novation links but does not overwrite original. |
| DA-25 | economic_events | contracts financial_instruments commodities | Occurrence identity and causal links | relationships/causality | Root supplies IDs; Platform Events owns delivery; ledger owns commitments. | Redelivery cannot establish new occurrence or receipt. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/economic_events/effects/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/economic_events/effects/references.rs` | EE-07 — Reference intended economic effects without generating postings; Accounting determines recognition and ledger owns atomic effects. |
| `src/economic_events/evidence/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/economic_events/evidence/provenance.rs` | EE-06 — Bind source references, schema editions and uncertainty; no authentication or trust decision. |
| `src/economic_events/facts/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/economic_events/facts/resources.rs` | EE-03 — Represent parties, resources, quantities and monetary facts with provenance; domains own fact validity. |
| `src/economic_events/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/economic_events/identity/occurrence.rs` | EE-01 — Stable occurrence identity scoped to originating authority; distinguish occurrence from delivery and ledger operation. |
| `src/economic_events/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/economic_events/relationships/causality.rs` | EE-05 — Represent causal, correction and correlation references; ledger owns commitment causality verification. |
| `src/economic_events/relationships/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/economic_events/taxonomy/kinds.rs` | EE-02 — Extensible versioned economic event vocabulary; Classification owns generic schemes. |
| `src/economic_events/taxonomy/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/economic_events/temporal/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/economic_events/temporal/occurrence.rs` | EE-04 — Distinguish occurrence, effective, observation and recording times using Calendar and root primitives. |
| `test_vectors/economic_events/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/economic_events/contracts.rs` | Positive, negative and boundary cases for EE-01, EE-02, EE-03, EE-04, EE-05, EE-06, EE-07. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Specify occurrence identity, causality and evidence without inventing financial effects. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/economic_events/OCCURRENCE-SEMANTICS.md`
- `src/economic_events/effects/mod.rs`
- `src/economic_events/effects/references.rs`
- `src/economic_events/evidence/mod.rs`
- `src/economic_events/evidence/provenance.rs`
- `src/economic_events/facts/mod.rs`
- `src/economic_events/facts/resources.rs`
- `src/economic_events/identity/mod.rs`
- `src/economic_events/identity/occurrence.rs`
- `src/economic_events/mod.rs`
- `src/economic_events/relationships/causality.rs`
- `src/economic_events/relationships/mod.rs`
- `src/economic_events/taxonomy/kinds.rs`
- `src/economic_events/taxonomy/mod.rs`
- `src/economic_events/temporal/mod.rs`
- `src/economic_events/temporal/occurrence.rs`
- `test_vectors/economic_events/vectors.json`
- `tests/economic_events/contracts.rs`


## Batch 23 — individual specialist source contracts

### FC-294 — `src/economic_events/effects/mod.rs`

- **Responsibility:** Declare and curate economic_events/effects module
- **Inputs:** Qualified child declarations: src/economic_events/effects/references.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/effects/references.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-295 — `src/economic_events/effects/references.rs`

- **Responsibility:** Reference proposed or observed effects
- **Inputs:** Occurrence ID, effect ID, status, evidence
- **Outputs:** Typed effect reference
- **Invariant:** No ledger receipt fabrication
- **Failure:** Missing occurrence or contradictory status
- **Semantic prerequisite:** identity/occurrence.rs
- **Acceptance:** Proposed effect not committed

### FC-296 — `src/economic_events/evidence/mod.rs`

- **Responsibility:** Declare and curate economic_events/evidence module
- **Inputs:** Qualified child declarations: src/economic_events/evidence/provenance.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/evidence/provenance.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-297 — `src/economic_events/evidence/provenance.rs`

- **Responsibility:** Bind occurrence source evidence
- **Inputs:** Source ID, digest, acquisition context, revision
- **Outputs:** Provenance reference
- **Invariant:** Digest not truth or authorization
- **Failure:** Missing source or digest mismatch
- **Semantic prerequisite:** Common cryptography
- **Acceptance:** Conflicting observations retained

### FC-298 — `src/economic_events/facts/mod.rs`

- **Responsibility:** Declare and curate economic_events/facts module
- **Inputs:** Qualified child declarations: src/economic_events/facts/resources.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/facts/resources.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-299 — `src/economic_events/facts/resources.rs`

- **Responsibility:** Describe resource changes
- **Inputs:** Resource ID, quantity, unit, direction, parties
- **Outputs:** Typed resource fact
- **Invariant:** No accounting recognition
- **Failure:** Missing unit or ambiguous direction
- **Semantic prerequisite:** Units; identity/occurrence.rs
- **Acceptance:** Physical movement not automatically expense

### FC-300 — `src/economic_events/identity/mod.rs`

- **Responsibility:** Declare and curate economic_events/identity module
- **Inputs:** Qualified child declarations: src/economic_events/identity/occurrence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/identity/occurrence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-301 — `src/economic_events/identity/occurrence.rs`

- **Responsibility:** Identify economic occurrence
- **Inputs:** Namespace, occurrence ID, source reference
- **Outputs:** Stable occurrence reference
- **Invariant:** Not ledger idempotency authority
- **Failure:** Conflicting identity binding
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Two identical amounts may be distinct occurrences

### FC-302 — `src/economic_events/mod.rs`

- **Responsibility:** Declare and curate economic_events module
- **Inputs:** Qualified child declarations: src/economic_events/effects/mod.rs, src/economic_events/evidence/mod.rs, src/economic_events/facts/mod.rs, src/economic_events/identity/mod.rs, src/economic_events/relationships/mod.rs, src/economic_events/taxonomy/mod.rs, src/economic_events/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/effects/mod.rs; src/economic_events/evidence/mod.rs; src/economic_events/facts/mod.rs; src/economic_events/identity/mod.rs; src/economic_events/relationships/mod.rs; src/economic_events/taxonomy/mod.rs; src/economic_events/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-303 — `src/economic_events/relationships/causality.rs`

- **Responsibility:** Describe causal relationships
- **Inputs:** Occurrence IDs, relation, evidence
- **Outputs:** Typed causal graph
- **Invariant:** Temporal order alone not causation
- **Failure:** Dangling edge or causal cycle
- **Semantic prerequisite:** identity/occurrence.rs
- **Acceptance:** Later observation may describe earlier cause

### FC-304 — `src/economic_events/relationships/mod.rs`

- **Responsibility:** Declare and curate economic_events/relationships module
- **Inputs:** Qualified child declarations: src/economic_events/relationships/causality.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/relationships/causality.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-305 — `src/economic_events/taxonomy/kinds.rs`

- **Responsibility:** Resolve versioned event kind
- **Inputs:** Scheme, edition, kind ID
- **Outputs:** Qualified event classification
- **Invariant:** No automatic journal mapping
- **Failure:** Unknown kind or edition
- **Semantic prerequisite:** Classification
- **Acceptance:** New kind extensible without hardcoded enum

### FC-306 — `src/economic_events/taxonomy/mod.rs`

- **Responsibility:** Declare and curate economic_events/taxonomy module
- **Inputs:** Qualified child declarations: src/economic_events/taxonomy/kinds.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/taxonomy/kinds.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-307 — `src/economic_events/temporal/mod.rs`

- **Responsibility:** Declare and curate economic_events/temporal module
- **Inputs:** Qualified child declarations: src/economic_events/temporal/occurrence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/temporal/occurrence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-308 — `src/economic_events/temporal/occurrence.rs`

- **Responsibility:** Represent occurrence and knowledge times
- **Inputs:** Effective interval, observed time, recorded time
- **Outputs:** Temporal evidence
- **Invariant:** No ledger ordering inferred
- **Failure:** Invalid interval or missing required time
- **Semantic prerequisite:** Common temporal
- **Acceptance:** Late recording preserves effective date


## Batch 26 — Supporting file contracts

### FC-476 — `specifications/economic_events/OCCURRENCE-SEMANTICS.md`

- **Responsibility:** Maintain normative design for OCCURRENCE-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects

### FC-477 — `test_vectors/economic_events/vectors.json`

- **Responsibility:** Portable independent oracle dataset for economic_events
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects

### FC-478 — `tests/economic_events/contracts.rs`

- **Responsibility:** Execute economic_events positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `economic_events` has 18 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 28 — Semantic traceability supplement

Component-qualified identifiers disambiguate earlier local contract IDs from collective ownership IDs. Exact candidate path matches are proposed implementation anchors, not evidence of source equivalence. Original requirements and counterexamples remain controlling.

| Contract | Candidate path | FC | Original responsibility | Acceptance obligation |
|---|---|---|---|---|
| economic_events:EE-01 | `src/economic_events/identity/occurrence.rs` | FC-301 | Stable occurrence identity scoped to originating authority; distinguish occurrence from delivery and ledger operation. | Redelivery cannot create a new occurrence identity. |
| economic_events:EE-02 | `src/economic_events/taxonomy/kinds.rs` | FC-305 | Extensible versioned economic event vocabulary; Classification owns generic schemes. | Unknown event kind remains explicit, never mapped silently. |
| economic_events:EE-03 | `src/economic_events/facts/resources.rs` | FC-299 | Represent parties, resources, quantities and monetary facts with provenance; domains own fact validity. | Absent amount cannot become zero. |
| economic_events:EE-04 | `src/economic_events/temporal/occurrence.rs` | FC-308 | Distinguish occurrence, effective, observation and recording times using Calendar and root primitives. | Late observation cannot rewrite occurrence time. |
| economic_events:EE-05 | `src/economic_events/relationships/causality.rs` | FC-303 | Represent causal, correction and correlation references; ledger owns commitment causality verification. | Correlation alone cannot prove causal dependency. |
| economic_events:EE-06 | `src/economic_events/evidence/provenance.rs` | FC-297 | Bind source references, schema editions and uncertainty; no authentication or trust decision. | Unverified source cannot be marked authoritative. |
| economic_events:EE-07 | `src/economic_events/effects/references.rs` | FC-295 | Reference intended economic effects without generating postings; Accounting determines recognition and ledger owns atomic effects. | Delivery acknowledgement cannot prove durable financial commitment. |

## Batch 87 — Economic Events initial closure review

See `assurance/ECONOMIC-EVENTS-ORIGINAL-CLOSURE-REVIEW.md` under Common. Fresh original design blob 20cd9052b778ea455d540bd00769872ce47399e0; opening 14,000 characters reviewed. EE-01–07 candidate bindings retained; twelve proposed acceptance vectors; distinguish occurrence, transport, recognition and commitment. No new FC or dependency edges, no register status changes, no executable qualification. Initial specialist reviews 11/16; next Market Data.
