# Classification — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Versioned schemes, codes and mappings. Accounting chart and domain classification decisions.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-50 | Classification | OVL-054, OVL-081 | LC-011, LC-019, LC-034 | Own versioned classification schemes; Accounting owns account classification and recognition. | Bind account identity and classification evidence; no independent chart taxonomy. | Renamed classification label cannot change committed account identity. |

## Acceptance counterexample

A renamed code cannot change historical account identity.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-054 — Standards and jurisdiction

- Priority: P2 (provisional).
- Evidence: Common design scope.
- Proposed reconciliation and destination: Standards editions; Jurisdiction legal authority; Classification schemes.
- Design rewrite keys: `common/standards`, `common/jurisdiction`, `common/classification`.
- Future implementation acceptance: Versioned semantic references without duplicate registries.
- Status: design pending; implementation deferred.


### OVL-081 — Account classification

- Priority: P1 (provisional).
- Evidence: kernel/ledger-services/src/double_entry.rs: fixed types and unknown credit default.
- Proposed reconciliation and destination: Accounting and Classification define semantics; Ledger Services resolves accounts.
- Design rewrite keys: `kernel/ledger-services`, `accounting`, `common/classification`.
- Future implementation acceptance: Unknown classification rejected; journal suggestions not independent recognition.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


### OVL-193 — Business-specific configuration versus immutable invariants

- Priority: P0 (provisional).
- Evidence: ADR-014 items 1–5 distinguish per-Book data from invariant code; its historical backlog is not a current count.
- Proposed reconciliation and destination: Books and Accounting own versioned configuration; Ledger Core retains immutable financial invariants; xtask guards business vocabulary.
- Design rewrite keys: `platform/books`, `accounting`, `kernel/ledger-core`, `xtask`, `common/classification`.
- Future implementation acceptance: Rename accounts, change currency and fiscal calendar without changing engine code or weakening invariants.
- Status: design pending; implementation deferred.


### OVL-197 — Purpose-based account resolution and legacy compatibility

- Priority: P0 (provisional).
- Evidence: ADR-018 requires one purpose lookup, unique role per account purpose, type restriction and legacy name fallback only for accounts lacking roles. Historical test counts are not current execution evidence.
- Proposed reconciliation and destination: Accounting owns purpose catalogue and chart; Ledger Services provides shared resolution; Database enforces uniqueness; xtask guards new name-based lookups. Reconcile OVL-081 and OVL-091 without inventing business-specific roles.
- Design rewrite keys: `accounting`, `kernel/ledger-services`, `adapters/database`, `xtask`, `common/classification`.
- Future implementation acceptance: Renaming/localising chart preserves posting; duplicate purposes refused; legacy fallback isolated; explicit missing purpose refusal.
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
| B3-CLASSIFICATION-01 | `schemes/identity/` | Stable scheme, edition and concept identity | SchemeId, EditionRef, ConceptId | Same code in two editions is not automatically equivalent |
| B3-CLASSIFICATION-02 | `concepts/hierarchy/` | Typed broader/narrower relations and multiple parents | ConceptRef, relation kind | Reject cycles in declared acyclic hierarchy; allow multiple parents |
| B3-CLASSIFICATION-03 | `mappings/crosswalk/` | Explicit exact, broader, narrower, partial and unmapped relationships | MappingEvidence, source and target edition | Many-to-many mapping cannot imply exact equivalence |
| B3-CLASSIFICATION-04 | `codes/validation/` | Scheme-specific syntax and membership validation from supplied definitions | CodeRef, validation result | Unknown code cannot default to credit or any account type |
| B3-CLASSIFICATION-05 | `extensions/namespaces/` | Book or organisation extensions with explicit namespace; no global collisions | NamespaceRef, extension edition | Local extension cannot impersonate published scheme |
| B3-CLASSIFICATION-06 | `history/retirement/` | Retired concepts, replacement suggestions and historical resolution | RetirementEvidence, successor refs | Historical classification remains resolvable after retirement |
| B3-CLASSIFICATION-07 | `labels/localisation/` | Stable label keys and language metadata; Internationalisation renders | LabelRef, locale tag | Translation never changes concept identity |

Retained direct master anchors: OVL-054, OVL-081, OVL-107, OVL-193, OVL-197. Ledger boundary: XO-50. These are component-level trace links, not exhaustive per-clause equivalence.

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

#### OVL-023 — Fund accounting

- Common interfaces: contracts, classification, common.
- Proposed obligation: Represent restrictions and fund classification references.
- External ownership and acceptance: Accounting owns recognized balances; test restriction revision does not rewrite history.
- Original master acceptance: One recognised fund balance; migrate restrictions and historical transactions.

#### OVL-034 — Departmental accounting

- Common interfaces: classification, common.
- Proposed obligation: Provide hierarchy reference and exact allocation primitives.
- External ownership and acceptance: Department owner owns hierarchy; test Common does not maintain department state.
- Original master acceptance: One hierarchy and one allocation authority.

#### OVL-041 — Doubtful debts

- Common interfaces: statistics, classification, common.
- Proposed obligation: Provide versioned grade references and explicit estimation assumptions.
- External ownership and acceptance: Receivables/Risk/Accounting own allowance policy; test unknown grade is not zero allowance.
- Original master acceptance: Versioned assumptions, explicit grade transitions and reconciled allowance.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-072 — Segment reporting

- Common interfaces: classification, standards, common.
- Proposed obligation: Supply versioned segment references and typed undefined ratios.
- External ownership and acceptance: Accounting owns segment policy; test zero denominator and edition mismatch.
- Original master acceptance: Versioned IFRS thresholds, zero denominator handling and coverage checks.

#### OVL-092 — Control reconciliation

- Common interfaces: common, classification.
- Proposed obligation: Supply exact comparison and extensible control references.
- External ownership and acceptance: Ledger Services owns reconciliation; test mismatched snapshot versions cannot be silently compared.
- Original master acceptance: Extensible control types and authoritative snapshot comparison.

#### OVL-100 — Notification semantics

- Common interfaces: classification, economic_events.
- Proposed obligation: Supply versioned event taxonomy and occurrence references.
- External ownership and acceptance: Notifications owns communication; test classification does not imply threshold breach.
- Original master acceptance: Correct event classification; domain thresholds not transport policy.

#### OVL-102 — Books migration

- Common interfaces: common, classification.
- Proposed obligation: Supply stable book identifiers and versioned taxonomy references.
- External ownership and acceptance: Books and Tenancy own migration; test taxonomy change preserves identity and historical references.
- Original master acceptance: Preserve IDs, encrypted history and memberships; reconcile Book taxonomy.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-114 — Book capability profiles and runtime routing

- Common interfaces: common, classification.
- Proposed obligation: Provide stable capability and book type references.
- External ownership and acceptance: Books and Application own routing; unknown capability cannot grant access.
- Original master acceptance: New capability or Book type does not require duplicating routing policy; unavailable operations explicitly refused; no profile bypasses security; compatibility tests across deployments.

#### OVL-147 — Unified policy evaluation and evidence

- Common interfaces: common, classification.
- Proposed obligation: Provide typed evidence references and versioned classification identifiers.
- External ownership and acceptance: Security owns evaluation; unknown classification cannot imply permission.
- Original master acceptance: Conflicting deny wins; unknown clearance and missing mandatory evidence cannot grant access; approval and step-up are bound to operation and checked before commitment; decision evidence independently verifiable.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-180 — Security decision composition and evidence completeness

- Common interfaces: common, classification.
- Proposed obligation: Provide versioned classification and evidence references.
- External ownership and acceptance: Security owns decision composition; missing evidence cannot imply permission.
- Original master acceptance: Test deny precedence, missing evidence, policy pagination and revision changes at commitment across all transports.

#### OVL-185 — Book design baseline and capability activation

- Common interfaces: common, classification.
- Proposed obligation: Provide extensible book-type references without hardcoded industry lists.
- External ownership and acceptance: Books and Capabilities own activation; unknown type cannot imply entitlement.
- Original master acceptance: Test new Book type registration without global entitlement rewrite; distinguish design-only from implemented and verified capability.

#### OVL-188 — Account authority and ledger-facing resolution

- Common interfaces: common, classification.
- Proposed obligation: Provide scoped account references and versioned classification identifiers.
- External ownership and acceptance: Accounting and account authority own chart mutation; stale reference cannot prove eligibility.
- Original master acceptance: No competing chart mutation; resolve account identity and classification at the committed revision.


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
| CO-07 | jurisdiction | standards classification contracts | Legal authority and territorial identity | Standards owns adoption evidence; domain policy decides applicability. | Overlapping authorities cannot be resolved by arbitrary first match. |
| CO-08 | classification | commodities financial_instruments economic_events standards | Generic scheme and mapping semantics | Specialists own their vocabulary and evidence, not independent crosswalk engines. | Broader mapping cannot be treated as exact equivalence. |
| CO-10 | internationalisation | currency calendar classification | Locale presentation and parsing | Canonical encoding stays in root; labels never replace identity. | Changing locale cannot change canonical amount bytes. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-17 | jurisdiction | standards contracts classification | Territorial identity | identity/authority | Adoption and contractual governing law remain distinct evidence. | Historical successor does not overwrite predecessor identity. |
| DA-18 | classification | commodities financial_instruments economic_events | Generic crosswalk logic | mappings/crosswalk | Specialists own vocabulary; mapping is not business classification decision. | Partial mapping cannot become exact. |
| DA-20 | internationalisation | currency calendar classification | Locale formatting | locale/identity | Canonical root encoding never uses locale. | Locale change leaves digest input unchanged. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/classification/codes/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/classification/codes/validation.rs` | B3-CLASSIFICATION-04 — Scheme-specific syntax and membership validation from supplied definitions |
| `src/classification/concepts/hierarchy.rs` | B3-CLASSIFICATION-02 — Typed broader/narrower relations and multiple parents |
| `src/classification/concepts/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/classification/extensions/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/classification/extensions/namespaces.rs` | B3-CLASSIFICATION-05 — Book or organisation extensions with explicit namespace; no global collisions |
| `src/classification/history/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/classification/history/retirement.rs` | B3-CLASSIFICATION-06 — Retired concepts, replacement suggestions and historical resolution |
| `src/classification/labels/localisation.rs` | B3-CLASSIFICATION-07 — Stable label keys and language metadata; Internationalisation renders |
| `src/classification/labels/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/classification/mappings/crosswalk.rs` | B3-CLASSIFICATION-03 — Explicit exact, broader, narrower, partial and unmapped relationships |
| `src/classification/mappings/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/classification/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/classification/schemes/identity.rs` | B3-CLASSIFICATION-01 — Stable scheme, edition and concept identity |
| `src/classification/schemes/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/classification/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/classification/contracts.rs` | Positive, negative and boundary cases for B3-CLASSIFICATION-01, B3-CLASSIFICATION-02, B3-CLASSIFICATION-03, B3-CLASSIFICATION-04, B3-CLASSIFICATION-05, B3-CLASSIFICATION-06, B3-CLASSIFICATION-07. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/classification/SCHEME-SEMANTICS.md` | Specify edition-scoped codes, ambiguous crosswalks and hierarchy cycle rejection. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/classification/SCHEME-SEMANTICS.md`
- `src/classification/codes/mod.rs`
- `src/classification/codes/validation.rs`
- `src/classification/concepts/hierarchy.rs`
- `src/classification/concepts/mod.rs`
- `src/classification/extensions/mod.rs`
- `src/classification/extensions/namespaces.rs`
- `src/classification/history/mod.rs`
- `src/classification/history/retirement.rs`
- `src/classification/labels/localisation.rs`
- `src/classification/labels/mod.rs`
- `src/classification/mappings/crosswalk.rs`
- `src/classification/mappings/mod.rs`
- `src/classification/mod.rs`
- `src/classification/schemes/identity.rs`
- `src/classification/schemes/mod.rs`
- `test_vectors/classification/vectors.json`
- `tests/classification/contracts.rs`


## Batch 22 — individual specialist source contracts

### FC-208 — `src/classification/codes/mod.rs`

- **Responsibility:** Declare and curate classification/codes module
- **Inputs:** Qualified child declarations: src/classification/codes/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/codes/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-209 — `src/classification/codes/validation.rs`

- **Responsibility:** Validate code against scheme edition
- **Inputs:** Scheme ID, edition, code, effective date
- **Outputs:** Validated concept reference
- **Invariant:** Codes are opaque strings
- **Failure:** Unknown or retired code at date
- **Semantic prerequisite:** schemes/identity.rs; history/retirement.rs
- **Acceptance:** Leading zeros preserved

### FC-210 — `src/classification/concepts/hierarchy.rs`

- **Responsibility:** Validate typed concept hierarchy
- **Inputs:** Concept IDs, typed edges, edition
- **Outputs:** Validated graph
- **Invariant:** Reject cycles in hierarchical edges; allow multiple parents
- **Failure:** Dangling edge or cycle
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Diamond hierarchy valid; self-parent rejected

### FC-211 — `src/classification/concepts/mod.rs`

- **Responsibility:** Declare and curate classification/concepts module
- **Inputs:** Qualified child declarations: src/classification/concepts/hierarchy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/concepts/hierarchy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-212 — `src/classification/extensions/mod.rs`

- **Responsibility:** Declare and curate classification/extensions module
- **Inputs:** Qualified child declarations: src/classification/extensions/namespaces.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/extensions/namespaces.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-213 — `src/classification/extensions/namespaces.rs`

- **Responsibility:** Qualify local extensions
- **Inputs:** Owner namespace, scheme edition, extension code
- **Outputs:** Namespaced extension reference
- **Invariant:** No collision with standard codes
- **Failure:** Unqualified or conflicting namespace
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Two owners may reuse local code without collision

### FC-214 — `src/classification/history/mod.rs`

- **Responsibility:** Declare and curate classification/history module
- **Inputs:** Qualified child declarations: src/classification/history/retirement.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/history/retirement.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-215 — `src/classification/history/retirement.rs`

- **Responsibility:** Represent concept retirement and succession
- **Inputs:** Concept ID, effective date, successor references
- **Outputs:** Versioned lifecycle evidence
- **Invariant:** Never rewrite historical classifications
- **Failure:** Invalid dates or unknown successor
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Split successor requires explicit mapping

### FC-216 — `src/classification/labels/localisation.rs`

- **Responsibility:** Resolve concept display labels
- **Inputs:** Concept reference, locale, label edition, fallback policy
- **Outputs:** Label with actual locale
- **Invariant:** Labels never identify concepts
- **Failure:** Missing label without allowed fallback
- **Semantic prerequisite:** schemes/identity.rs; internationalisation/locale/identity.rs
- **Acceptance:** Two concepts may share label

### FC-217 — `src/classification/labels/mod.rs`

- **Responsibility:** Declare and curate classification/labels module
- **Inputs:** Qualified child declarations: src/classification/labels/localisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/labels/localisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-218 — `src/classification/mappings/crosswalk.rs`

- **Responsibility:** Represent cross-scheme mapping
- **Inputs:** Source and target edition references, relation type, evidence
- **Outputs:** Typed mapping candidates
- **Invariant:** No assumption of bijection or equivalence
- **Failure:** Unknown endpoint or ambiguous required exact mapping
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** One-to-many mapping cannot silently choose first

### FC-219 — `src/classification/mappings/mod.rs`

- **Responsibility:** Declare and curate classification/mappings module
- **Inputs:** Qualified child declarations: src/classification/mappings/crosswalk.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/mappings/crosswalk.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-220 — `src/classification/mod.rs`

- **Responsibility:** Declare and curate classification module
- **Inputs:** Qualified child declarations: src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/codes/mod.rs; src/classification/concepts/mod.rs; src/classification/extensions/mod.rs; src/classification/history/mod.rs; src/classification/labels/mod.rs; src/classification/mappings/mod.rs; src/classification/schemes/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-221 — `src/classification/schemes/identity.rs`

- **Responsibility:** Identify scheme and immutable edition
- **Inputs:** Issuer namespace, scheme ID, edition, validity
- **Outputs:** Scheme reference
- **Invariant:** Edition is part of meaning
- **Failure:** Conflicting edition identity
- **Semantic prerequisite:** Common identifiers and versions
- **Acceptance:** Same code in two editions may differ

### FC-222 — `src/classification/schemes/mod.rs`

- **Responsibility:** Declare and curate classification/schemes module
- **Inputs:** Qualified child declarations: src/classification/schemes/identity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/schemes/identity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-458 — `specifications/classification/SCHEME-SEMANTICS.md`

- **Responsibility:** Maintain normative design for SCHEME-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; code 001 preserves zeros; cyclic hierarchy rejects

### FC-459 — `test_vectors/classification/vectors.json`

- **Responsibility:** Portable independent oracle dataset for classification
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** code 001 preserves zeros; cyclic hierarchy rejects

### FC-460 — `tests/classification/contracts.rs`

- **Responsibility:** Execute classification positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** code 001 preserves zeros; cyclic hierarchy rejects


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `classification` has 18 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 45
See `../specifications/classification/CLASSIFICATION-CROSSWALK-CONTRACT.md` for proposed boundary contract linked to CO-08 / DA-18; OVL-081, OVL-193, OVL-197. Full original design comparison pending.


## Batch 82 — Classification closure review

See `common/rust/crates/common/assurance/CLASSIFICATION-ORIGINAL-CLOSURE-REVIEW.md`. OVL-054, 081, 107, 193 and 197 have proposed dispositions and negative acceptance vectors; no formal closure or new dependency edges. Fresh original design opening sections inspected at pinned commit; consumer source confirmation and full clause comparison remain pending.

## Batch 112 — Classification and crosswalk interface closure

Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.

### Individual contract refinements

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-208 | `src/classification/codes/mod.rs` | Expose typed code validation only; no implicit integer coercion. |
| FC-209 | `src/classification/codes/validation.rs` | Validate scheme edition and lexical code; preserve leading zeros and case policy. |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Validate directed acyclic broader/narrower edges; allow multiple parents; return cycle witness and bounded traversal failure. |
| FC-211 | `src/classification/concepts/mod.rs` | Expose concept identity and graph queries without domain consequences. |
| FC-212 | `src/classification/extensions/mod.rs` | Expose extension contracts without modifying published schemes. |
| FC-213 | `src/classification/extensions/namespaces.rs` | Require namespace authority and collision checks; extensions cannot impersonate official editions. |
| FC-214 | `src/classification/history/mod.rs` | Expose immutable edition history and explicit historical lookup. |
| FC-215 | `src/classification/history/retirement.rs` | Retirement preserves old identity; successor relations may be many-to-many and never silently rewrite history. |
| FC-216 | `src/classification/labels/localisation.rs` | Resolve labels by explicit locale edition; missing label is not missing concept; delegate linguistic fallback. |
| FC-217 | `src/classification/labels/mod.rs` | Expose label references, not canonical identity derived from display text. |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Return directional typed exact/broader/narrower/related mappings with provenance; one-to-many remains ambiguous absent approved allocation policy. |
| FC-219 | `src/classification/mappings/mod.rs` | Expose mapping validation and lookup; no automatic transitive equivalence. |
| FC-220 | `src/classification/mod.rs` | Publish stable facade; no accounting, tax or security policy. |
| FC-221 | `src/classification/schemes/identity.rs` | Identity comprises namespace, scheme, edition and lexical code; same code across editions is not automatically equivalent. |
| FC-222 | `src/classification/schemes/mod.rs` | Expose scheme metadata and validation; no persistence or remote acquisition. |

### Crosswalk and failure contract

Mappings bind immutable source and target editions, direction, relation, evidence revision and validity. A split into two targets is not a monetary allocation. No inferred inverse or transitive exactness without explicit evidence. Distinguish missing, retired, ambiguous, invalid, unauthorized and resource-incomplete results. Historical selection uses effective time and recorded cutoff; offline missing editions remain unavailable. Security verifies authority; Storage persists snapshots; Internationalisation owns linguistic presentation; domains own consequences; Ledger Core commits records.

### Acceptance and reference verification

Executed 64 exhaustive directed graphs on three vertices: Kahn elimination compared with exhaustive topological permutation existence, all passed. This is a Python reference check, not Rust conformance. Pending vectors: leading-zero preservation; edition collision; diamond hierarchy; cycle witness; one-to-many mapping; missing translation; retired code historical replay; unauthorized extension; cutoff exclusion; bounded traversal failure. No new dependency edges or status promotions. All 187 incomplete contracts remain incomplete pending evidence.
