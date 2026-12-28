# Internationalisation — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Locale presentation and explicit parsing conventions. Currency and Calendar semantic authority.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-59 | Internationalisation | OVL-057 | LC-003, LC-016, LC-033, LC-044 | Own locale presentation; Currency and Calendar own semantic values. | Canonical financial bytes independent of locale; no presentation parser as commitment authority. | Locale switch changes display only; ambiguous decimal input requires explicit parsing before validation. |

## Acceptance counterexample

Locale switch cannot alter canonical financial bytes.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-057 — Internationalisation

- Priority: P2 (provisional).
- Evidence: Common design scope.
- Proposed reconciliation and destination: Internationalisation presentation; Currency and Calendar semantic values.
- Design rewrite keys: `common/internationalisation`, `common/currency`, `common/calendar`.
- Future implementation acceptance: Locale changes never alter authoritative values.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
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

## Batch 3 — detailed semantic module contracts

Proposed module families, not approved physical paths. Each contract requires typed errors, deterministic offline execution, explicit resource budgets and independent negative tests.

| ID | Module family | Responsibility | Contract data | Acceptance counterexample |
|---|---|---|---|---|
| B3-INTERNATIONALISATION-01 | `locale/identity/` | Canonical locale tags, explicit fallback chains and versioned data | LocaleRef, DataEdition | Unknown locale uses declared fallback or error, never implicit system locale |
| B3-INTERNATIONALISATION-02 | `numbers/formatting/` | Render exact decimal values with locale conventions and explicit display precision | Decimal, FormatPolicy | Display rounding never mutates Money |
| B3-INTERNATIONALISATION-03 | `numbers/parsing/` | Explicit locale, digit and grouping rules; reject ambiguous input | ParsePolicy, exact Decimal result | 1,234 cannot be interpreted without declared convention |
| B3-INTERNATIONALISATION-04 | `currency/presentation/` | Render currency symbols, names and disambiguating codes using Currency evidence | CurrencyRef, locale, display policy | Shared dollar symbol never determines currency identity |
| B3-INTERNATIONALISATION-05 | `dates/presentation/` | Render and parse dates using Calendar semantics and explicit calendar/zone | CalendarRef, locale, date evidence | Ambiguous date or DST time cannot silently resolve |
| B3-INTERNATIONALISATION-06 | `text/messages/` | Stable message keys, plural rules and Unicode-aware rendering; no canonical identifier mutation | MessageKey, typed arguments | Missing translation is explicit; no financial value substitution |
| B3-INTERNATIONALISATION-07 | `text/direction/` | Bidirectional display and safe handling of control characters at presentation boundary | DisplayText, direction policy | Visual reordering cannot change canonical identifier bytes |
| B3-INTERNATIONALISATION-08 | `compatibility/versions/` | Version locale data and parser policies; preserve historical canonical bytes | LocaleEdition, parser version | Locale update leaves canonical ledger digest unchanged |

Retained direct master anchors: OVL-057, OVL-107. Ledger boundary: XO-59. These are component-level trace links, not exhaustive per-clause equivalence.

### Qualification sequence

1. Recover original specialist design and reconcile each clause against these contracts.
2. Define protected reference constructors, edition resolution and typed unknown/ambiguous/unavailable errors.
3. Qualify physical module ownership and dependency direction; no duplicate registry or parser.
4. Test valid, malformed, ambiguous, superseded and missing evidence; compare historical replay before and after dataset updates.
5. Verify consumer migration and ledger canonical-byte invariance; require independent conformance before D4.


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

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-146 — Credential policy and algorithm migration

- Common interfaces: common, internationalisation.
- Proposed obligation: Provide explicit text encoding and algorithm identifiers without credential policy.
- External ownership and acceptance: Identity owns hashing and migration; normalization must not silently change legacy credential bytes.
- Original master acceptance: Legacy hashes migrate safely on verified authentication; Unicode and length behaviour explicit; resource exhaustion controlled; recovery cannot bypass required assurance.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 40. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 12 — Indirect master findings, tranche 6

240 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 0. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Batch 13 — Collective ownership and duplication elimination

Proposed controlling allocation for the retained working designs, not a source-level duplication audit. Consumer names denote semantic use, not Cargo dependencies. Root must not import specialist packages under R1; opaque references or caller-supplied evidence avoid reverse dependencies. Existing APIs and historical requirements remain until migration is verified. No original specialist design is replaced.

| Contract | Authority | Consumers | Responsibility | Nonduplication boundary | Required counterexample |
|---|---|---|---|---|---|
| CO-03 | currency | root market_data valuation internationalisation | Currency identity and denomination | Root holds opaque identity references without importing specialist registry; display symbols are not identity. | Reused code across two historical editions must not compare equal by code alone. |
| CO-10 | internationalisation | currency calendar classification | Locale presentation and parsing | Canonical encoding stays in root; labels never replace identity. | Changing locale cannot change canonical amount bytes. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-09 | currency | market_data internationalisation valuation | Currency code registries | identity/registry | Codes and symbols are aliases, not stable identity. | Reused historical code resolves only with edition/context. |
| DA-11 | currency | units internationalisation | Denomination rules | denomination/subdivision | Units cannot treat currency as freely convertible dimension. | Nondecimal subdivision preserves exact fraction. |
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
| `src/internationalisation/compatibility/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/internationalisation/compatibility/versions.rs` | B3-INTERNATIONALISATION-08 — Version locale data and parser policies; preserve historical canonical bytes |
| `src/internationalisation/currency/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/internationalisation/currency/presentation.rs` | B3-INTERNATIONALISATION-04 — Render currency symbols, names and disambiguating codes using Currency evidence |
| `src/internationalisation/dates/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/internationalisation/dates/presentation.rs` | B3-INTERNATIONALISATION-05 — Render and parse dates using Calendar semantics and explicit calendar/zone |
| `src/internationalisation/locale/identity.rs` | B3-INTERNATIONALISATION-01 — Canonical locale tags, explicit fallback chains and versioned data |
| `src/internationalisation/locale/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/internationalisation/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/internationalisation/numbers/formatting.rs` | B3-INTERNATIONALISATION-02 — Render exact decimal values with locale conventions and explicit display precision |
| `src/internationalisation/numbers/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/internationalisation/numbers/parsing.rs` | B3-INTERNATIONALISATION-03 — Explicit locale, digit and grouping rules; reject ambiguous input |
| `src/internationalisation/text/direction.rs` | B3-INTERNATIONALISATION-07 — Bidirectional display and safe handling of control characters at presentation boundary |
| `src/internationalisation/text/messages.rs` | B3-INTERNATIONALISATION-06 — Stable message keys, plural rules and Unicode-aware rendering; no canonical identifier mutation |
| `src/internationalisation/text/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/internationalisation/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/internationalisation/contracts.rs` | Positive, negative and boundary cases for B3-INTERNATIONALISATION-01, B3-INTERNATIONALISATION-02, B3-INTERNATIONALISATION-03, B3-INTERNATIONALISATION-04, B3-INTERNATIONALISATION-05, B3-INTERNATIONALISATION-06, B3-INTERNATIONALISATION-07, B3-INTERNATIONALISATION-08. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/internationalisation/PRESENTATION.md` | Specify locale editions and reversible parsing; reject ambiguous separators without explicit locale. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/internationalisation/PRESENTATION.md`
- `src/internationalisation/compatibility/mod.rs`
- `src/internationalisation/compatibility/versions.rs`
- `src/internationalisation/currency/mod.rs`
- `src/internationalisation/currency/presentation.rs`
- `src/internationalisation/dates/mod.rs`
- `src/internationalisation/dates/presentation.rs`
- `src/internationalisation/locale/identity.rs`
- `src/internationalisation/locale/mod.rs`
- `src/internationalisation/mod.rs`
- `src/internationalisation/numbers/formatting.rs`
- `src/internationalisation/numbers/mod.rs`
- `src/internationalisation/numbers/parsing.rs`
- `src/internationalisation/text/direction.rs`
- `src/internationalisation/text/messages.rs`
- `src/internationalisation/text/mod.rs`
- `test_vectors/internationalisation/vectors.json`
- `tests/internationalisation/contracts.rs`


## Batch 22 — individual specialist source contracts

### FC-238 — `src/internationalisation/compatibility/mod.rs`

- **Responsibility:** Declare and curate internationalisation/compatibility module
- **Inputs:** Qualified child declarations: src/internationalisation/compatibility/versions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/compatibility/versions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-239 — `src/internationalisation/compatibility/versions.rs`

- **Responsibility:** Resolve historical presentation rules
- **Inputs:** Locale ID, rule edition, historical format
- **Outputs:** Pinned formatter/parser configuration
- **Invariant:** No host defaults
- **Failure:** Unavailable edition
- **Semantic prerequisite:** locale/identity.rs
- **Acceptance:** Old grouping rules reproduce original presentation

### FC-240 — `src/internationalisation/currency/mod.rs`

- **Responsibility:** Declare and curate internationalisation/currency module
- **Inputs:** Qualified child declarations: src/internationalisation/currency/presentation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/currency/presentation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-241 — `src/internationalisation/currency/presentation.rs`

- **Responsibility:** Render currency-tagged amounts
- **Inputs:** Money, currency reference, locale, explicit display policy
- **Outputs:** Text and display-loss metadata
- **Invariant:** Never mutate Money or infer identity from symbol
- **Failure:** Unknown identity or forbidden rounding
- **Semantic prerequisite:** currency registry; numbers/formatting.rs
- **Acceptance:** Ambiguous dollar symbol not identity

### FC-242 — `src/internationalisation/dates/mod.rs`

- **Responsibility:** Declare and curate internationalisation/dates module
- **Inputs:** Qualified child declarations: src/internationalisation/dates/presentation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/dates/presentation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-243 — `src/internationalisation/dates/presentation.rs`

- **Responsibility:** Render validated dates
- **Inputs:** Date, calendar edition, locale, pattern
- **Outputs:** Display text
- **Invariant:** No change to instant or calendar semantics
- **Failure:** Unsupported pattern or calendar
- **Semantic prerequisite:** calendar civil validation; locale/identity.rs
- **Acceptance:** Same date displays differently without changing value

### FC-244 — `src/internationalisation/locale/identity.rs`

- **Responsibility:** Resolve versioned locale identity
- **Inputs:** Locale tag, edition, explicit fallback chain
- **Outputs:** Locale configuration
- **Invariant:** No implicit system locale
- **Failure:** Unknown tag or fallback cycle
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Missing locale fails absent explicit fallback

### FC-245 — `src/internationalisation/locale/mod.rs`

- **Responsibility:** Declare and curate internationalisation/locale module
- **Inputs:** Qualified child declarations: src/internationalisation/locale/identity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/locale/identity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-246 — `src/internationalisation/mod.rs`

- **Responsibility:** Declare and curate internationalisation module
- **Inputs:** Qualified child declarations: src/internationalisation/compatibility/mod.rs, src/internationalisation/currency/mod.rs, src/internationalisation/dates/mod.rs, src/internationalisation/locale/mod.rs, src/internationalisation/numbers/mod.rs, src/internationalisation/text/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/compatibility/mod.rs; src/internationalisation/currency/mod.rs; src/internationalisation/dates/mod.rs; src/internationalisation/locale/mod.rs; src/internationalisation/numbers/mod.rs; src/internationalisation/text/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-247 — `src/internationalisation/numbers/formatting.rs`

- **Responsibility:** Format exact numeric values
- **Inputs:** Decimal, locale rules, display precision policy
- **Outputs:** Text and rounding evidence
- **Invariant:** Display rounding never changes stored value
- **Failure:** Unsupported pattern or forbidden loss
- **Semantic prerequisite:** Common numeric rounding; locale/identity.rs
- **Acceptance:** 0.0000001 retained despite shorter display

### FC-248 — `src/internationalisation/numbers/mod.rs`

- **Responsibility:** Declare and curate internationalisation/numbers module
- **Inputs:** Qualified child declarations: src/internationalisation/numbers/formatting.rs, src/internationalisation/numbers/parsing.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/numbers/formatting.rs; src/internationalisation/numbers/parsing.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-249 — `src/internationalisation/numbers/parsing.rs`

- **Responsibility:** Parse locale-specific numeric text
- **Inputs:** Text, pinned locale rules, grouping policy
- **Outputs:** Exact decimal or typed failure
- **Invariant:** No guessing ambiguous separators
- **Failure:** Malformed grouping or ambiguous locale
- **Semantic prerequisite:** Common decimal parsing; locale/identity.rs
- **Acceptance:** 1,234 requires explicit locale

### FC-250 — `src/internationalisation/text/direction.rs`

- **Responsibility:** Provide safe bidirectional presentation
- **Inputs:** Text, direction policy, context
- **Outputs:** Display representation with isolation
- **Invariant:** Do not modify canonical identifier bytes
- **Failure:** Invalid control policy
- **Semantic prerequisite:** locale/identity.rs
- **Acceptance:** Mixed RTL and numeric identifier preserves logical order

### FC-251 — `src/internationalisation/text/messages.rs`

- **Responsibility:** Resolve typed message templates
- **Inputs:** Message ID, locale edition, typed arguments
- **Outputs:** Rendered message or missing-template error
- **Invariant:** No executable template code or sensitive default interpolation
- **Failure:** Missing argument or incompatible type
- **Semantic prerequisite:** locale/identity.rs; numbers/formatting.rs
- **Acceptance:** Missing amount argument fails rather than displaying zero

### FC-252 — `src/internationalisation/text/mod.rs`

- **Responsibility:** Declare and curate internationalisation/text module
- **Inputs:** Qualified child declarations: src/internationalisation/text/direction.rs, src/internationalisation/text/messages.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/text/direction.rs; src/internationalisation/text/messages.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-485 — `specifications/internationalisation/PRESENTATION.md`

- **Responsibility:** Maintain normative design for PRESENTATION.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged

### FC-486 — `test_vectors/internationalisation/vectors.json`

- **Responsibility:** Portable independent oracle dataset for internationalisation
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged

### FC-487 — `tests/internationalisation/contracts.rs`

- **Responsibility:** Execute internationalisation positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `internationalisation` has 18 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 48 supplement
See `specifications/internationalisation/PRESENTATION-ISOLATION-CONTRACT.md` for proposed interface, failure and replay requirements. Presentation never owns financial identity, posting, canonical encoding or accounting policy.


## Batch 84 — Internationalisation closure supplement

See `common/rust/crates/common/assurance/INTERNATIONALISATION-ORIGINAL-CLOSURE-REVIEW.md`. OVL-057, OVL-107 and XO-59 retained; explicit locale and edition, exact parsing, presentation-only rounding, immutable canonical bytes and platform distribution separation. Original opening reviewed at pinned commit; full clauses, consumer inspection, FC bindings and executable evidence pending. No package or dependency approval. Initial specialist reviews 8/16; D4 unverified.

## Batch 115 — Internationalisation interface closure

Fresh complete source: `rust/crates/common/src/numbers.rs`, blob `527a3822d8574b88cd0b90a815371336839bcd29`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. `round_dp` uses f64 formatting and parsing, passes nonfinite values through and returns original on parse failure; `money` fixes two places; `python_float` is legacy narrative formatting. Preserve consolidated helpers during migration; do not use them as canonical exact presentation or monetary policy.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-238 | `src/internationalisation/compatibility/mod.rs` | Expose compatibility contracts without implicit locale defaults. |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | Pin locale data, Unicode and formatting algorithm editions; missing edition prevents exact reproduction. |
| FC-240 | `src/internationalisation/currency/mod.rs` | Expose currency presentation only; no exchange or arithmetic. |
| FC-241 | `src/internationalisation/currency/presentation.rs` | Use qualified currency identity and display quantum; distinguish display rounding from stored value; disambiguate symbols. |
| FC-242 | `src/internationalisation/dates/mod.rs` | Expose calendar presentation only. |
| FC-243 | `src/internationalisation/dates/presentation.rs` | Format typed dates with explicit calendar, zone and locale; never infer ambiguous dates. |
| FC-244 | `src/internationalisation/locale/identity.rs` | Preserve canonical locale identity and explicit fallback chain; unsupported locale typed failure. |
| FC-245 | `src/internationalisation/locale/mod.rs` | Expose immutable locale context and data references. |
| FC-246 | `src/internationalisation/mod.rs` | Facade excludes canonical wire encoding, accounting policy and monetary arithmetic. |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Format exact decimals with explicit digit set, grouping and precision; no float coercion. |
| FC-248 | `src/internationalisation/numbers/mod.rs` | Expose separate display and parse interfaces with typed errors. |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Validate grouping, sign, digits and decimal separator against selected grammar; ambiguous input requires explicit locale; return exact decimal. |
| FC-250 | `src/internationalisation/text/direction.rs` | Isolate interpolated text for bidirectional rendering; never change canonical identifier bytes. |
| FC-251 | `src/internationalisation/text/messages.rs` | Use versioned message templates, typed placeholders and locale plural rules; no silent missing placeholder. |
| FC-252 | `src/internationalisation/text/mod.rs` | Expose text presentation contracts; UI owns rendering and accessibility. |

### Presentation isolation

Locale context pins language, script, region, numbering system, calendar, data edition and fallback policy. Canonical decimal, currency identity, instant and identifier remain unchanged. Display rounding is explicitly lossy and must never be parsed back as the authoritative value. Exact input parsing uses explicit locale grammar and returns a typed decimal or ambiguity/error. For example 1,234 can mean 1234 or 1.234 depending on grammar; never guess. Currency symbols are not unique identities. Unicode normalization of display text must not normalize canonical IDs without identity-owner policy. Bidirectional isolation belongs to presentation; reject prohibited controls in identifier input according to the authoritative identity contract. Messages use typed placeholders, plural rules and explicit fallback; no fabricated translation. Historical replay pins linguistic resources and formatter edition. Missing offline resources return unavailable or explicitly labelled fallback; no network dependency for installed resources. Currency owns denomination, Calendar owns time semantics, numerical foundation owns arithmetic, Wire owns canonical encoding, UI owns accessibility, Ledger Core owns commitment. No new edges.

### Verification and pending acceptance

Executed 1,206 Python Decimal round trips for signed integers -100..100 scaled by 0, 2 or 6 decimal places, with dot or comma decimal separators and no grouping. All passed. This is a restricted reference arithmetic/presentation check, not a production locale parser, Unicode, plural, bidi or Rust test. Pending acceptance: invalid grouping, mixed scripts, ambiguous locale, missing currency, unsupported locale, historical edition missing, ambiguous civil date, bidi isolation, plural categories, missing placeholders, resource exhaustion. FC-485–487 remain specification/vector/test anchors; no readiness promotion. All 16 specialist foundations now have targeted second-pass review documents; this is coverage, not closure. All 187 incomplete prerequisite statuses retained.
