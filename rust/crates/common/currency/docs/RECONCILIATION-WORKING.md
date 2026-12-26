# Currency — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Versioned currency identity, denomination and exact conversion. Banking approves dated rates; Accounting chooses recognition policy.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-44 | Currency | OVL-052, OVL-184, OVL-200 | LC-003, LC-016, LC-017, LC-034 | Own versioned currency identity, denomination and conversion primitives; Banking retains approved dated rate authority under ADR-012. | Bind currency identity and rate provenance; validate exact declared effects without selecting rates. | Redenomination with reused code must not merge historical balances; absent approved rate refuses recognition. |

## Acceptance counterexample

Reused currency code after redenomination must not equate distinct currencies.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-052 — FX and currency

- Priority: P1 (provisional).
- Evidence: common/src/fx.rs: translation policy mixed with conversion.
- Proposed reconciliation and destination: Currency identity and conversion; Market Data rates; Accounting IAS 21 policy.
- Design rewrite keys: `common/currency`, `common/market_data`, `accounting`, `treasury`, `risk`.
- Future implementation acceptance: Historical and fair-value dates distinguished; provenance retained.
- Status: design pending; implementation deferred.


### OVL-057 — Internationalisation

- Priority: P2 (provisional).
- Evidence: Common design scope.
- Proposed reconciliation and destination: Internationalisation presentation; Currency and Calendar semantic values.
- Design rewrite keys: `common/internationalisation`, `common/currency`, `common/calendar`.
- Future implementation acceptance: Locale changes never alter authoritative values.
- Status: design pending; implementation deferred.


### OVL-066 — Fixed FX table

- Priority: P0 (provisional).
- Evidence: performance_measures/src/fx.rs: fixed rates despite rate date.
- Proposed reconciliation and destination: Market Data versioned observations; Currency conversion.
- Design rewrite keys: `common/market_data`, `common/currency`, `calculations/performance_measures`.
- Future implementation acceptance: Unavailable rate explicitly reported; no fabricated historical rate.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


### OVL-122 — Exact monetary ingress

- Priority: P0 (provisional).
- Evidence: adapters/database/src/amounts.rs: JSON numeric amounts pass through as_f64().unwrap_or(0.0); stored missing/null amounts become zero. adapters/wire/src/assurance.rs: ExpenditureDto.amount is f64.
- Proposed reconciliation and destination: Common Money owns exact decimal semantics; Wire validates canonical decimal inputs and explicit legacy conversions; Database preserves exact representations without silently substituting zero. Distinguish optional fields from corrupt required facts.
- Design rewrite keys: `adapters/database`, `adapters/wire`, `common/currency`, `accounting`.
- Future implementation acceptance: Large integers beyond binary64 exact range, fractional decimals, malformed and absent amounts are tested across HTTP, native and storage; no silent precision loss or fabricated zero.
- Status: design pending; implementation deferred.


### OVL-129 — Wire canonical calculation and error contracts

- Priority: P1 (provisional).
- Evidence: adapters/wire/src/http.rs serialises Value to JSON string and parses response from shared assurance functions; assurance.rs delegates to group_accounting pension, tax_reporting group/risk, market_risk and other calculation packages.
- Proposed reconciliation and destination: Wire owns transport representation only; Application routes to reconciled canonical calculation owners. Common owns exact value types; retain native and HTTP compatibility through explicit versioned adapters. Separate pure calculation errors from storage errors.
- Design rewrite keys: `adapters/wire`, `application`, `accounting`, `taxation`, `pensions`, `risk`, `common/currency`.
- Future implementation acceptance: Native and HTTP paths return equivalent typed results and errors for identical inputs; canonical calculator changes propagate to all consumers without duplicate arithmetic or silent defaults.
- Status: design pending; implementation deferred.


### OVL-200 — Exchange rate authority and market observations

- Priority: P0 (provisional).
- Evidence: ADR-012 assigns dated sourced rate rows to Banking and shared currency and FX primitives to Common. It distinguishes realised, unrealised and translation differences.
- Proposed reconciliation and destination: Preserve Banking rate authority under current ADR; Common Market Data supplies observations, Currency supplies exact primitives, Accounting selects policy and recognises differences. Any relocation requires an approved ADR amendment. Extends OVL-052/065/066.
- Design rewrite keys: `banking`, `accounting`, `common/currency`, `common/market_data`, `treasury`, `reporting`.
- Future implementation acceptance: Historical rate revisions remain traceable; no silent fallback; settlement, revaluation and translation reconcile independently.
- Status: design pending; implementation deferred.


## Next qualification

Retrieve original design, reconcile every clause, qualify nested file ownership, dependencies, public types, migration and independent tests. No physical source inventory is approved.


## Batch 2 — foundational responsibility contracts

Proposed semantic module families, not approved physical paths or Cargo packages. Existing specialist designs must be recovered before replacement. Each row requires executable positive, negative and boundary tests.

| ID | Candidate module family | Contract | Acceptance counterexample |
|---|---|---|---|
| CU-01 | `identity/registry` | Opaque stable currency identity independent of code; versioned issuer, validity, aliases and provenance; unknown future identities require explicit evidence. | Reused code does not merge distinct historical currencies. |
| CU-02 | `denomination/subdivision` | Represent denomination ratios as exact rationals including nondecimal subdivisions; settlement quantum is versioned policy data. | A 1/3 subdivision does not force rounded internal decimal. |
| CU-03 | `conversion/rates` | Exact directed rate with source/target identity, observation and effective time, provenance and rate version; no automatic inversion unless explicit. | Missing or zero rate refuses; inverse rational retains exactness. |
| CU-04 | `conversion/redenomination` | Versioned legal conversion ratio and effective interval; no historical balance rewrite. | Old and new denominations remain distinct even with same code. |
| CU-05 | `conversion/rounding` | Return exact rational intermediate or explicit decimal result with residual and policy evidence. Banking approves dated rates; Accounting chooses recognition. | Conversion of 1 by 1/3 cannot silently round. |
| CU-06 | `compatibility/legacy` | Preserve existing currencies.rs and fx.rs facades until consumer equivalence and migration approved. | Historical rate evidence remains readable without new legacy posting. |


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

#### OVL-014 — Equity journal preparation

- Common interfaces: financial_instruments, common, currency.
- Proposed obligation: Represent supplied nominal value and currency without defaults.
- External ownership and acceptance: Equity/Accounting own issuance and posting; test missing nominal value fails rather than assuming one.
- Original master acceptance: No hardcoded nominal value or competing posting contract.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-059 — Consolidation

- Common interfaces: common, currency, standards.
- Proposed obligation: Supply exact aggregation and dated currency and standard references.
- External ownership and acceptance: Group Accounting owns consolidation; test elimination residuals and absent control evidence.
- Original master acceptance: No fabricated parent/subsidiary facts; reconcile elimination and consolidation.

#### OVL-065 — Foreign operation translation

- Common interfaces: currency, calendar, common.
- Proposed obligation: Supply dated rate evidence and exact conversion primitives.
- External ownership and acceptance: Group Accounting owns translation; test rate orientation and preserve translation versus remeasurement distinction.
- Original master acceptance: Distinguish remeasurement from translation; complete CTA reconciliation.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-127 — Portable dump and record registry

- Common interfaces: common, currency.
- Proposed obligation: Provide lossless decimal encoding and versioned currency identity.
- External ownership and acceptance: Database owns restoration; round trip historical amounts without precision loss.
- Original master acceptance: Round-trip all supported kinds and edges, including unknown-version handling, exact money, protected journal history and encrypted content; prove completeness and atomic restoration.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-168 — Precision and independent verification coverage

- Common interfaces: common, currency.
- Proposed obligation: Provide exact decimal round trips and explicit currency identity.
- External ownership and acceptance: Ledger-core owns financial verification; test excess precision rejection at existing wire boundary without internal rounding.
- Original master acceptance: Execute exact arithmetic, wire round-trip, tamper, reversal and backend parity tests with recorded evidence; no silent skips.

#### OVL-198 — Supported storage profiles and capability refusal

- Common interfaces: common, currency.
- Proposed obligation: Provide lossless monetary and reference encoding across supported stores.
- External ownership and acceptance: Database owns capability refusal; no precision degradation.
- Original master acceptance: Unsupported capabilities refuse without silent degradation; backend conformance and migration preserve exact records and edges.

#### OVL-207 — Published API contract and versioned compatibility

- Common interfaces: common, currency.
- Proposed obligation: Provide strict decimal encoding and explicit versioned compatibility.
- External ownership and acceptance: Wire and Application own API contracts; preserve exact round trips and existing boundary restrictions.
- Original master acceptance: Bidirectional route/schema tests, exact money round trips, complete pagination and retry tests; approved migration for incompatible changes.


Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-235 — Cash projection versus journal authority

- Common interfaces: common, currency.
- Proposed obligation: Provide exact monetary aggregation with explicit currency identity.
- External ownership and acceptance: Ledger-core owns authoritative history; cash projections cannot replace journal truth.
- Original master acceptance: Exact cash-to-journal reconciliation, concurrent updates, rollback and rebuild from authoritative history.

#### OVL-242 — Accounting-specific receipt validation ownership

- Common interfaces: common, currency.
- Proposed obligation: Provide exact amounts and scoped reference comparisons.
- External ownership and acceptance: Accounting owns receipt-specific business validation; ledger-core owns invariants.
- Original master acceptance: Reject inconsistent accounts, amounts, references and source evidence on both backends; demonstrate no weaker alternative writer.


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
| CO-02 | root | currency valuation financial_math | Money representation and allocation | Currency supplies identity and denomination evidence; valuation supplies measurements; neither defines a second Money. | Allocate 1 across three recipients with explicit residual; sum equals 1. |
| CO-03 | currency | root market_data valuation internationalisation | Currency identity and denomination | Root holds opaque identity references without importing specialist registry; display symbols are not identity. | Reused code across two historical editions must not compare equal by code alone. |
| CO-05 | root | units currency financial_math statistics actuarial valuation | Generic numerical approximation | One numerical algorithm family with precision and error evidence; specialist conventions remain local. | Nonterminating division without precision policy fails. |
| CO-10 | internationalisation | currency calendar classification | Locale presentation and parsing | Canonical encoding stays in root; labels never replace identity. | Changing locale cannot change canonical amount bytes. |
| CO-18 | market_data | currency valuation financial_instruments commodities | Observed quotes and market provenance | Currency owns identity; Banking approves rates; Valuation computes estimates. | Missing rate cannot become one; conflicting quotes retain provenance. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-01 | root | currency valuation financial_math | Money wrappers | monetary/representation | Preserve currency binding and exact amount; adapters cannot round. | Round-trip historical large and fractional amounts. |
| DA-04 | root | currency valuation financial_math | Rounding engines | numeric/rounding | Specialists select policy; root executes it. | Test positive and negative ties under each declared mode. |
| DA-05 | root | currency units valuation | Residual allocation algorithms | monetary/allocation | Money allocation uses exact totals; Units retains quantity-specific semantics using generic arithmetic. | Allocate negative and positive totals with stable tie ordering. |
| DA-09 | currency | market_data internationalisation valuation | Currency code registries | identity/registry | Codes and symbols are aliases, not stable identity. | Reused historical code resolves only with edition/context. |
| DA-10 | currency | market_data valuation | Exchange pair orientation | conversion/rates | Market Data retains observation provenance; Banking approval remains external. | Reciprocal rate requires explicit precision and direction. |
| DA-11 | currency | units internationalisation | Denomination rules | denomination/subdivision | Units cannot treat currency as freely convertible dimension. | Nondecimal subdivision preserves exact fraction. |
| DA-20 | internationalisation | currency calendar classification | Locale formatting | locale/identity | Canonical root encoding never uses locale. | Locale change leaves digest input unchanged. |
| DA-33 | market_data | currency valuation financial_instruments commodities | Market quote provenance | observations/identity | Currency owns identity; Banking approves rates; no inferred price. | Conflicting quotes retain both sources. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/currency/compatibility/legacy.rs` | CU-06 — Preserve existing currencies.rs and fx.rs facades until consumer equivalence and migration approved. |
| `src/currency/compatibility/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/currency/conversion/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/currency/conversion/rates.rs` | CU-03 — Exact directed rate with source/target identity, observation and effective time, provenance and rate version; no automatic inversion unless explicit. |
| `src/currency/conversion/redenomination.rs` | CU-04 — Versioned legal conversion ratio and effective interval; no historical balance rewrite. |
| `src/currency/conversion/rounding.rs` | CU-05 — Return exact rational intermediate or explicit decimal result with residual and policy evidence. Banking approves dated rates; Accounting chooses recognition. |
| `src/currency/denomination/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/currency/denomination/subdivision.rs` | CU-02 — Represent denomination ratios as exact rationals including nondecimal subdivisions; settlement quantum is versioned policy data. |
| `src/currency/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/currency/identity/registry.rs` | CU-01 — Opaque stable currency identity independent of code; versioned issuer, validity, aliases and provenance; unknown future identities require explicit evidence. |
| `src/currency/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/currency/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/currency/contracts.rs` | Positive, negative and boundary cases for CU-01, CU-02, CU-03, CU-04, CU-05, CU-06. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Specify historical identity, nondecimal subdivision and redenomination evidence; reject ambiguous code reuse. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/currency/IDENTITY-AND-DENOMINATION.md`
- `src/currency/compatibility/legacy.rs`
- `src/currency/compatibility/mod.rs`
- `src/currency/conversion/mod.rs`
- `src/currency/conversion/rates.rs`
- `src/currency/conversion/redenomination.rs`
- `src/currency/conversion/rounding.rs`
- `src/currency/denomination/mod.rs`
- `src/currency/denomination/subdivision.rs`
- `src/currency/identity/mod.rs`
- `src/currency/identity/registry.rs`
- `src/currency/mod.rs`
- `test_vectors/currency/vectors.json`
- `tests/currency/contracts.rs`


## Batch 21 — individual specialist source contracts

### FC-157 — `src/currency/compatibility/legacy.rs`

- **Responsibility:** Legacy currency lookup and conversion facade
- **Inputs:** Legacy code, date, rate evidence
- **Outputs:** Resolved identity or conversion result
- **Invariant:** Delegate to registry and conversion; preserve legacy errors
- **Failure:** Ambiguous code or unsupported format
- **Semantic prerequisite:** identity/registry.rs; conversion/rates.rs
- **Acceptance:** Reused code without date fails

### FC-158 — `src/currency/compatibility/mod.rs`

- **Responsibility:** Declare and curate currency/compatibility module
- **Inputs:** Qualified child declarations: src/currency/compatibility/legacy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/compatibility/legacy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-159 — `src/currency/conversion/mod.rs`

- **Responsibility:** Declare and curate currency/conversion module
- **Inputs:** Qualified child declarations: src/currency/conversion/rates.rs, src/currency/conversion/redenomination.rs, src/currency/conversion/rounding.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/conversion/rates.rs; src/currency/conversion/redenomination.rs; src/currency/conversion/rounding.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-160 — `src/currency/conversion/rates.rs`

- **Responsibility:** Directed rate evidence
- **Inputs:** Source and target IDs, positive rational rate, effective and observation times, provenance
- **Outputs:** Validated directed rate
- **Invariant:** No automatic rate selection or inversion
- **Failure:** Zero rate, missing evidence, wrong pair
- **Semantic prerequisite:** numeric/fractions; currency/identity/registry.rs
- **Acceptance:** 2 target per source converts 3 to 6, inverse only explicitly

### FC-161 — `src/currency/conversion/redenomination.rs`

- **Responsibility:** Historical legal denomination transition
- **Inputs:** Old and new IDs, positive ratio, effective interval, legal reference
- **Outputs:** Versioned transition evidence
- **Invariant:** Never rewrite original balances
- **Failure:** Missing authority or ambiguous transition
- **Semantic prerequisite:** currency/identity/registry.rs; numeric/fractions
- **Acceptance:** 1000 old to 1 new preserves original 1000 record

### FC-162 — `src/currency/conversion/rounding.rs`

- **Responsibility:** Currency-specific conversion boundary policy
- **Inputs:** Exact rational result, quantum, mode, policy version
- **Outputs:** Quantized amount and exact residual
- **Invariant:** Delegate rounding to Common numeric; no implicit scale
- **Failure:** Missing policy or forbidden loss
- **Semantic prerequisite:** numeric/rounding; monetary/conversion
- **Acceptance:** 1/3 at quantum 0.01 yields 0.33 and residual 1/300 under nearest

### FC-163 — `src/currency/denomination/mod.rs`

- **Responsibility:** Declare and curate currency/denomination module
- **Inputs:** Qualified child declarations: src/currency/denomination/subdivision.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/denomination/subdivision.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-164 — `src/currency/denomination/subdivision.rs`

- **Responsibility:** Versioned denomination relationships
- **Inputs:** Currency ID, rational subdivision, validity, source
- **Outputs:** Validated denomination graph
- **Invariant:** Positive ratios; consistent cycles; no decimal-only assumption
- **Failure:** Contradictory ratio or unknown identity
- **Semantic prerequisite:** numeric/fractions; currency/identity/registry.rs
- **Acceptance:** 1 major = 12 minor is valid

### FC-165 — `src/currency/identity/mod.rs`

- **Responsibility:** Declare and curate currency/identity module
- **Inputs:** Qualified child declarations: src/currency/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-166 — `src/currency/identity/registry.rs`

- **Responsibility:** Stable currency identity resolution
- **Inputs:** Opaque ID or alias, effective date, edition and provenance
- **Outputs:** Unique identity or explicit unresolved result
- **Invariant:** Code reuse never merges identities
- **Failure:** Ambiguous alias, conflicting edition
- **Semantic prerequisite:** primitives/identifiers; temporal
- **Acceptance:** Two historical currencies sharing code remain distinct

### FC-167 — `src/currency/mod.rs`

- **Responsibility:** Declare and curate currency module
- **Inputs:** Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/compatibility/mod.rs; src/currency/conversion/mod.rs; src/currency/denomination/mod.rs; src/currency/identity/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-440 — `specifications/currency/IDENTITY-AND-DENOMINATION.md`

- **Responsibility:** Maintain normative design for IDENTITY-AND-DENOMINATION.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational

### FC-441 — `test_vectors/currency/vectors.json`

- **Responsibility:** Portable independent oracle dataset for currency
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational

### FC-442 — `tests/currency/contracts.rs`

- **Responsibility:** Execute currency positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `currency` has 14 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 38 — Source reconciliation

Batch 38: SRC-003, SRC-006–009 require exact denomination and rate semantics; see ../assurance/SOURCE-RECONCILIATION.md.

## Batch 39 source obligations

- SRC-011: Currency: validated code and explicit conversion quantization policy; retain exact intermediate and separate wire scale from display scale. Acceptance: Unknown XYZ rejected; JPY/KWD and six-place wire round-trip; same-currency identity.
- SRC-012: Currency: immutable versioned reference snapshots with validity intervals, provenance and explicit unavailable minor units. Acceptance: Historical redenomination, overlapping editions, missing minor units; independent catalogue comparison.
See `../assurance/SOURCE-RECONCILIATION.md` for evidence.


## Batch 43 — original design evidence

## currency

Original: [CURRENCY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/currency/CURRENCY-DESIGN.md); blob `5182f7e3b4c568b4928582775f023bce7c8ae712`; retrieved text length 63400 characters.

Proposed contract: CurrencyId and immutable denomination revision; code lookup is contextual and fallible. Preserve active, withdrawn, historical, non-ISO and custom units. No implicit two-decimal fallback. Exact conversion uses supplied rate and explicit rounding policy; no rate acquisition. Registry updates authenticated and offline reproducible.

Acceptance vectors (not executed): Unknown code; reused code across revisions; redenomination; missing minor units; same-unit conversion; JPY/KWD; six-place wire versus display precision.

Migration: retain legacy public interfaces as adapters until consumer inventory and conformance pass; do not create a competing authority. Full original requirement mapping and approval remain pending.



## Batch 48 supplement
See `specifications/currency/DENOMINATION-HISTORY-CONTRACT.md` for proposed interface, failure and replay requirements. Money owns arithmetic; FX owns translation; currency owns denomination metadata.


## Batch 77 — Currency closure review
Seven existing currency-linked findings OVL-052/057/066/107/122/129/200 have proposed dispositions in `assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original heading inventory and static catalogue source reviewed; full clause comparison, FC binding and executable evidence pending. No register status or package allocation changed.
