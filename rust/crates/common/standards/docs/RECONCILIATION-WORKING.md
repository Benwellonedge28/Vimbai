# Standards — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Standard editions and semantic references. Accounting recognition and Compliance interpretation.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-51 | Standards | OVL-054, OVL-149 | LC-019, LC-034, LC-049 | Own standard editions and semantic references; Accounting interprets applicable framework. | Bind policy edition and evidence; no IFRS or IPSAS recognition engine. | Unknown edition cannot be reported as verified; historical edition remains resolvable. |

## Acceptance counterexample

Unknown edition cannot be reported as verified.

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


### OVL-074 — XBRL

- Priority: P1 (provisional).
- Evidence: reporting/src/xbrl.rs; tax_reporting/src/xbrl.rs: shared required concepts but incomplete validation.
- Proposed reconciliation and destination: Standards taxonomy; Reporting composition; Accounting and Taxation facts.
- Design rewrite keys: `common/standards`, `reporting`, `accounting`, `taxation`, `calculations/reporting`, `calculations/tax_reporting`.
- Future implementation acceptance: Preserve reuse; validate taxonomy, context, duplicates, signs and reconciliation.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


### OVL-149 — Financial instrument classification

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents category echo, SPPI failure not forcing appropriate classification, business model inferred from category.
- Proposed reconciliation and destination: Accounting owns framework-specific classification; Contracts and Investment supply instrument terms and actual business model evidence; IFRS calculation implements versioned tests.
- Design rewrite keys: `accounting`, `contracts`, `investment`, `common/standards`, `calculations/ifrs`.
- Future implementation acceptance: Test debt, equity and derivatives separately; evaluate contractual cash flows and business model independently; reject unsupported classification; preserve evidence and permitted elections.
- Status: design pending; implementation deferred.


### OVL-154 — Current and deferred tax authority

- Priority: P0 (provisional).
- Evidence: calculations/tax_reporting/src/provision.rs opening: f64 amounts, default statutory rate 0.25, temporary differences used to adjust taxable income; comment describes deferred movement as DTL minus DTA. Full result body pending.
- Proposed reconciliation and destination: Taxation determines statutory tax and tax bases; Accounting owns current/deferred recognition and opening-to-closing reconciliation; Tax Reporting consumes canonical results; Jurisdiction and Standards supply effective rules.
- Design rewrite keys: `taxation`, `accounting`, `reporting`, `common/jurisdiction`, `common/standards`, `calculations/tax_reporting`.
- Future implementation acceptance: Require applicable enacted or substantively enacted rates as appropriate; distinguish balances from period movements, validate recoverability and loss utilisation, reconcile opening balances and OCI/equity allocations; exact money.
- Status: design pending; implementation deferred.


### OVL-187 — Accounting principles versus shared measurement algorithms

- Priority: P1 (provisional).
- Evidence: Accounting design characters 4501–11000 propose principles/measurement/{fair_value,amortised_cost,present_value,recoverable_amount}. Earlier Common valuation and financial math designs allocate reusable algorithms. Directory names alone do not prove duplication.
- Proposed reconciliation and destination: Accounting owns applicability, recognition, measurement basis and evidence; delegate numerical algorithms to Common valuation/financial math or appropriate calculation library; standards registry supplies versioned references.
- Design rewrite keys: `accounting`, `common/valuation`, `common/financial_math`, `common/standards`.
- Future implementation acceptance: One canonical algorithm per method; policy selection and exact numerical conformance tested independently.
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
| B3-STANDARDS-01 | `identity/issuers/` | Identify issuing bodies, frameworks and standards independently | IssuerRef, FrameworkRef, StandardRef | Same standard number from distinct issuers remains distinct |
| B3-STANDARDS-02 | `editions/validity/` | Versioned publication, amendment, withdrawal and effective dates | EditionRef, effective evidence | Later amendment does not overwrite historical edition |
| B3-STANDARDS-03 | `provisions/references/` | Stable paragraph references and licensed source provenance, not copied proprietary texts | ProvisionRef, source digest | Unresolvable paragraph produces explicit missing evidence |
| B3-STANDARDS-04 | `adoption/jurisdiction/` | Represent supplied adoption, endorsement and transition facts; no automatic legal applicability | AdoptionEvidence, jurisdiction ref | Publication alone does not prove local adoption |
| B3-STANDARDS-05 | `relationships/supersession/` | Typed amendments, replacements and cross-framework references | RelationRef, edition pair | Cross-framework similarity does not imply equivalence |
| B3-STANDARDS-06 | `policy/evidence/` | Bind selected framework and policy evidence; Accounting owns recognition and elections | PolicyReference, edition, provision refs | Missing policy cannot be marked verified |
| B3-STANDARDS-07 | `registry/validation/` | Validate reference consistency, provenance and immutable editions | ManifestRef, validation report | Reject dangling references and invalid validity intervals |

Retained direct master anchors: OVL-054, OVL-074, OVL-107, OVL-149, OVL-154, OVL-187. Ledger boundary: XO-51. These are component-level trace links, not exhaustive per-clause equivalence.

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

#### OVL-007 — Inventory valuation

- Common interfaces: units, valuation, standards, common.
- Proposed obligation: Supply exact quantities and amounts and versioned measurement evidence.
- External ownership and acceptance: Inventory/Costing/Accounting own layers and policy; test fractional quantity conservation and reject unsupported method.
- Original master acceptance: Exact quantities and amounts; framework-specific methods; reject invalid stock movements.

#### OVL-020 — Audit and Compliance

- Common interfaces: standards, jurisdiction, common.
- Proposed obligation: Provide versioned references and typed evidence identifiers.
- External ownership and acceptance: Audit/Compliance own assessments; test empty evidence cannot establish compliance.
- Original master acceptance: No fabricated compliance from empty assessments; independent evidence retained.

#### OVL-025 — NPO assurance

- Common interfaces: common, standards.
- Proposed obligation: Provide evidence references and standard editions only.
- External ownership and acceptance: Audit owns assurance lifecycle; test reference alone cannot certify a control.
- Original master acceptance: No competing audit or control lifecycle.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-059 — Consolidation

- Common interfaces: common, currency, standards.
- Proposed obligation: Supply exact aggregation and dated currency and standard references.
- External ownership and acceptance: Group Accounting owns consolidation; test elimination residuals and absent control evidence.
- Original master acceptance: No fabricated parent/subsidiary facts; reconcile elimination and consolidation.

#### OVL-061 — Group tax

- Common interfaces: jurisdiction, calendar, standards.
- Proposed obligation: Supply dated jurisdiction and legislation references.
- External ownership and acceptance: Taxation owns determination; test different effective editions without duplicate tax computation.
- Original master acceptance: One tax determination with jurisdiction and effective dates.

#### OVL-071 — Interim reporting

- Common interfaces: calendar, standards, common.
- Proposed obligation: Supply arbitrary date intervals and exact aggregation.
- External ownership and acceptance: Accounting and Reporting own interim facts; test partial periods without invented comparatives.
- Original master acceptance: Any period from actual records; no fabricated comparatives or fixed tax assumptions.

#### OVL-072 — Segment reporting

- Common interfaces: classification, standards, common.
- Proposed obligation: Supply versioned segment references and typed undefined ratios.
- External ownership and acceptance: Accounting owns segment policy; test zero denominator and edition mismatch.
- Original master acceptance: Versioned IFRS thresholds, zero denominator handling and coverage checks.

#### OVL-075 — Advisory audit

- Common interfaces: financial_math, standards.
- Proposed obligation: Supply ratio primitives and dated standard references.
- External ownership and acceptance: Audit owns materiality; test numerical ratio cannot certify assurance.
- Original master acceptance: Correct ratio semantics and materiality evidence.

#### OVL-076 — Assurance evidence

- Common interfaces: common, standards.
- Proposed obligation: Supply provenance and versioned evidence references.
- External ownership and acceptance: Audit owns reliability assessment; test digest alone cannot prove independence.
- Original master acceptance: Reliability, relevance, completeness and independence explicitly evaluated.

#### OVL-078 — R&D tax credit

- Common interfaces: jurisdiction, calendar, standards.
- Proposed obligation: Supply effective legislation and date references.
- External ownership and acceptance: Taxation owns eligibility; test R&D tax credit distinct from credit risk.
- Original master acceptance: Effective jurisdiction and legislation; not confused with credit risk.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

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
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-07 | jurisdiction | standards classification contracts | Legal authority and territorial identity | Standards owns adoption evidence; domain policy decides applicability. | Overlapping authorities cannot be resolved by arbitrary first match. |
| CO-08 | classification | commodities financial_instruments economic_events standards | Generic scheme and mapping semantics | Specialists own their vocabulary and evidence, not independent crosswalk engines. | Broader mapping cannot be treated as exact equivalence. |
| CO-09 | standards | jurisdiction valuation financial_instruments | Standards editions and provision references | No recognition policy or legal applicability engine; preserve edition and adoption references. | Withdrawn edition remains resolvable for historical evidence. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-15 | calendar | jurisdiction standards contracts market_data | Date interval predicates | intervals/boundaries | Each specialist owns meaning of effective interval. | Adjacent half-open intervals never overlap. |
| DA-17 | jurisdiction | standards contracts classification | Territorial identity | identity/authority | Adoption and contractual governing law remain distinct evidence. | Historical successor does not overwrite predecessor identity. |
| DA-19 | standards | jurisdiction valuation financial_instruments | Standards edition lookup | editions/validity | Jurisdiction supplies legal context; Accounting selects applicable policy. | Withdrawn edition remains available historically. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/standards/adoption/jurisdiction.rs` | B3-STANDARDS-04 — Represent supplied adoption, endorsement and transition facts; no automatic legal applicability |
| `src/standards/adoption/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/standards/editions/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/standards/editions/validity.rs` | B3-STANDARDS-02 — Versioned publication, amendment, withdrawal and effective dates |
| `src/standards/identity/issuers.rs` | B3-STANDARDS-01 — Identify issuing bodies, frameworks and standards independently |
| `src/standards/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/standards/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/standards/policy/evidence.rs` | B3-STANDARDS-06 — Bind selected framework and policy evidence; Accounting owns recognition and elections |
| `src/standards/policy/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/standards/provisions/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/standards/provisions/references.rs` | B3-STANDARDS-03 — Stable paragraph references and licensed source provenance, not copied proprietary texts |
| `src/standards/registry/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/standards/registry/validation.rs` | B3-STANDARDS-07 — Validate reference consistency, provenance and immutable editions |
| `src/standards/relationships/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/standards/relationships/supersession.rs` | B3-STANDARDS-05 — Typed amendments, replacements and cross-framework references |
| `test_vectors/standards/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/standards/contracts.rs` | Positive, negative and boundary cases for B3-STANDARDS-01, B3-STANDARDS-02, B3-STANDARDS-03, B3-STANDARDS-04, B3-STANDARDS-05, B3-STANDARDS-06, B3-STANDARDS-07. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/standards/EDITION-AND-ADOPTION.md` | Specify issuer, provision and adoption evidence; no automatic accounting compliance conclusion. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/standards/EDITION-AND-ADOPTION.md`
- `src/standards/adoption/jurisdiction.rs`
- `src/standards/adoption/mod.rs`
- `src/standards/editions/mod.rs`
- `src/standards/editions/validity.rs`
- `src/standards/identity/issuers.rs`
- `src/standards/identity/mod.rs`
- `src/standards/mod.rs`
- `src/standards/policy/evidence.rs`
- `src/standards/policy/mod.rs`
- `src/standards/provisions/mod.rs`
- `src/standards/provisions/references.rs`
- `src/standards/registry/mod.rs`
- `src/standards/registry/validation.rs`
- `src/standards/relationships/mod.rs`
- `src/standards/relationships/supersession.rs`
- `test_vectors/standards/vectors.json`
- `tests/standards/contracts.rs`


## Batch 22 — individual specialist source contracts

### FC-223 — `src/standards/adoption/jurisdiction.rs`

- **Responsibility:** Represent jurisdictional adoption evidence
- **Inputs:** Standard edition, authority reference, effective dates, scope
- **Outputs:** Adoption record
- **Invariant:** Publication is not adoption
- **Failure:** Missing authority or ambiguous scope
- **Semantic prerequisite:** editions/validity.rs; jurisdiction/identity/authority.rs
- **Acceptance:** Different jurisdictions adopt on different dates

### FC-224 — `src/standards/adoption/mod.rs`

- **Responsibility:** Declare and curate standards/adoption module
- **Inputs:** Qualified child declarations: src/standards/adoption/jurisdiction.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/adoption/jurisdiction.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-225 — `src/standards/editions/mod.rs`

- **Responsibility:** Declare and curate standards/editions module
- **Inputs:** Qualified child declarations: src/standards/editions/validity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/editions/validity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-226 — `src/standards/editions/validity.rs`

- **Responsibility:** Resolve standard edition validity
- **Inputs:** Edition ID, publication and effective intervals
- **Outputs:** Edition evidence
- **Invariant:** Preserve historical editions
- **Failure:** Conflicting dates or unknown edition
- **Semantic prerequisite:** identity/issuers.rs; Common temporal
- **Acceptance:** Published future edition not yet effective

### FC-227 — `src/standards/identity/issuers.rs`

- **Responsibility:** Identify standards issuer
- **Inputs:** Namespace, issuer ID, provenance
- **Outputs:** Stable issuer reference
- **Invariant:** Names are not identities
- **Failure:** Conflicting ID
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Renamed issuer retains ID

### FC-228 — `src/standards/identity/mod.rs`

- **Responsibility:** Declare and curate standards/identity module
- **Inputs:** Qualified child declarations: src/standards/identity/issuers.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/identity/issuers.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-229 — `src/standards/mod.rs`

- **Responsibility:** Declare and curate standards module
- **Inputs:** Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/adoption/mod.rs; src/standards/editions/mod.rs; src/standards/identity/mod.rs; src/standards/policy/mod.rs; src/standards/provisions/mod.rs; src/standards/registry/mod.rs; src/standards/relationships/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-230 — `src/standards/policy/evidence.rs`

- **Responsibility:** Bind policy references to provisions
- **Inputs:** Policy ID, provision refs, adoption evidence
- **Outputs:** Traceable policy evidence
- **Invariant:** No accounting policy execution or compliance verdict
- **Failure:** Missing or incompatible reference
- **Semantic prerequisite:** provisions/references.rs; adoption/jurisdiction.rs
- **Acceptance:** Reference alone cannot certify compliance

### FC-231 — `src/standards/policy/mod.rs`

- **Responsibility:** Declare and curate standards/policy module
- **Inputs:** Qualified child declarations: src/standards/policy/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/policy/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-232 — `src/standards/provisions/mod.rs`

- **Responsibility:** Declare and curate standards/provisions module
- **Inputs:** Qualified child declarations: src/standards/provisions/references.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/provisions/references.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-233 — `src/standards/provisions/references.rs`

- **Responsibility:** Identify provision within edition
- **Inputs:** Edition ID, provision locator, revision
- **Outputs:** Qualified provision reference
- **Invariant:** No invented text or cross-edition equivalence
- **Failure:** Unknown locator
- **Semantic prerequisite:** editions/validity.rs
- **Acceptance:** Same paragraph number in two editions distinct

### FC-234 — `src/standards/registry/mod.rs`

- **Responsibility:** Declare and curate standards/registry module
- **Inputs:** Qualified child declarations: src/standards/registry/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/registry/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-235 — `src/standards/registry/validation.rs`

- **Responsibility:** Validate standards snapshot
- **Inputs:** Issuers, editions, provisions, adoption links
- **Outputs:** Immutable validated registry
- **Invariant:** Referential integrity and unique edition IDs
- **Failure:** Dangling or conflicting record
- **Semantic prerequisite:** identity/issuers.rs; provisions/references.rs
- **Acceptance:** Unknown issuer rejected

### FC-236 — `src/standards/relationships/mod.rs`

- **Responsibility:** Declare and curate standards/relationships module
- **Inputs:** Qualified child declarations: src/standards/relationships/supersession.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/relationships/supersession.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-237 — `src/standards/relationships/supersession.rs`

- **Responsibility:** Represent edition replacement relationships
- **Inputs:** Prior and successor IDs, effective date, scope
- **Outputs:** Typed supersession evidence
- **Invariant:** Partial replacement not whole-edition repeal
- **Failure:** Cycle or missing scope
- **Semantic prerequisite:** editions/validity.rs
- **Acceptance:** Partial supersession retains unaffected provisions


## Batch 26 — Supporting file contracts

### FC-461 — `specifications/standards/EDITION-AND-ADOPTION.md`

- **Responsibility:** Maintain normative design for EDITION-AND-ADOPTION.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; partial supersession retains unaffected provision

### FC-462 — `test_vectors/standards/vectors.json`

- **Responsibility:** Portable independent oracle dataset for standards
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** partial supersession retains unaffected provision

### FC-463 — `tests/standards/contracts.rs`

- **Responsibility:** Execute standards positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** partial supersession retains unaffected provision


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `standards` has 18 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 45
See `../specifications/standards/STANDARDS-ADOPTION-CONTRACT.md` for proposed boundary contract linked to CO-09 / DA-19; OVL-074, OVL-149, OVL-154, OVL-187. Full original design comparison pending.


## Batch 81 — Standards closure review

See Common `assurance/STANDARDS-ORIGINAL-CLOSURE-REVIEW.md`. OVL-074, OVL-149, OVL-154 and OVL-187 receive proposed review dispositions, not closure. Fresh Accounting excerpts confirm embedded catalogue and replacement of previous assessment records; distinguish reference identity, implementation evidence and compliance. 18 candidate FCs remain individually unbound. Five of sixteen initial specialist reviews recorded. No new edges or D4 promotion.

## Batch 113 — Standards and adoption interface closure

Fresh evidence: `rust/crates/domains/accounting/src/standards.rs`, blob `e9d3c383d375815a9db61c4bd7807cfec0b557d6`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, first 19,000 characters. Embedded catalogue, empty unknown requirements, IFRS/USD defaults, 1,000-row retrieval, default asset category, delete/create configuration and policy replacement observed. Module documentation describes default-pass checks and replacement history; check body not inspected in this batch. Transaction atomicity not established. Preserve Book scope and separate metadata from accounting decisions.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Bind adoption to jurisdiction, authority instrument, entity scope and edition; conflicting claims remain candidates. |
| FC-224 | `src/standards/adoption/mod.rs` | Expose adoption queries without asserting legal applicability. |
| FC-225 | `src/standards/editions/mod.rs` | Expose immutable editions and amendment references. |
| FC-226 | `src/standards/editions/validity.rs` | Separate publication, effective and recorded times; reject invalid intervals. |
| FC-227 | `src/standards/identity/issuers.rs` | Identify issuer by namespace and authority evidence, not display name. |
| FC-228 | `src/standards/identity/mod.rs` | Expose issuer and standard identity types; no implicit alias equivalence. |
| FC-229 | `src/standards/mod.rs` | Facade exposes metadata and evidence only, not accounting policy execution. |
| FC-230 | `src/standards/policy/evidence.rs` | Bind capability evidence to requirement revision, implementation version and scope; absence is unknown. |
| FC-231 | `src/standards/policy/mod.rs` | Expose evidence contracts without issuing compliance verdicts. |
| FC-232 | `src/standards/provisions/mod.rs` | Expose provision references and amendment granularity. |
| FC-233 | `src/standards/provisions/references.rs` | Preserve stable provision identity across editions only with explicit mapping. |
| FC-234 | `src/standards/registry/mod.rs` | Expose snapshot validation and lookup, not persistence. |
| FC-235 | `src/standards/registry/validation.rs` | Reject duplicate conflicting identities, dangling references and invalid dates; preserve unknown fields explicitly. |
| FC-236 | `src/standards/relationships/mod.rs` | Expose typed relationships without assuming equivalence. |
| FC-237 | `src/standards/relationships/supersession.rs` | Supersede only explicitly targeted provisions and intervals; preserve unaffected provisions. |

### Semantic and ownership contract

Publication, adoption, effectiveness, entity applicability, implementation capability and demonstrated compliance are independent. Standards owns issuer/edition/provision identity and adoption evidence; Jurisdiction owns authority claims; Calendar validates time; Security authenticates evidence; Storage persists snapshots; Accounting owns recognition and policy; Compliance assesses evidence; Audit independently assures; Ledger Core commits records. Unknown or unavailable requirements must not produce a passing assessment. Preserve historical configurations and assessments; atomic migration belongs to consuming services. Reference content licensing and redistribution permission must be tracked independently of metadata. No new dependency edges or status promotions.

### Reference verification and pending acceptance

Executed 144 synthetic Python comparisons: 24 permutations of four provision revisions across six effective/recorded cutoff scenarios, compared with explicit expected revision pairs. All passed. The model assumes monotonically numbered revisions and no competing claims; it is not a general adoption engine or Rust test. Pending: partial supersession, conflicting adoption, unknown issuer, missing offline edition, unauthorized evidence, unsupported capability, empty versus unknown requirements, invalid intervals, resource exhaustion, historical replay. All 187 incomplete contracts retain status.
