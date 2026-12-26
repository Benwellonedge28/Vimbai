# Units — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Exact quantities, dimensions and conversion. Catalogue product and Inventory stock ownership.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-46 | Units | OVL-055 | LC-003, LC-018, LC-019 | Own quantity identity, dimensional compatibility and exact conversion. | Validate declared monetary allocation evidence; never sum incompatible quantities as money. | Mass and volume cannot be added without evidenced conversion; allocation residual remains explicit. |

## Acceptance counterexample

Mass and volume cannot be added without an evidenced conversion.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-055 — Commodities and units

- Priority: P2 (provisional).
- Evidence: Common and Catalogue design scope.
- Proposed reconciliation and destination: Commodities reference identity; Units quantities; Catalogue commercial products.
- Design rewrite keys: `common/commodities`, `common/units`, `catalogue`, `inventory`, `costing`.
- Future implementation acceptance: Precise quantities and linked product identities.
- Status: design pending; implementation deferred.


### OVL-079 — Inventory costing methods

- Priority: P0 (provisional).
- Evidence: performance_measures/src/inventory.rs; domains/assets/src/inventory.rs.
- Proposed reconciliation and destination: Inventory cost layers; Units quantities; Accounting framework policy; canonical calculation.
- Design rewrite keys: `inventory`, `assets`, `accounting`, `costing`, `common/units`, `calculations/performance_measures`.
- Future implementation acceptance: Fractional quantities, exact money and framework-permitted methods.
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


## Batch 2 — foundational responsibility contracts

Proposed semantic module families, not approved physical paths or Cargo packages. Existing specialist designs must be recovered before replacement. Each row requires executable positive, negative and boundary tests.

| ID | Candidate module family | Contract | Acceptance counterexample |
|---|---|---|---|
| UN-01 | `dimensions/algebra` | Canonical dimension vectors with exact integer exponents and semantic quantity kind; distinguish dimensionless ratios from counts and angles. | Mass plus volume refuses. |
| UN-02 | `identity/registry` | Versioned unit identity, symbol aliases, dimension and provenance; no global symbol uniqueness assumption. | Ambiguous symbol requires context. |
| UN-03 | `conversion/linear` | Exact rational scale conversion; compose factors without rounding. | Round trip through rational factors preserves quantity. |
| UN-04 | `conversion/affine` | Distinguish absolute affine values from differences; offset only applies to absolute quantities. | Temperature interval never receives absolute offset. |
| UN-05 | `conversion/contextual` | Require explicit density, time or other contextual evidence for cross-dimension transforms; never infer commodity facts. | Volume-to-mass without density refuses. |
| UN-06 | `quantities/allocation` | Use Common exact numeric and allocation primitives; Units owns dimensional checks, not inventory or monetary posting. | Allocation preserves quantity and unit identity. |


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

#### OVL-005 — Transport and Logistics

- Common interfaces: units, economic_events, common.
- Proposed obligation: Represent distance, duration and trip/consignment references without equating them.
- External ownership and acceptance: Transport and Logistics own distinct lifecycles; test one trip carrying multiple consignments.
- Original master acceptance: No duplicate trip or consignment authority.

#### OVL-006 — Assets inventory

- Common interfaces: units, valuation, common.
- Proposed obligation: Supply exact quantity and measurement inputs, not stock balances.
- External ownership and acceptance: Inventory owns stock; test asset reference cannot create a competing quantity register.
- Original master acceptance: Asset register no longer maintains competing stock balances.

#### OVL-007 — Inventory valuation

- Common interfaces: units, valuation, standards, common.
- Proposed obligation: Supply exact quantities and amounts and versioned measurement evidence.
- External ownership and acceptance: Inventory/Costing/Accounting own layers and policy; test fractional quantity conservation and reject unsupported method.
- Original master acceptance: Exact quantities and amounts; framework-specific methods; reject invalid stock movements.

#### OVL-035 — Department allocation

- Common interfaces: common, units.
- Proposed obligation: Provide exact weighted allocation with validated drivers and conservation.
- External ownership and acceptance: Costing/Accounting/ledger own application and commitment; test zero total driver fails and residual conserved.
- Original master acceptance: Conserve totals, validate drivers, prevent duplicate allocation and require commitment evidence.

#### OVL-039 — Environmental financial boundaries

- Common interfaces: units, common.
- Proposed obligation: Provide exact environmental quantities and monetary representation separately.
- External ownership and acceptance: Environmental/Accounting own facts and recognition; test emissions units cannot be added to money.
- Original master acceptance: No competing recognised balances.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-063 — Labour variance

- Common interfaces: units, common.
- Proposed obligation: Supply exact labour quantities and signed differences.
- External ownership and acceptance: Variance owns formula; test hours versus output-scaled standards and component reconciliation.
- Original master acceptance: Explicit sign convention and output-scaled standards; reconcile components.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-133 — Operational telemetry target drift

- Common interfaces: common, units.
- Proposed obligation: Represent missing observations separately from measured zero and attach units.
- External ownership and acceptance: Monitoring owns collection; missing sample must not become healthy zero.
- Original master acceptance: Every required deployed process is observed; absent metrics are distinguishable from healthy zero values; no retired service targets or false environment labels.

#### OVL-134 — Dashboard and metric contract reconciliation

- Common interfaces: units, common.
- Proposed obligation: Provide explicit quantity units and stable reference values.
- External ownership and acceptance: Monitoring owns dashboards; reject incompatible unit comparisons.
- Original master acceptance: Dashboards and alerts query emitted metrics with tested units, labels and missing-data semantics; provisioning verifies unique identities.

#### OVL-135 — Memory utilisation alert arithmetic

- Common interfaces: common, units.
- Proposed obligation: Provide exact ratio arithmetic and explicit undefined denominator.
- External ownership and acceptance: Monitoring owns alert policy; test 50/100, 95/100 and absent capacity without floats.
- Original master acceptance: Rule tests demonstrate 50% does not trigger a 90% threshold, 95% does after duration, and missing capacity is not reported as healthy.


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
| CO-01 | root | currency units financial_math statistics actuarial valuation | Decimal representation and checked arithmetic | All consume the same decimal/integer/rational primitives; no local decimal wrapper with independent rounding. | Compare exact 0.1 + 0.2 across consumers; reject implicit float conversion. |
| CO-04 | units | commodities financial_instruments valuation | Dimensional algebra and conversion | Commodity quality supplies context; Units owns conversion mathematics; no currency conversion via generic unit factor. | Reject addition of mass and volume without explicit contextual conversion. |
| CO-05 | root | units currency financial_math statistics actuarial valuation | Generic numerical approximation | One numerical algorithm family with precision and error evidence; specialist conventions remain local. | Nonterminating division without precision policy fails. |
| CO-11 | commodities | units market_data valuation | Commodity identity and quality specifications | Units owns conversions; Market Data owns observed prices; inventory owns holdings. | Grade mismatch prevents treating two quotes as interchangeable. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-02 | root | units statistics actuarial | Decimal wrappers | numeric/decimal | Preserve scale-sensitive encodings separately from numeric equality. | Compare 1.00 and 1 numerically without rewriting historical bytes. |
| DA-03 | root | units calendar financial_math | Fraction implementations | numeric/fractions | Preserve exact numerator and denominator; reject zero denominator. | One third multiplied by three equals one exactly. |
| DA-05 | root | currency units valuation | Residual allocation algorithms | monetary/allocation | Money allocation uses exact totals; Units retains quantity-specific semantics using generic arithmetic. | Allocate negative and positive totals with stable tie ordering. |
| DA-11 | currency | units internationalisation | Denomination rules | denomination/subdivision | Units cannot treat currency as freely convertible dimension. | Nondecimal subdivision preserves exact fraction. |
| DA-12 | units | commodities valuation | Unit conversion tables | conversion/linear | Contextual density and quality evidence remain separate. | Reject mass-to-volume without contextual evidence. |
| DA-13 | units | commodities financial_instruments | Dimensional algebra | dimensions/algebra | Instrument contract multiplier remains instrument term. | Reject incompatible dimensions even with equal numeric value. |
| DA-21 | commodities | market_data valuation units | Commodity grade definitions | grades/specifications | Market observations retain grade reference; Units handles conversion. | Different purity grades cannot be substituted silently. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/units/conversion/affine.rs` | UN-04 — Distinguish absolute affine values from differences; offset only applies to absolute quantities. |
| `src/units/conversion/contextual.rs` | UN-05 — Require explicit density, time or other contextual evidence for cross-dimension transforms; never infer commodity facts. |
| `src/units/conversion/linear.rs` | UN-03 — Exact rational scale conversion; compose factors without rounding. |
| `src/units/conversion/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/units/dimensions/algebra.rs` | UN-01 — Canonical dimension vectors with exact integer exponents and semantic quantity kind; distinguish dimensionless ratios from counts and angles. |
| `src/units/dimensions/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/units/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/units/identity/registry.rs` | UN-02 — Versioned unit identity, symbol aliases, dimension and provenance; no global symbol uniqueness assumption. |
| `src/units/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/units/quantities/allocation.rs` | UN-06 — Use Common exact numeric and allocation primitives; Units owns dimensional checks, not inventory or monetary posting. |
| `src/units/quantities/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/units/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/units/contracts.rs` | Positive, negative and boundary cases for UN-01, UN-02, UN-03, UN-04, UN-05, UN-06. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/units/DIMENSIONAL-ALGEBRA.md` | Specify dimension equality, affine versus linear conversion and exact rational factors. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/units/DIMENSIONAL-ALGEBRA.md`
- `src/units/conversion/affine.rs`
- `src/units/conversion/contextual.rs`
- `src/units/conversion/linear.rs`
- `src/units/conversion/mod.rs`
- `src/units/dimensions/algebra.rs`
- `src/units/dimensions/mod.rs`
- `src/units/identity/mod.rs`
- `src/units/identity/registry.rs`
- `src/units/mod.rs`
- `src/units/quantities/allocation.rs`
- `src/units/quantities/mod.rs`
- `test_vectors/units/vectors.json`
- `tests/units/contracts.rs`


## Batch 21 — individual specialist source contracts

### FC-168 — `src/units/conversion/affine.rs`

- **Responsibility:** Affine absolute quantity conversion
- **Inputs:** Value, source/target unit, exact scale and offset, quantity kind
- **Outputs:** Exact rational result
- **Invariant:** Offset applies only to absolute values
- **Failure:** Incompatible kinds or zero scale
- **Semantic prerequisite:** units/identity/registry.rs; numeric/fractions
- **Acceptance:** 0 Celsius maps to 273.15 kelvin; difference 1 maps to 1

### FC-169 — `src/units/conversion/contextual.rs`

- **Responsibility:** Evidence-dependent cross-dimension conversion
- **Inputs:** Quantity, contextual relation, validity, provenance
- **Outputs:** Exact or bounded result with evidence
- **Invariant:** Never infer density or time from unit symbols
- **Failure:** Missing or expired evidence
- **Semantic prerequisite:** units/dimensions/algebra.rs; numeric/fractions
- **Acceptance:** Litres to kilograms fails without density

### FC-170 — `src/units/conversion/linear.rs`

- **Responsibility:** Exact same-dimension scale conversion
- **Inputs:** Quantity, source and target scale
- **Outputs:** Exact rational quantity
- **Invariant:** Compose scales before rounding
- **Failure:** Zero factor or incompatible kind
- **Semantic prerequisite:** units/identity/registry.rs; numeric/fractions
- **Acceptance:** 1 metre to 100 centimetres and back is exact

### FC-171 — `src/units/conversion/mod.rs`

- **Responsibility:** Declare and curate units/conversion module
- **Inputs:** Qualified child declarations: src/units/conversion/affine.rs, src/units/conversion/contextual.rs, src/units/conversion/linear.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/conversion/affine.rs; src/units/conversion/contextual.rs; src/units/conversion/linear.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-172 — `src/units/dimensions/algebra.rs`

- **Responsibility:** Canonical dimensional algebra
- **Inputs:** Dimension vectors, integer exponents, semantic kind
- **Outputs:** Normalized vector and kind
- **Invariant:** Checked exponents; distinguish count and angle
- **Failure:** Incompatible addition or exponent exhaustion
- **Semantic prerequisite:** numeric/integer; primitives
- **Acceptance:** Length times length gives area; length plus time fails

### FC-173 — `src/units/dimensions/mod.rs`

- **Responsibility:** Declare and curate units/dimensions module
- **Inputs:** Qualified child declarations: src/units/dimensions/algebra.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/dimensions/algebra.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-174 — `src/units/identity/mod.rs`

- **Responsibility:** Declare and curate units/identity module
- **Inputs:** Qualified child declarations: src/units/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-175 — `src/units/identity/registry.rs`

- **Responsibility:** Versioned unit identity
- **Inputs:** ID or alias, system, edition, validity
- **Outputs:** Unique unit definition
- **Invariant:** Symbols alone not globally unique
- **Failure:** Ambiguous symbol or conflicting definition
- **Semantic prerequisite:** primitives/identifiers; units/dimensions/algebra.rs
- **Acceptance:** US and imperial gallon resolve separately

### FC-176 — `src/units/mod.rs`

- **Responsibility:** Declare and curate units module
- **Inputs:** Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/conversion/mod.rs; src/units/dimensions/mod.rs; src/units/identity/mod.rs; src/units/quantities/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-177 — `src/units/quantities/allocation.rs`

- **Responsibility:** Dimension-aware quantity allocation
- **Inputs:** Quantity, compatible weights, explicit quantum and tie order
- **Outputs:** Shares and residual evidence
- **Invariant:** Delegate exact allocation; conserve quantity
- **Failure:** Invalid weights or incompatible dimensions
- **Semantic prerequisite:** monetary/allocation or shared numeric allocation after qualification; units/dimensions/algebra.rs
- **Acceptance:** Three shares of 1 metre sum to exactly 1 metre

### FC-178 — `src/units/quantities/mod.rs`

- **Responsibility:** Declare and curate units/quantities module
- **Inputs:** Qualified child declarations: src/units/quantities/allocation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/quantities/allocation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-446 — `specifications/units/DIMENSIONAL-ALGEBRA.md`

- **Responsibility:** Maintain normative design for DIMENSIONAL-ALGEBRA.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 1 metre equals 100 centimetres; incompatible dimensions reject

### FC-447 — `test_vectors/units/vectors.json`

- **Responsibility:** Portable independent oracle dataset for units
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 1 metre equals 100 centimetres; incompatible dimensions reject

### FC-448 — `tests/units/contracts.rs`

- **Responsibility:** Execute units positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 1 metre equals 100 centimetres; incompatible dimensions reject


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `units` has 14 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 43 — original design evidence

## units

Original: [UNITS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/units/UNITS-DESIGN.md); blob `9d90742eb0d3b764136a062c43311490ec6462e2`; retrieved text length 98095 characters.

Proposed contract: Quantity is not Money. Dimension vectors, exact rational scale and affine offsets; distinguish absolute temperature from differences. Context-dependent packaging and density conversions require explicit evidence. Inventory valuation and costing remain outside Common.

Acceptance vectors (not executed): Reject incompatible dimensions; Celsius/Kelvin absolute and delta; exact rational round trip; package revision; unknown unit; large magnitude and resource exhaustion.

Migration: retain legacy public interfaces as adapters until consumer inventory and conformance pass; do not create a competing authority. Full original requirement mapping and approval remain pending.



## Batch 48 supplement
See `specifications/units/CONVERSION-EVIDENCE-CONTRACT.md` for proposed interface, failure and replay requirements. Units owns dimensional algebra; commodities owns grades; money owns monetary arithmetic.


## Batch 78 — Units closure

Original retrieved at pinned commit; opening and headings reviewed. See assurance/UNITS-ORIGINAL-CLOSURE-REVIEW.md for section mapping, OVL-055/079/107 and concrete conversion obligations. Earlier missing-original status is superseded only for retrieval, not full comparison.
