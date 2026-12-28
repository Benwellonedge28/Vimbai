# Market Data — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Sourced observations, timestamps and revisions. Integrations ingestion; Banking approved rates.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-52 | Market data | OVL-050, OVL-052, OVL-200 | LC-019, LC-021, LC-034 | Own sourced observations, timestamps and revisions; Banking owns approved exchange rates. | Bind selected observation provenance when required; no feed ingestion or price fallback. | Revised market quote cannot silently replace committed valuation evidence. |

## Acceptance counterexample

Revised quote must not replace committed evidence silently.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-050 — Option valuation

- Priority: P1 (provisional).
- Evidence: Treasury FX and Market Risk options: overlapping Black–Scholes; full comparison pending.
- Proposed reconciliation and destination: Valuation pricing; Statistics probability; Market Data observations; Risk exposure.
- Design rewrite keys: `common/valuation`, `common/statistics`, `common/market_data`, `treasury`, `risk`, `calculations/treasury_fx`, `calculations/market_risk`.
- Future implementation acceptance: Canonical pricing and Greeks with verified formulas and units.
- Status: design pending; implementation deferred.


### OVL-052 — FX and currency

- Priority: P1 (provisional).
- Evidence: common/src/fx.rs: translation policy mixed with conversion.
- Proposed reconciliation and destination: Currency identity and conversion; Market Data rates; Accounting IAS 21 policy.
- Design rewrite keys: `common/currency`, `common/market_data`, `accounting`, `treasury`, `risk`.
- Future implementation acceptance: Historical and fair-value dates distinguished; provenance retained.
- Status: design pending; implementation deferred.


### OVL-066 — Fixed FX table

- Priority: P0 (provisional).
- Evidence: performance_measures/src/fx.rs: fixed rates despite rate date.
- Proposed reconciliation and destination: Market Data versioned observations; Currency conversion.
- Design rewrite keys: `common/market_data`, `common/currency`, `calculations/performance_measures`.
- Future implementation acceptance: Unavailable rate explicitly reported; no fabricated historical rate.
- Status: design pending; implementation deferred.


### OVL-105 — GraphQL facade

- Priority: P0 (provisional).
- Evidence: platform/integrations/src/graphql.rs: fixed rows, ignored filters, nonpersistent mutations, unknown FX at 1.
- Proposed reconciliation and destination: Integrations interface; Application commands; domains and database authoritative results.
- Design rewrite keys: `platform/integrations`, `application`, `accounting`, `common/market_data`.
- Future implementation acceptance: Real queries and persistence; unknown rates refused; no false success.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


### OVL-151 — Financial instrument fair value and interest

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents flat 2% fair value movement and interest applied once without date basis.
- Proposed reconciliation and destination: Valuation owns measurement methods, Market Data observations, Financial Math effective-interest schedules, Accounting classification and recognition; Investment supplies holdings.
- Design rewrite keys: `accounting`, `investment`, `common/valuation`, `common/market_data`, `common/financial_math`, `calculations/ifrs`.
- Future implementation acceptance: No fabricated price changes; use dated valuation evidence and effective-interest schedule with applicable day count; reconcile amortised cost, OCI and profit or loss movements.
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

### market_data — proposed module responsibilities

- **B6-MARKET_DATA-01**: `observations/identity/` — Immutable observation identity binds instrument or commodity, venue, quote kind, source and edition; distinguish bid, ask, trade, indicative and fixing. Acceptance: Two venues at the same instant remain distinct; missing quote is not zero. Master anchors: OVL-050, OVL-151.
- **B6-MARKET_DATA-02**: `observations/time/` — Record observation, publication and acquisition times separately with Calendar semantics; as-of selection uses only information available at the declared cutoff. Acceptance: A late correction cannot leak into an earlier knowledge-time valuation. Master anchors: OVL-052, OVL-066.
- **B6-MARKET_DATA-03**: `quotes/normalisation/` — Exact decimal quote, currency pair orientation, unit, lot and price basis; retain original representation and conversion evidence. Acceptance: Inverse FX quote uses exact rational or bounded decimal result; reject zero denominator. Master anchors: OVL-052, OVL-200.
- **B6-MARKET_DATA-04**: `series/revisions/` — Append revisions and cancellation evidence with stable lineage; preserve original observations and immutable dataset edition references. Acceptance: Revised quote does not change a pinned historical result. Master anchors: OVL-107, OVL-200.
- **B6-MARKET_DATA-05**: `quality/eligibility/` — Represent freshness, gaps, conflicts, source quality and indicative status; supplied selection policy is versioned, never invented. Acceptance: Stale or conflicting quotes return explicit status; no universal freshness threshold. Master anchors: OVL-066, OVL-105.
- **B6-MARKET_DATA-06**: `curves/observations/` — Represent dated curve knots and tenor conventions; Financial Math owns interpolation and discount arithmetic. Acceptance: Reject incompatible day-count or duplicate ambiguous knots; no hidden extrapolation. Master anchors: OVL-050, OVL-151.
- **B6-MARKET_DATA-07**: `selection/evidence/` — Pure deterministic selection from supplied snapshots with explicit ordering, tie policy and provenance; no network access. Acceptance: Permutation of input preserves selection or explicit ambiguity. Master anchors: OVL-066, OVL-200.
- **B6-MARKET_DATA-08**: `exchange_rates/authority/` — Distinguish external market observations from Banking-approved exchange-rate evidence; Currency owns conversion. Acceptance: A market quote cannot impersonate an approved posting rate. Master anchors: OVL-052, OVL-200.
- **B6-MARKET_DATA-09**: `datasets/portability/` — Versioned portable observation envelopes with canonical encoding, source identifiers and integrity references; Reference Data and Integrations own acquisition and distribution. Acceptance: Offline replay of the same edition produces identical selection; absent edition fails explicitly. Master anchors: OVL-107, OVL-105.


## Collective reconciliation batch 7 — Indirect master findings, tranche 1

40 of 240 indirect findings individually assessed. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-010 — Finance investment monitoring

- Common interfaces: financial_instruments, market_data, common.
- Proposed obligation: Supply instrument identity and dated observations without holdings state.
- External ownership and acceptance: Investment owns holdings; test quote update does not create a holding.
- Original master acceptance: Single holdings authority; Finance consumes it.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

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
| CO-03 | currency | root market_data valuation internationalisation | Currency identity and denomination | Root holds opaque identity references without importing specialist registry; display symbols are not identity. | Reused code across two historical editions must not compare equal by code alone. |
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-11 | commodities | units market_data valuation | Commodity identity and quality specifications | Units owns conversions; Market Data owns observed prices; inventory owns holdings. | Grade mismatch prevents treating two quotes as interchangeable. |
| CO-13 | financial_instruments | contracts market_data valuation actuarial | Instrument-specific terms and identity | Contract primitives reused; no holdings, SPPI decision or pricing engine. | Two instruments with same label but distinct terms remain distinct. |
| CO-18 | market_data | currency valuation financial_instruments commodities | Observed quotes and market provenance | Currency owns identity; Banking approves rates; Valuation computes estimates. | Missing rate cannot become one; conflicting quotes retain provenance. |
| CO-19 | valuation | market_data financial_math statistics actuarial | Reusable valuation methods and result evidence | Consume observations and math; Accounting selects recognition policy; no authoritative posting. | Same pinned inputs and method reproduce result and error evidence. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-09 | currency | market_data internationalisation valuation | Currency code registries | identity/registry | Codes and symbols are aliases, not stable identity. | Reused historical code resolves only with edition/context. |
| DA-10 | currency | market_data valuation | Exchange pair orientation | conversion/rates | Market Data retains observation provenance; Banking approval remains external. | Reciprocal rate requires explicit precision and direction. |
| DA-15 | calendar | jurisdiction standards contracts market_data | Date interval predicates | intervals/boundaries | Each specialist owns meaning of effective interval. | Adjacent half-open intervals never overlap. |
| DA-16 | calendar | internationalisation market_data | Timezone resolution | temporal/zones | Presentation remains Internationalisation; observed instant stays immutable. | Ambiguous local time requires explicit resolution. |
| DA-21 | commodities | market_data valuation units | Commodity grade definitions | grades/specifications | Market observations retain grade reference; Units handles conversion. | Different purity grades cannot be substituted silently. |
| DA-24 | financial_instruments | market_data valuation actuarial | Instrument terms and payoff descriptors | terms/cash_flows | Valuation evaluates payoff; Accounting classifies; no competing instrument identity. | Same ticker with distinct terms remains distinct. |
| DA-27 | financial_math | valuation market_data | Curve interpolation | curves/interpolation | Market Data owns observed nodes, not interpolation authority. | Extrapolation without declared policy fails. |
| DA-33 | market_data | currency valuation financial_instruments commodities | Market quote provenance | observations/identity | Currency owns identity; Banking approves rates; no inferred price. | Conflicting quotes retain both sources. |
| DA-34 | valuation | financial_math statistics actuarial market_data | Measurement methodology and result evidence | methods/registry | No duplicate math or market registry; Accounting chooses recognition. | Pinned method and inputs reproduce estimate and uncertainty. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/market_data/curves/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/curves/observations.rs` | B6-MARKET_DATA-06 — Represent dated curve knots and tenor conventions; Financial Math owns interpolation and discount arithmetic. |
| `src/market_data/datasets/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/datasets/portability.rs` | B6-MARKET_DATA-09 — Versioned portable observation envelopes with canonical encoding, source identifiers and integrity references; Reference Data and Integrations own acquisition and distribution. |
| `src/market_data/exchange_rates/authority.rs` | B6-MARKET_DATA-08 — Distinguish external market observations from Banking-approved exchange-rate evidence; Currency owns conversion. |
| `src/market_data/exchange_rates/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/observations/identity.rs` | B6-MARKET_DATA-01 — Immutable observation identity binds instrument or commodity, venue, quote kind, source and edition; distinguish bid, ask, trade, indicative and fixing. |
| `src/market_data/observations/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/observations/time.rs` | B6-MARKET_DATA-02 — Record observation, publication and acquisition times separately with Calendar semantics; as-of selection uses only information available at the declared cutoff. |
| `src/market_data/quality/eligibility.rs` | B6-MARKET_DATA-05 — Represent freshness, gaps, conflicts, source quality and indicative status; supplied selection policy is versioned, never invented. |
| `src/market_data/quality/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/quotes/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/quotes/normalisation.rs` | B6-MARKET_DATA-03 — Exact decimal quote, currency pair orientation, unit, lot and price basis; retain original representation and conversion evidence. |
| `src/market_data/selection/evidence.rs` | B6-MARKET_DATA-07 — Pure deterministic selection from supplied snapshots with explicit ordering, tie policy and provenance; no network access. |
| `src/market_data/selection/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/series/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/series/revisions.rs` | B6-MARKET_DATA-04 — Append revisions and cancellation evidence with stable lineage; preserve original observations and immutable dataset edition references. |
| `test_vectors/market_data/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/market_data/contracts.rs` | Positive, negative and boundary cases for B6-MARKET_DATA-01, B6-MARKET_DATA-02, B6-MARKET_DATA-03, B6-MARKET_DATA-04, B6-MARKET_DATA-05, B6-MARKET_DATA-06, B6-MARKET_DATA-07, B6-MARKET_DATA-08, B6-MARKET_DATA-09. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/market_data/OBSERVATION-PROVENANCE.md` | Specify quote orientation, source revisions and observation eligibility without official rate approval. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/market_data/OBSERVATION-PROVENANCE.md`
- `src/market_data/curves/mod.rs`
- `src/market_data/curves/observations.rs`
- `src/market_data/datasets/mod.rs`
- `src/market_data/datasets/portability.rs`
- `src/market_data/exchange_rates/authority.rs`
- `src/market_data/exchange_rates/mod.rs`
- `src/market_data/mod.rs`
- `src/market_data/observations/identity.rs`
- `src/market_data/observations/mod.rs`
- `src/market_data/observations/time.rs`
- `src/market_data/quality/eligibility.rs`
- `src/market_data/quality/mod.rs`
- `src/market_data/quotes/mod.rs`
- `src/market_data/quotes/normalisation.rs`
- `src/market_data/selection/evidence.rs`
- `src/market_data/selection/mod.rs`
- `src/market_data/series/mod.rs`
- `src/market_data/series/revisions.rs`
- `test_vectors/market_data/vectors.json`
- `tests/market_data/contracts.rs`


## Batch 25 — individual specialist source contracts

### FC-363 — `src/market_data/curves/mod.rs`

- **Responsibility:** Declare and curate market_data/curves module
- **Inputs:** Qualified child declarations: src/market_data/curves/observations.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/curves/observations.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-364 — `src/market_data/curves/observations.rs`

- **Responsibility:** Represent observed curve knots without fitting
- **Inputs:** Instrument, maturity, quote basis, observations
- **Outputs:** Versioned observed curve
- **Invariant:** Unique qualified knots; no inferred prices
- **Failure:** Conflicting knots or missing basis
- **Semantic prerequisite:** observations/identity.rs; quotes/normalisation.rs
- **Acceptance:** Duplicate maturity with conflicting values is unresolved

### FC-365 — `src/market_data/datasets/mod.rs`

- **Responsibility:** Declare and curate market_data/datasets module
- **Inputs:** Qualified child declarations: src/market_data/datasets/portability.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/datasets/portability.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-366 — `src/market_data/datasets/portability.rs`

- **Responsibility:** Export and verify portable observation datasets
- **Inputs:** Records, schema edition, manifest and digest
- **Outputs:** Verified dataset or explicit incomplete status
- **Invariant:** Original evidence bytes retained
- **Failure:** Digest mismatch or missing record
- **Semantic prerequisite:** Common encoding and digests; series/revisions.rs
- **Acceptance:** Truncated dataset cannot verify

### FC-367 — `src/market_data/exchange_rates/authority.rs`

- **Responsibility:** Represent rate source and approval evidence separately
- **Inputs:** Directed rate, source, effective time, external approval reference
- **Outputs:** Qualified observation with authority reference
- **Invariant:** Observation never grants posting authority
- **Failure:** Missing source or inconsistent orientation
- **Semantic prerequisite:** Currency; observations/time.rs
- **Acceptance:** Market quote alone cannot become approved posting rate

### FC-368 — `src/market_data/exchange_rates/mod.rs`

- **Responsibility:** Declare and curate market_data/exchange_rates module
- **Inputs:** Qualified child declarations: src/market_data/exchange_rates/authority.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/exchange_rates/authority.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-369 — `src/market_data/mod.rs`

- **Responsibility:** Declare and curate market_data module
- **Inputs:** Qualified child declarations: src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/curves/mod.rs; src/market_data/datasets/mod.rs; src/market_data/exchange_rates/mod.rs; src/market_data/observations/mod.rs; src/market_data/quality/mod.rs; src/market_data/quotes/mod.rs; src/market_data/selection/mod.rs; src/market_data/series/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-370 — `src/market_data/observations/identity.rs`

- **Responsibility:** Identify immutable observations
- **Inputs:** Provider namespace, instrument, source record, revision
- **Outputs:** Scoped observation identity
- **Invariant:** Equal prices do not imply equal observations
- **Failure:** Conflicting identity payload
- **Semantic prerequisite:** Common identifiers; Financial Instruments
- **Acceptance:** Two providers quoting same price remain distinct

### FC-371 — `src/market_data/observations/mod.rs`

- **Responsibility:** Declare and curate market_data/observations module
- **Inputs:** Qualified child declarations: src/market_data/observations/identity.rs, src/market_data/observations/time.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/observations/identity.rs; src/market_data/observations/time.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-372 — `src/market_data/observations/time.rs`

- **Responsibility:** Represent observation and receipt times
- **Inputs:** Effective time, publication time, receipt time, precision
- **Outputs:** Qualified temporal evidence
- **Invariant:** No look-ahead in as-known selection
- **Failure:** Missing required time or ambiguous timezone
- **Semantic prerequisite:** Common temporal; Calendar
- **Acceptance:** Late publication excluded from earlier as-known query

### FC-373 — `src/market_data/quality/eligibility.rs`

- **Responsibility:** Evaluate supplied observation eligibility policy
- **Inputs:** Observation, freshness policy, cutoff, quality evidence
- **Outputs:** Eligible, ineligible or unresolved with reasons
- **Invariant:** No universal hardcoded staleness threshold
- **Failure:** Missing policy or timestamp
- **Semantic prerequisite:** observations/time.rs; quotes/normalisation.rs
- **Acceptance:** Expired quote rejected under supplied policy

### FC-374 — `src/market_data/quality/mod.rs`

- **Responsibility:** Declare and curate market_data/quality module
- **Inputs:** Qualified child declarations: src/market_data/quality/eligibility.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/quality/eligibility.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-375 — `src/market_data/quotes/mod.rs`

- **Responsibility:** Declare and curate market_data/quotes module
- **Inputs:** Qualified child declarations: src/market_data/quotes/normalisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/quotes/normalisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-376 — `src/market_data/quotes/normalisation.rs`

- **Responsibility:** Normalize quote units and basis losslessly
- **Inputs:** Bid, ask, currency, quantity basis, quote convention
- **Outputs:** Qualified quote and original representation
- **Invariant:** No silent midpoint or inversion
- **Failure:** Incompatible units or invalid spread under declared convention
- **Semantic prerequisite:** Currency; Units; Common numeric
- **Acceptance:** Bid 99 ask 101 preserved separately

### FC-377 — `src/market_data/selection/evidence.rs`

- **Responsibility:** Select observations under explicit policy
- **Inputs:** Eligible candidates, ranking rule, cutoff
- **Outputs:** Selected observation references and rejected alternatives
- **Invariant:** No silent tie resolution
- **Failure:** Unresolved tie or missing eligible observation
- **Semantic prerequisite:** quality/eligibility.rs; series/revisions.rs
- **Acceptance:** Equal priority conflicting quotes remain unresolved

### FC-378 — `src/market_data/selection/mod.rs`

- **Responsibility:** Declare and curate market_data/selection module
- **Inputs:** Qualified child declarations: src/market_data/selection/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/selection/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-379 — `src/market_data/series/mod.rs`

- **Responsibility:** Declare and curate market_data/series module
- **Inputs:** Qualified child declarations: src/market_data/series/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/series/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-380 — `src/market_data/series/revisions.rs`

- **Responsibility:** Maintain immutable observation revision semantics
- **Inputs:** Original identity, revision, correction reason, recorded time
- **Outputs:** Revision lineage
- **Invariant:** No overwrite of historical evidence
- **Failure:** Cycle or conflicting revision
- **Semantic prerequisite:** observations/identity.rs; observations/time.rs
- **Acceptance:** Earlier as-known query returns earlier revision


## Batch 26 — Supporting file contracts

### FC-464 — `specifications/market_data/OBSERVATION-PROVENANCE.md`

- **Responsibility:** Maintain normative design for OBSERVATION-PROVENANCE.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Identity and temporal model; Quote semantics; Eligibility and selection; Portability and acceptance
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view

### FC-465 — `test_vectors/market_data/vectors.json`

- **Responsibility:** Portable independent oracle dataset for market_data
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view

### FC-466 — `tests/market_data/contracts.rs`

- **Responsibility:** Execute market_data positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `market_data` has 21 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 28 — Semantic traceability supplement

Component-qualified identifiers disambiguate earlier local contract IDs from collective ownership IDs. Exact candidate path matches are proposed implementation anchors, not evidence of source equivalence. Original requirements and counterexamples remain controlling.

| Contract | Candidate path | FC | Original responsibility | Acceptance obligation |
|---|---|---|---|---|
| market_data:B6-MARKET_DATA-06 | `src/market_data/curves/observations.rs` | FC-364 | Represent dated curve knots and tenor conventions; Financial Math owns interpolation and discount arithmetic. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-09 | `src/market_data/datasets/portability.rs` | FC-366 | Versioned portable observation envelopes with canonical encoding, source identifiers and integrity references; Reference Data and Integrations own acquisition and distribution. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-08 | `src/market_data/exchange_rates/authority.rs` | FC-367 | Distinguish external market observations from Banking-approved exchange-rate evidence; Currency owns conversion. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-01 | `src/market_data/observations/identity.rs` | FC-370 | Immutable observation identity binds instrument or commodity, venue, quote kind, source and edition; distinguish bid, ask, trade, indicative and fixing. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-02 | `src/market_data/observations/time.rs` | FC-372 | Record observation, publication and acquisition times separately with Calendar semantics; as-of selection uses only information available at the declared cutoff. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-05 | `src/market_data/quality/eligibility.rs` | FC-373 | Represent freshness, gaps, conflicts, source quality and indicative status; supplied selection policy is versioned, never invented. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-03 | `src/market_data/quotes/normalisation.rs` | FC-376 | Exact decimal quote, currency pair orientation, unit, lot and price basis; retain original representation and conversion evidence. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-07 | `src/market_data/selection/evidence.rs` | FC-377 | Pure deterministic selection from supplied snapshots with explicit ordering, tie policy and provenance; no network access. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-04 | `src/market_data/series/revisions.rs` | FC-380 | Append revisions and cancellation evidence with stable lineage; preserve original observations and immutable dataset edition references. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |

## Batch 38 — Source reconciliation

Batch 38: SRC-007–009 require validated immutable observations and explicit selection; see ../assurance/SOURCE-RECONCILIATION.md.


## Batch 45
See `../specifications/market_data/MARKET-OBSERVATION-SELECTION-CONTRACT.md` for proposed boundary contract linked to CO-18 / DA-33; OVL-050, OVL-052, OVL-066, OVL-105, OVL-151, OVL-200. Full original design comparison pending.


## Batch 88 — Market Data initial closure review

See `assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original blob bae53cddb130fea9e866167b79fc828ba6ac73ac; opening 15,000 characters reviewed. CO-18 / DA-33 and six OVL anchors retained; twelve proposed acceptance vectors; separate observation selection from accounting policy and transport. No new FC or edges, no executable qualification. Initial specialist reviews 12/16; next Valuation.
