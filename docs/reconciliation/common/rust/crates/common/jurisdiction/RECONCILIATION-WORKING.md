# Jurisdiction — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Versioned legal authority and territorial references. Taxation and Compliance determine obligations.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-48 | Jurisdiction | OVL-054 | LC-019, LC-034 | Own versioned legal authority references; Compliance and Taxation interpret applicable obligations. | Bind jurisdiction reference and policy version without deciding legal applicability. | Changed jurisdiction registry does not rewrite historical tax recognition. |

## Acceptance counterexample

Changed territorial definition cannot rewrite historical evidence.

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


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


### OVL-154 — Current and deferred tax authority

- Priority: P0 (provisional).
- Evidence: calculations/tax_reporting/src/provision.rs opening: f64 amounts, default statutory rate 0.25, temporary differences used to adjust taxable income; comment describes deferred movement as DTL minus DTA. Full result body pending.
- Proposed reconciliation and destination: Taxation determines statutory tax and tax bases; Accounting owns current/deferred recognition and opening-to-closing reconciliation; Tax Reporting consumes canonical results; Jurisdiction and Standards supply effective rules.
- Design rewrite keys: `taxation`, `accounting`, `reporting`, `common/jurisdiction`, `common/standards`, `calculations/tax_reporting`.
- Future implementation acceptance: Require applicable enacted or substantively enacted rates as appropriate; distinguish balances from period movements, validate recoverability and loss utilisation, reconcile opening balances and OCI/equity allocations; exact money.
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
| B3-JURISDICTION-01 | `identity/authority/` | Stable authority identity independent of names, codes and borders | AuthorityId, AuthorityKind, provenance | Reject ambiguous reused codes; retain distinct identities |
| B3-JURISDICTION-02 | `territory/relationships/` | Versioned territorial membership, overlapping and disputed claims; no forced single hierarchy | TerritoryRef, relationship, edition | Represent overlapping claims without asserting legal supremacy |
| B3-JURISDICTION-03 | `validity/bitemporal/` | Effective and recorded intervals with explicit uncertainty | EffectiveInterval, RecordedAt, source edition | Late correction cannot change historical as-known lookup |
| B3-JURISDICTION-04 | `authority/instruments/` | References to legislation, treaties and regulations, not legal interpretation | InstrumentRef, issuer, publication, effective evidence | Missing enacted status is unknown, not enacted |
| B3-JURISDICTION-05 | `applicability/context/` | Describe supplied nexus and jurisdiction evidence; Taxation and Compliance decide applicability | JurisdictionContext, evidence refs | Multiple plausible jurisdictions remain explicit; no default tax rate |
| B3-JURISDICTION-06 | `registry/validation/` | Validate immutable edition manifests, identifiers and referential integrity; Reference Data distributes | EditionRef, digest, validation report | Reject dangling parent and invalid interval; permit explicitly typed overlap |
| B3-JURISDICTION-07 | `compatibility/mapping/` | Versioned legacy aliases and succession relationships | AliasMapping, effective interval | Territorial succession never silently substitutes historical authority |

Retained direct master anchors: OVL-054, OVL-107, OVL-154. Ledger boundary: XO-48. These are component-level trace links, not exhaustive per-clause equivalence.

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

#### OVL-003 — Tax obligations

- Common interfaces: currency, calendar, jurisdiction, common.
- Proposed obligation: Supply dated currency and jurisdiction references and exact amounts for statutory versus posted reconciliation.
- External ownership and acceptance: Taxation owns obligations; Accounting owns recognition; test reversal and effective-date mismatch without netting away differences.
- Original master acceptance: Reconcile statutory and posted balances with effective dates, reversals and provenance.

#### OVL-020 — Audit and Compliance

- Common interfaces: standards, jurisdiction, common.
- Proposed obligation: Provide versioned references and typed evidence identifiers.
- External ownership and acceptance: Audit/Compliance own assessments; test empty evidence cannot establish compliance.
- Original master acceptance: No fabricated compliance from empty assessments; independent evidence retained.

#### OVL-022 — Sovereign treasury

- Common interfaces: financial_instruments, jurisdiction, common.
- Proposed obligation: Represent sovereign instrument terms and issuer jurisdiction.
- External ownership and acceptance: Treasury owns debt register; test issuer reference does not establish debt balance.
- Original master acceptance: No competing sovereign debt or fiscal register.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-046 — Trade boundaries

- Common interfaces: jurisdiction, commodities, contracts.
- Proposed obligation: Supply origin jurisdiction, commodity identity and agreement references.
- External ownership and acceptance: Trade owns customs; test origin differs from dispatch jurisdiction without creating orders.
- Original master acceptance: No duplicate order or shipment authority.

#### OVL-061 — Group tax

- Common interfaces: jurisdiction, calendar, standards.
- Proposed obligation: Supply dated jurisdiction and legislation references.
- External ownership and acceptance: Taxation owns determination; test different effective editions without duplicate tax computation.
- Original master acceptance: One tax determination with jurisdiction and effective dates.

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
| `src/jurisdiction/applicability/context.rs` | B3-JURISDICTION-05 — Describe supplied nexus and jurisdiction evidence; Taxation and Compliance decide applicability |
| `src/jurisdiction/applicability/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/jurisdiction/authority/instruments.rs` | B3-JURISDICTION-04 — References to legislation, treaties and regulations, not legal interpretation |
| `src/jurisdiction/authority/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/jurisdiction/compatibility/mapping.rs` | B3-JURISDICTION-07 — Versioned legacy aliases and succession relationships |
| `src/jurisdiction/compatibility/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/jurisdiction/identity/authority.rs` | B3-JURISDICTION-01 — Stable authority identity independent of names, codes and borders |
| `src/jurisdiction/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/jurisdiction/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/jurisdiction/registry/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/jurisdiction/registry/validation.rs` | B3-JURISDICTION-06 — Validate immutable edition manifests, identifiers and referential integrity; Reference Data distributes |
| `src/jurisdiction/territory/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/jurisdiction/territory/relationships.rs` | B3-JURISDICTION-02 — Versioned territorial membership, overlapping and disputed claims; no forced single hierarchy |
| `src/jurisdiction/validity/bitemporal.rs` | B3-JURISDICTION-03 — Effective and recorded intervals with explicit uncertainty |
| `src/jurisdiction/validity/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/jurisdiction/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/jurisdiction/contracts.rs` | Positive, negative and boundary cases for B3-JURISDICTION-01, B3-JURISDICTION-02, B3-JURISDICTION-03, B3-JURISDICTION-04, B3-JURISDICTION-05, B3-JURISDICTION-06, B3-JURISDICTION-07. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Specify territorial and authority lineage with effective and recorded dates; no legal determination. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md`
- `src/jurisdiction/applicability/context.rs`
- `src/jurisdiction/applicability/mod.rs`
- `src/jurisdiction/authority/instruments.rs`
- `src/jurisdiction/authority/mod.rs`
- `src/jurisdiction/compatibility/mapping.rs`
- `src/jurisdiction/compatibility/mod.rs`
- `src/jurisdiction/identity/authority.rs`
- `src/jurisdiction/identity/mod.rs`
- `src/jurisdiction/mod.rs`
- `src/jurisdiction/registry/mod.rs`
- `src/jurisdiction/registry/validation.rs`
- `src/jurisdiction/territory/mod.rs`
- `src/jurisdiction/territory/relationships.rs`
- `src/jurisdiction/validity/bitemporal.rs`
- `src/jurisdiction/validity/mod.rs`
- `test_vectors/jurisdiction/vectors.json`
- `tests/jurisdiction/contracts.rs`


## Batch 22 — individual specialist source contracts

### FC-193 — `src/jurisdiction/applicability/context.rs`

- **Responsibility:** Resolve candidate jurisdiction context
- **Inputs:** Territory, authority, effective date, evidence edition
- **Outputs:** Candidate jurisdiction set with reasons
- **Invariant:** Never decide legal liability
- **Failure:** Missing or contradictory evidence
- **Semantic prerequisite:** territory/relationships.rs; validity/bitemporal.rs
- **Acceptance:** Overlapping authorities remain distinct

### FC-194 — `src/jurisdiction/applicability/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/applicability module
- **Inputs:** Qualified child declarations: src/jurisdiction/applicability/context.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/applicability/context.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-195 — `src/jurisdiction/authority/instruments.rs`

- **Responsibility:** Represent authority instrument references
- **Inputs:** Issuer ID, instrument ID, edition, validity, provenance
- **Outputs:** Validated instrument reference
- **Invariant:** No inference of legal enforceability
- **Failure:** Unknown issuer or missing provenance
- **Semantic prerequisite:** identity/authority.rs; validity/bitemporal.rs
- **Acceptance:** Repealed instrument remains historically addressable

### FC-196 — `src/jurisdiction/authority/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/authority module
- **Inputs:** Qualified child declarations: src/jurisdiction/authority/instruments.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/authority/instruments.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-197 — `src/jurisdiction/compatibility/mapping.rs`

- **Responsibility:** Map legacy jurisdiction aliases
- **Inputs:** Legacy code, edition and effective date
- **Outputs:** Unique ID or ambiguity
- **Invariant:** No silent country default
- **Failure:** Ambiguous or missing mapping
- **Semantic prerequisite:** registry/validation.rs
- **Acceptance:** Reused code without date fails

### FC-198 — `src/jurisdiction/compatibility/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/compatibility module
- **Inputs:** Qualified child declarations: src/jurisdiction/compatibility/mapping.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/compatibility/mapping.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-199 — `src/jurisdiction/identity/authority.rs`

- **Responsibility:** Define stable authority identity
- **Inputs:** Namespace, opaque ID, issuer evidence
- **Outputs:** Authority reference
- **Invariant:** Identity independent of display name
- **Failure:** Conflicting identity binding
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Renamed authority retains identity

### FC-200 — `src/jurisdiction/identity/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/identity module
- **Inputs:** Qualified child declarations: src/jurisdiction/identity/authority.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/identity/authority.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-201 — `src/jurisdiction/mod.rs`

- **Responsibility:** Declare and curate jurisdiction module
- **Inputs:** Qualified child declarations: src/jurisdiction/applicability/mod.rs, src/jurisdiction/authority/mod.rs, src/jurisdiction/compatibility/mod.rs, src/jurisdiction/identity/mod.rs, src/jurisdiction/registry/mod.rs, src/jurisdiction/territory/mod.rs, src/jurisdiction/validity/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/applicability/mod.rs; src/jurisdiction/authority/mod.rs; src/jurisdiction/compatibility/mod.rs; src/jurisdiction/identity/mod.rs; src/jurisdiction/registry/mod.rs; src/jurisdiction/territory/mod.rs; src/jurisdiction/validity/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-202 — `src/jurisdiction/registry/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/registry module
- **Inputs:** Qualified child declarations: src/jurisdiction/registry/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/registry/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-203 — `src/jurisdiction/registry/validation.rs`

- **Responsibility:** Validate jurisdiction snapshot
- **Inputs:** Authority and territory definitions, relationships, editions
- **Outputs:** Validated immutable snapshot
- **Invariant:** Reject contradictory duplicate definitions
- **Failure:** Missing reference or invalid interval
- **Semantic prerequisite:** identity/authority.rs; territory/relationships.rs
- **Acceptance:** Conflicting same-edition ID fails

### FC-204 — `src/jurisdiction/territory/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/territory module
- **Inputs:** Qualified child declarations: src/jurisdiction/territory/relationships.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/territory/relationships.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-205 — `src/jurisdiction/territory/relationships.rs`

- **Responsibility:** Represent territorial relationships
- **Inputs:** Territory IDs, relationship type, validity
- **Outputs:** Versioned relationship graph
- **Invariant:** Overlaps allowed; containment cycles forbidden
- **Failure:** Invalid endpoints or containment cycle
- **Semantic prerequisite:** Common identifiers; validity/bitemporal.rs
- **Acceptance:** Disputed territory retains competing claims

### FC-206 — `src/jurisdiction/validity/bitemporal.rs`

- **Responsibility:** Resolve effective and recorded validity
- **Inputs:** Effective interval, recording interval, query pair
- **Outputs:** Matching evidence revisions
- **Invariant:** No future knowledge leakage
- **Failure:** Inverted interval or ambiguous revision
- **Semantic prerequisite:** Common temporal
- **Acceptance:** Later correction excluded from earlier as-known query

### FC-207 — `src/jurisdiction/validity/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/validity module
- **Inputs:** Qualified child declarations: src/jurisdiction/validity/bitemporal.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/validity/bitemporal.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-452 — `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md`

- **Responsibility:** Maintain normative design for AUTHORITY-AND-VALIDITY.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; overlapping authority claims remain distinct; historical as-known query unchanged

### FC-453 — `test_vectors/jurisdiction/vectors.json`

- **Responsibility:** Portable independent oracle dataset for jurisdiction
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** overlapping authority claims remain distinct; historical as-known query unchanged

### FC-454 — `tests/jurisdiction/contracts.rs`

- **Responsibility:** Execute jurisdiction positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** overlapping authority claims remain distinct; historical as-known query unchanged


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `jurisdiction` has 18 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 48 supplement
See `specifications/jurisdiction/AUTHORITY-CLAIM-CONTRACT.md` for proposed interface, failure and replay requirements. Tax and compliance decide applicable rules; jurisdiction supplies references.


## Batch 80 — Jurisdiction closure review

See `assurance/JURISDICTION-ORIGINAL-CLOSURE-REVIEW.md` under Common. OVL-054, OVL-107 and OVL-154 have proposed dispositions, not closure. Fresh taxation rates source confirms default percentages, first-match selection, implicit active flag and string date comparisons. Jurisdiction supplies versioned scoped claims; Taxation and Accounting retain rule and recognition authority. 18 candidate contracts remain unbound individually; no new edges or package admission. Four of sixteen specialist initial reviews recorded; D4 unverified.


## Batch 111 — Jurisdiction authority refinement

Fresh full source: `rust/crates/domains/taxation/src/rates.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `e2312166f5f632813cfb632680fbef19cf6a16b9`. `default_rate` returns 20 for unknown tax types; `applicable` chooses first matching row; `flag_is_on` defaults malformed/missing to true; `covers` compares date prefixes with inclusive end; `split` rounds to two decimals; `percent_for` uses default table when absent. Preserve exact Money arithmetic and gross/net conservation, not silent defaults. No fresh jurisdiction Rust implementation inspected. These are design requirements, not legal conclusions or implemented fixes.

## Boundary
Jurisdiction owns scoped authority claims, territory relationships and applicability candidates. Taxation owns tax rules and rate choice; Standards owns adoption; Accounting owns recognition; Security verifies authority evidence; Storage persists immutable snapshots; Calendar owns date validation. No automatic legal precedence, geopolitical adjudication, tax rate invention or posting. Legacy inclusive date end must be converted explicitly to exclusive next day using Calendar; overflow or unknown convention fails. Missing active flag must not grant eligibility. Unknown jurisdiction is not global applicability. Multiple applicable authorities remain distinct until domain policy resolves them.


- FC-193: Return a sorted set of scoped candidate claims with reasons and unresolved evidence; overlapping authorities are not a precedence rule. Require subject, activity, territory, effective time and knowledge cutoff; missing required context is indeterminate.
- FC-194: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-195: Bind issuer identity, instrument revision, scope, source digest and effective/recorded intervals. Revocation is a new revision; authentication is external Security evidence, not inferred from a digest.
- FC-196: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-197: Resolve aliases by namespace, edition and effective time. Preserve leading zeros; ambiguous or missing mappings are typed outcomes, never a country fallback.
- FC-198: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-199: Use shared identity semantics FC-053–058 as candidates, not a new ID generator. Rename retains ID; succession is a relationship, not identity equality.
- FC-200: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-201: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-202: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-203: Validate all endpoints, unique revision bindings, interval order and containment acyclicity before publishing immutable snapshot. Distinct competing claims are valid data; contradictory same-revision bytes are conflict.
- FC-204: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-205: Distinguish containment, overlap, succession and claimed authority edges. Only strict containment must be acyclic at a common effective/knowledge slice; do not erase disputed claims.
- FC-206: Use validated Calendar dates and shared temporal primitives; half-open effective and recorded intervals with explicit open end. Select by both cutoffs; equal-ranked conflicting revisions are ambiguous, never input-order selected.
- FC-207: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

See `assurance/JURISDICTION-AUTHORITY-INTERFACE-CLOSURE.md`. 144 synthetic assertions passed; no Rust tests, no new edges, no D4 promotion.
