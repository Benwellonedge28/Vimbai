> **Second half of the design, not a rival to it.** [CURRENCY-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Currency — authoritative consolidated design (B390)

Status: individual design consolidation; proposed, not frozen or implementation-admitted. Source baseline 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original blob 5182f7e3b4c568b4928582775f023bce7c8ae712. B257–261 semantic recovery covers characters 1–63400. No fresh repository inspection; original verbatim bytes are not reproduced. Retained evidence below is historical and subordinate to this interpretation and controlling master registers.

## Controlling interpretation
Currency owns versioned monetary-unit identity, denomination, precision metadata, lifecycle, redenomination relations and reference resolution. Root Money owns arithmetic; ADR-012 governs rate authority; Market Data owns observations. No new physical FX ownership decision. No posting, recognition, balances, wallets, payment execution, trading, geographic authority, generic classification, networking, storage, trust establishment or consumer registration. Generic interfaces accept supplied validated evidence; no reverse dependencies, book or subscription gates. ADR-003/R1 root-internal default; standalone package proposal not admitted. Logical inventory does not authorise new files.

Resolve stable identity independently of code, symbol and definition revision, using explicit effective date and pinned edition. Unknown, ambiguous, historical, reserved and unverified results remain distinguishable. Retain non-ISO, withdrawn, custom, community and network-scoped digital units. Recognition is not legal tender or authorization. Distinguish minor units, internal exactness, cash increment, settlement, display, historical precision, nondecimal subdivision, unknown and not applicable. Six-decimal wire boundary is separate. No silent two-place fallback on strict path; preserve legacy interfaces until approved migration. Exact positive rational denomination relations; closed cycles multiply to one. Redenomination is a dated evidenced transition, not market FX or historical rewrite. Quantisation uses explicit policy and residual evidence.

Registry data: one canonical definition, immutable editions, scoped aliases, provenance and licensing, field-specific source authority, explicit conflicts, validated overlays, pinned readers. Stage and validate candidate snapshots; activation and durable recovery are external orchestration contracts. Failed updates retain prior valid snapshot. No implicit network fallback. Configurable budgets, streaming, stable pagination and typed exhaustion; incomplete search is not complete. No arbitrary currency-count ceiling. Digests do not establish authorization. No unsupported financially significant extension silently ignored.

## Qualification
Retain CUR-A01–20 as original proposed acceptance coverage; consumer migration and workspace integration are external assurance, not hardcoded prerequisites to independent provider design. All existing FC/OVL/CO/DA registers and 126 G3 routes remain unchanged. Candidate signatures and physical ownership require collective qualification. No Rust tests executed. No readiness or freeze promotion. Historical evidence statements about incomplete original inspection are superseded only by B261 full semantic inspection; other historical statuses are not current authority.

## Retained evidence index
- `common/rust/crates/common/currency/RECONCILIATION-WORKING.md` — SHA-256 `d5890fc7f3bd3e4f0fccc56c32777760727215493ab251ce9df54b2209729a7e`
- `common/rust/crates/common/specifications/currency/IDENTITY-AND-DENOMINATION.md` — SHA-256 `4d97199774bd80d51aa1d8fce5887a3e1b91154d34bc31d2cf76f8e3c5120471`
- `common/rust/crates/common/specifications/currency/DENOMINATION-HISTORY-CONTRACT.md` — SHA-256 `2e77ec3d5e0b3a9fb912f914da89882582df585d4f98f55ba59901936ee388c0`
- `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md` — SHA-256 `df4fea4879c21bb748978517f673c8554bfff5f287f293f33158578620a32c61`
- `common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md` — SHA-256 `e334936b6a0585e4434a23583f8d6b85fbd14a0b0e93b649159cda1e237fd451`
- `common/rust/crates/common/assurance/COMMON-TEMPORAL-CURRENCY-REFERENCE-QUALIFICATION.md` — SHA-256 `0bf26a7ffb3cc58eb6d4fd97b2094d30951c98f739dabec8e828299d4ac8bb45`
- `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-01.md` — SHA-256 `99b886f6a872d5013a81b6442dc7ef7cadbe9612fb68acbf6422c6a09ab1220c`
- `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-02.md` — SHA-256 `a2f86e638039a9e69d75f638106caf8659031d9948945177446f0cd874bea3c6`
- `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-03.md` — SHA-256 `410e575712ced4a96964ed7dfea90895a6408a874b44475ca1487d453532bc50`
- `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-04.md` — SHA-256 `b4da5ee98b13eee967b84729bcfe11aa9d2ed339a6123a6f4f82f0a68cbddcf3`
- `common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-05.md` — SHA-256 `90e00c0821720ca3ed53da63f528ef46413aaf62f3d985948de5da973f5079d2`


---

## Retained evidence: common/rust/crates/common/currency/RECONCILIATION-WORKING.md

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


---

## Retained evidence: common/rust/crates/common/specifications/currency/IDENTITY-AND-DENOMINATION.md

# Currency identity and denomination

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

A currency identity is an opaque stable reference, not an ISO code. A registry edition binds identity, issuer reference, aliases, validity intervals and provenance. Resolve aliases using the requested effective date and edition; zero matches is unresolved, multiple matches is ambiguous. Historical, non-ISO, commodity-linked and future currencies are admissible with explicit evidence, not invented registry entries.

Denomination edges express positive rational ratios between units of the same currency. A closed conversion cycle must multiply to one. Nondecimal subdivisions are permitted; settlement quantum is separate versioned policy, never an internal Money scale. A rate r is target units per source unit, so y=x*r. Inversion requires explicit reciprocal and orientation evidence. Redenomination is a dated transition between identities, not an edit to historical amounts. Retain the original amount, identity, rate, edition and resulting amount. Quantization produces q and residual y-q; exact rational intermediates remain available.

Market Data owns observations; Banking owns approved rate selection; Accounting owns recognition; ledger-core owns journal invariants. Currency validates evidence shape, not legal authenticity or financial authorization. Unknown identities, contradictory denomination cycles, nonpositive rates and missing policy fail explicitly. Registry snapshots must be immutable and usable offline; updates are new editions, never in-place historical changes.

Conformance: reuse a code across two disjoint validity intervals; resolve each independently and reject an undated ambiguous query. Test 12 subdivisions per major unit, 1000:1 redenomination, directed rate 2 and explicit inverse 1/2, and conversion 1/3 with residual 1/300 at quantum 0.01. Preserve arbitrary decimal scale and reject silent rounding. Existing six-decimal journal interchange remains separate.


## Batch 67 — Reference lifecycle reconciliation

Currency editions pin denomination and minor-unit rules; unknown codes cannot silently acquire default precision in authoritative paths.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


## Batch 105 — Currency and dimensional semantics

See `common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md`. FC-157–178 individually refined; exact conversion, edition identity, explicit quantum, contextual evidence and shared allocation required. Reference algebra checks passed; no Rust conformance or status promotion.


---

## Retained evidence: common/rust/crates/common/specifications/currency/DENOMINATION-HISTORY-CONTRACT.md

# Denomination History Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/currency/CURRENCY-DESIGN.md` blob `5182f7e3b4c568b4928582775f023bce7c8ae712`. Opening section inspected only; full comparison pending.

## Ownership
Money owns arithmetic; FX owns translation; currency owns denomination metadata.

## Interface
Input: CurrencyId, effective date, reference edition, exact amount.
Output: Resolved denomination and explicit redenomination relation.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Overlapping validity or missing edition returns ambiguity or unavailable; never infer currency from locale. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test reused codes, withdrawn currencies, nondecimal subdivisions and exact redenomination; preserve original amount and currency. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the currency reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.


## Batch 53 — Foundational integrity

FI-05 and FI-06 require dated immutable reference revisions, explicit unknown precision failure and separation of settlement, display and journal scales.


## Batch 66 — Temporal and historical qualification

TC-03 requires immutable denomination identity, effective validity and knowledge availability; code reuse cannot imply equivalence. Redenomination requires explicit ratio and evidence.


---

## Retained evidence: common/rust/crates/common/assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md

# Batch 77 — Currency original-design closure review

Status: proposed design dispositions, not approved closure. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Original CURRENCY-DESIGN.md retrieved (63,400 characters; blob 5182f7e3b4c568b4928582775f023bce7c8ae712); reviewed opening and heading inventory, not every normative clause. Fresh iso_currencies.rs blob c16034b4a11abc8c199742f77ce7c98422919e23: static three-field definitions, JSON catalogue, test checks count >150 and sorted order, not authoritative completeness. Existing ZWL test does not establish current legal status. No external catalogue comparison performed.

## Original section reconciliation (provisional)
| Original sections | Destination and required decision |
|---|---|
| 1–6 | Preserve existing root Common; proposed vimbai_currency package conflicts with pending package allocation; do not register yet. |
| 7–9 | Namespaced stable identities, historical and custom units; do not equate code with identity. |
| 10–14 | Exact arithmetic, explicit cash/settlement quantization, six-place wire boundary, immutable redenomination history. |
| 15–20 | Jurisdiction references and immutable registry snapshots; platform owns acquisition/distribution; offline resolution pins revision. |
| 21–24 | Security verifies provenance; runtime supplies budgets; Internationalisation owns display; Wire owns JSON. |
| 25–27 | Ledger validates declared effects; Banking approves rates; Book configuration belongs to application. |
| 28–35 | Typed errors, compatibility migration, tests, benchmarks, documentation and independent gates; no readiness promotion. |

## Existing finding dispositions
| Finding | Subject | Proposed ownership | Acceptance obligation |
|---|---|---|---|
| OVL-052 | FX translation | Currency converts supplied rates; Accounting selects translation policy; Banking approves rates. | Historical versus closing rate selection remains external; reject missing evidence. |
| OVL-057 | Presentation | Internationalisation formats; Currency supplies denomination metadata. | Changing locale preserves exact amount and identity. |
| OVL-066 | Fixed FX | Market Data supplies dated observations; no fabricated fallback. | Missing historical observation returns typed absence. |
| OVL-107 | Reference data | Currency validates immutable definitions; platform distributes snapshots. | Invalid signature or ambiguous revision cannot activate. |
| OVL-122 | Exact ingress | Money parses exact decimals; Wire and Database preserve representation. | 9007199254740993 and malformed input never become rounded or zero. |
| OVL-129 | Wire contracts | Typed currency values independent of JSON; adapter preserves legacy shape. | Native and HTTP equivalent typed results. |
| OVL-200 | Rate authority | Retain ADR-012 Banking approval and Accounting recognition. | Revised observations cannot silently alter historical recognition. |

## Concrete interface and migration obligations
- `IsoCurrency` static lifetime cannot represent arbitrary downloaded revisions. Keep legacy lookup as compatibility adapter; new lookup takes explicit snapshot and effective date and returns a typed identity or ambiguity/absence error.
- `catalogue()` JSON shape is a compatibility boundary, not the canonical registry. Preserve count and field names for existing callers until migration; add typed enumeration with explicit resource budget.
- `decimal_places` must not silently assume two places in authoritative paths. Distinguish unknown currency, unspecified minor units and actual zero minor units. Keep cash rounding separate from accounting precision.
- Test source completeness by comparing exact identity/revision sets against authenticated edition evidence; count and sortedness are insufficient. Reject duplicate active aliases within namespace/time scope; retain withdrawn entries for replay.
- Same-code conversion is not proof of same identity across revisions. Require explicit redenomination ratio and provenance; do not infer a rate. No mutation of committed history.

## Closure gates
Full original body comparison, exact FC prerequisite binding, consumer inventory, approved packaging and executable tests remain pending. Seven finding dispositions are proposed; no original status changed and no dependency edge admitted. No source changes or tests executed.


---

## Retained evidence: common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md

# Batch 105 — Currency and dimensional semantics closure

Design-only; pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh inspection: currencies.rs blob 13388348dddf5744e8a45cab3c223aea784210bc (complete returned source); iso_currencies.rs blob c16034b4a11abc8c199742f77ce7c98422919e23 (first 10,000 characters only). Currency validation rejects unknown codes, but decimal_places defaults to two; written inherits fallback. converted validates positive rate, preserves same-code amount, otherwise rounds target minor units immediately. same compares unvalidated strings. Static catalogue has code, name, minor_units only; no edition/provenance in the inspected struct. Global completeness and current legal status not established. No Units source inspected this batch.

## Individual dispositions (proposed, not verified)

| Contract | Registered path | Required semantics |
|---|---|---|
| FC-157 | `src/currency/compatibility/legacy.rs` | Legacy facade: preserve validated callers; reject unknown codes on authoritative path |
| FC-158 | `src/currency/compatibility/mod.rs` | Compatibility assembly: no second currency type |
| FC-159 | `src/currency/conversion/mod.rs` | Conversion assembly: separate rate selection from arithmetic |
| FC-160 | `src/currency/conversion/rates.rs` | Directed rate: positive exact rational, source and target edition; reciprocal explicit |
| FC-161 | `src/currency/conversion/redenomination.rs` | Redenomination: immutable legal relationship and effective interval; not market FX |
| FC-162 | `src/currency/conversion/rounding.rs` | Quantization: explicit quantum, rounding and residual; no implicit two places |
| FC-163 | `src/currency/denomination/mod.rs` | Denomination assembly: distinguish accounting and cash quantum |
| FC-164 | `src/currency/denomination/subdivision.rs` | Subdivision: exact rational quantum, unknown distinct from zero |
| FC-165 | `src/currency/identity/mod.rs` | Identity assembly: namespaced stable currency identity |
| FC-166 | `src/currency/identity/registry.rs` | Registry: immutable editions, provenance, historical lookup and ambiguity |
| FC-167 | `src/currency/mod.rs` | Currency facade: export canonical types only |
| FC-168 | `src/units/conversion/affine.rs` | Affine: absolute temperature offset; differences use linear factor |
| FC-169 | `src/units/conversion/contextual.rs` | Contextual: require dated density or package evidence and compatible dimensions |
| FC-170 | `src/units/conversion/linear.rs` | Linear: exact rational factor, inverse and composition |
| FC-171 | `src/units/conversion/mod.rs` | Conversion assembly: distinguish linear, affine and contextual paths |
| FC-172 | `src/units/dimensions/algebra.rs` | Algebra: dimension exponents and semantic kinds; reject incompatible addition |
| FC-173 | `src/units/dimensions/mod.rs` | Dimension assembly: canonical dimension identity |
| FC-174 | `src/units/identity/mod.rs` | Unit identity: namespace and immutable definition |
| FC-175 | `src/units/identity/registry.rs` | Registry: versioned unit definitions, conflicts explicit |
| FC-176 | `src/units/mod.rs` | Units facade: no monetary or inventory authority |
| FC-177 | `src/units/quantities/allocation.rs` | Allocation: reuse signed integer remainder kernel, explicit quantum and tie order |
| FC-178 | `src/units/quantities/mod.rs` | Quantity assembly: exact magnitude plus unit edition and semantic kind |

## Cross-boundary contract
Money remains authoritative exact magnitude; Currency qualifies denomination and rate direction; Market Data supplies observations; Accounting selects recognition policy; Ledger Core commits records. Units owns physical dimensions and semantic kinds, not stock or costing. Catalogue owns package definitions; contextual conversion consumes evidence without inventing density. Internationalisation owns presentation. Preserve legacy same-currency identity behaviour only for validated identical editions; reject conflicting supplied rate on canonical path. Quantize only at declared boundary; retain exact pre-quantized result and residual. Six-decimal wire policy is distinct from currency minor units and internal precision. No historical bytes rewritten. Unknown, missing, stale, conflicting and unsupported evidence are distinct. Resource exhaustion returns typed incomplete, never partial authoritative success.

## Reference checks
Executed 1206 exact Fraction round trips: 201 signed integers, four linear factors and two affine offsets with factor 9/5. Also checked 2 L × 0.8 kg/L = 1.6 kg and 40 × 24 × 0.75 L = 720 L. These are reference algebra checks, not Rust tests. Further required vectors: unknown currency rejects; same code different edition not automatically equivalent; 1.25 reciprocal 0.8; nonpositive rate rejects; 0 Celsius = 273.15 K; temperature difference 1 Celsius = 1 K; incompatible dimensions reject; missing density unavailable; conflicting paths ambiguous; signed allocation conserves quantum; stale offline edition explicit. No dependency edges admitted, no contract status promotion. Existing 187 incomplete contracts and 573 provisional edges retained.


---

## Retained evidence: common/rust/crates/common/assurance/COMMON-TEMPORAL-CURRENCY-REFERENCE-QUALIFICATION.md

# Batch 215 — Common temporal and reference qualification
Frozen architecture; Accounting independent. Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7.

| Provider / blob | Observed evidence | Required acceptance |
|---|---|---|
| clock.rs / 7d656493ea94c194df5e14d12ef5bfac27a9383e | 10–14 wall clock f64 fallback zero | distinguish epoch from failure; injected clock and deterministic replay |
| dates.rs / c6a2e8b74659c24ef1981631cfe21b09d854d615 | 156–158 malformed components default zero; 175–185 year/month and 31-day fallback; 195–199 defaults; 224 offset fallback | reject malformed components on strict path; leap years, month boundaries, offset validation, overflow and roundtrip; retain legacy compatibility until approved migration |
| currencies.rs / 13388348dddf5744e8a45cab3c223aea784210bc | 21,39,44,52,69 public lookup, precision, formatting, conversion and equality | unknown code rejection on strict path; exact conversion; positive rates; explicit rounding and same-currency policy |
| iso_currencies.rs / c16034b4a11abc8c199742f77ce7c98422919e23 | 23 static catalogue; 810 lookup; 816 catalogue | edition provenance, unique codes, historical applicability and reproducible lookup; completeness not verified |
| document_money.rs / fabb46fc940676e3b61a220314d82361ecbcc5a0 | 25–26 f64 conversion and default | exact lexemes, missing/null/invalid distinction, positive rates, no silent zero |

## Entry sequence
1. Verify pinned baseline and existing Rust tests. 2. Qualify existing temporal and currency contracts against strict error semantics and resource budgets. 3. Verify reference edition provenance before admission. 4. Qualify lossless exchange-rate ingestion with G2. 5. Verify legacy compatibility with G5 and record independent evidence. No new contracts or dependencies admitted. No Rust execution or source edits. All gates remain open. Selected lexical evidence only.

- `common/rust/crates/common/assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md` SHA-256 `d4eb7bd1af205397218f9d087d997f8ee2e49dc9b249a5e46722eff8914a3df9`
- `common/rust/crates/common/assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md` SHA-256 `054d80af86ce47340b650b01dcf5e1f1fe5364710a41d7b4cf1606deee98cbbd`
- `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` SHA-256 `5b51609b6340af3704d2822cc9a1e253c61c9cf936db7ca045cb63397a5a2927`
- `common/rust/crates/common/assurance/INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md` SHA-256 `ad52452e17ebb6d44a795ccd60774a774558928a0d1c8ee1db7d089859bb3916`
- `common/rust/crates/common/assurance/LOSSLESS-WIRE-REPRESENTATION-QUALIFICATION.md` SHA-256 `f6326c688465228e669de075f75c4b60a0cb97b118fc4a51431e822d0d683051`
- `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` SHA-256 `c8b627686d0cfd409d39ff3c61a105b787f237a41159c1a57f2ba9871b2ce695`
- `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md` SHA-256 `60f3b6658319bb63ab697c0c7d2e6928eb9c9e107ef1ea0a6fd889f42ecafff3`
- `common/rust/crates/common/assurance/TEMPORAL-HISTORICAL-QUALIFICATION.md` SHA-256 `dd4bceb00903f15435d98bc2742be105cbcdac3b5685c53a6b39c757b87aef95`
- `common/rust/crates/common/assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md` SHA-256 `2a7823c81c2f039c1d89e408eade2fe1265d9bbc44b18815b0faf4ffa3ea986b`
- `common/rust/crates/common/assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md` SHA-256 `9947fa27fdff47f83b6c0e52d8db1fbc42f972d1bfceec55ae0cf20246a2a390`

---

## Retained evidence: common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-01.md

# B257 — Currency original specialist recovery (part 1)

Source: rust/crates/common/currency/CURRENCY-DESIGN.md at 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 5182f7e3b4c568b4928582775f023bce7c8ae712. Inspected characters 1–15000 of 63400; next offset 15001. Original historical baseline 83571470d7c9b6cfa8e92be95afe937887e904f0. This is a semantic digest, not verbatim recovery.

## Requirements and dispositions
- Preserve currencies.rs, iso_currencies.rs, money.rs, fx.rs and document_money.rs compatibility. Original static catalogue, linear lookup, static lifetimes, JSON output, code equality and unknown precision default 2 require migration; strict APIs distinguish unknown currency and unknown precision. Do not change legacy behavior silently.
- Stable namespaced currency identity distinct from definition ID, alphabetic/numeric codes and external aliases. Resolve against explicit effective date and snapshot; detect collisions. Preserve active, withdrawn, historical, non-ISO, digital, community and organization-defined units; recognition independent of subscription or consumer.
- One canonical definition model: version, effective period, completeness, extensions and provenance. Data-only authenticated updates, immutable history, offline snapshots, sovereign registries, deterministic resolution, explicit resource budgets, no personal data required. Failed updates preserve prior snapshot.
- ISO 4217 source, amendments, parser and conformance; non-ISO registration validation; legacy/external mappings. Completeness against pinned source, not arbitrary count. Typed catalogue and compatibility adapter.
- Registry reader/builder/lookup/query/pagination; indexes by identity, alphabetic/numeric code, namespace, temporal, jurisdiction and classification; snapshot ID/manifest/version/comparison/retention; federation namespace authority/conflict/reconciliation; local and organizational overlays with explicit resolution. These are logical responsibilities, not approved files or package edges. Currency-specific classification delegates generic taxonomy mechanisms; no duplicate classification authority.
- Root Common owns Money and rounding execution; Market Data owns observations; FX conversion physical ownership pending ADR-012 reconciliation. Currency owns denomination, lifecycle and redenomination metadata, not accounting recognition, ledger posting, trading, wallets, payment execution, taxation or organizational administration. Storage, networking, trust policy and subscriptions external; accept supplied evidence through generic interfaces.
- Original independent vimbai_currency package proposal remains unapproved under ADR-003/R1; retain root package default pending owner decision. No consumer imports, registration or hardcoded consumer policies. No new graph edges or implementation admission.

## Proposed acceptance cases
Unknown code does not default to two decimals in strict API; ambiguous alias returns explicit ambiguity; same identity across definition revisions; historical snapshot remains reproducible after update; failed validation preserves previous snapshot; local overlay cannot silently overwrite unrelated namespace; exact Money remains single authority; offline lookup works without network. Design cases only, not executed Rust tests.

Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes. All seven implementation gates remain open. Full specialist recovery and physical ownership/signatures/precedence pending.


---

## Retained evidence: common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-02.md

# B258 — Currency original recovery 02

Source: rust/crates/common/currency/CURRENCY-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 5182f7e3b4c568b4928582775f023bce7c8ae712; characters 15001–30000 of 63400. Semantic digest, not verbatim recovery.

## Recovered responsibilities
Precision (minor units, nondecimal subdivision, settlement/display precision, cash increments, history); denomination (coins, notes, digital units, series and withdrawal); lifecycle (announcement through redemption and reintroduction); historical identity and code reuse; redenomination (ratio, dates, legal references); jurisdiction usage, monetary unions and issuer relationships; digital network/token identity; community and custom monetary units; localisation (names, symbols, CLDR); discovery and ambiguity; validation; provenance and licensing; integrity manifests/signature envelopes; interoperability schemas and JSON/CSV; compatibility; update staging, activation, rollback and diagnostics. Original data tree separates sources, canonical definitions, geographical indexes, classifications, localisation, historical, digital, community, schemas, snapshots, manifests and licenses. No duplicated canonical records. Tests cover all these responsibilities plus concurrency, property, fuzz, offline, scale, integration and fixtures; benchmarks lookup, loading, search, validation and concurrent readers.

## Proposed reconciliation
Currency owns denomination metadata, not arithmetic; jurisdiction usage not jurisdiction definitions; currency names/symbols not generic locale machinery; currency vocabulary not generic classification engine; dataset integrity semantics not cryptographic implementation or trust policy; validated change sets not persistence/network orchestration. Shared temporal and validation mechanisms delegated. No new dependency edges or package admission. No empty modules. Physical ownership pending.

Coverage includes active/withdrawn ISO source editions, historical and pre-ISO units, territories, monetary unions, digital, community and custom units. XDR reserve/accounting unit; XAU/XAG/XPT/XPD monetary-unit codes not physical inventory; CLF indexed unit; XTS testing; XXX no-currency designation. Recognition does not imply legal tender, cash classification or authorization. Digital identity distinguishes networks and token contracts; no wallets or custody. Future definitions are data-only within supported schemas.

Identity concepts: CurrencyId, CurrencyDefinitionId, CurrencyNamespace, AlphabeticCode, NumericCode, ExternalIdentifier, RegistrySnapshotId. Extensible namespaces. Resolution outcomes: resolved, unknown, ambiguous, historical, reserved, unverified; symbol alone insufficient. Canonical definition includes identity, revision, namespace, identifiers, names, classification, precision, lifecycle, effective period, issuer/jurisdiction/denomination/relationship references, provenance and extensions. Original struct illustrative, not final signature. No balances, transaction amounts, rates, users or ownership. Unknown metadata explicit; immutable revisions; namespaced schema-versioned extensions; unsupported financially significant extensions fail explicitly.

## Acceptance candidates
Code reuse resolves by snapshot and date; identical ticker on different networks does not merge identity; reserved codes not ordinary currencies; unknown metadata not fabricated; failed significant extension interpretation returns unsupported; old definition remains accessible after revision; new compatible consumer requires no registration; new supported definition needs no recompilation. Design cases only, not executed tests.

Next offset 30001. Preserve OVL/CO/DA/FC registers and 126 G3 routes; all seven implementation gates open. Accounting and Ledger Core untouched.


---

## Retained evidence: common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-03.md

# Currency original recovery 03 — B259
Source: rust/crates/common/currency/CURRENCY-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 5182f7e3b4c568b4928582775f023bce7c8ae712, characters 30001–45000 of 63400. Semantic digest, not verbatim recovery.

## Recovered requirements
- Distinguish official minor units, internal precision, display, settlement, cash increments, historical precision, nondecimal subdivisions, unknown and not applicable. Original candidate MinorUnitDefinition: Decimal { scale: u32 }, NonDecimal { subdivision: SubdivisionDefinition }, NotApplicable, Unknown. No competing Money. Six-decimal wire boundary separate; reject unrepresentable amounts or explicitly authorized conversion.
- Denominations: exact face value, currency, type, issuer, series, effective period, circulation, provenance; no physical cash inventory. Lifecycle supports concurrent conditions, redemption after withdrawal, jurisdiction-specific legal tender. Historical ZWD, ZWN, ZWR, ZWL, ZWG definitions remain distinct; resolve by date/code, identity, revision; preserve corrections and original evidence.
- Redenomination: predecessor/successor, exact directional ratio, effective date, legal evidence, transition, redemption and rounding metadata. Not market FX; no ledger rewrite. Example 1000 old = 1 new. Currency owns usage relationships, not geopolitical registry.
- Immutable baseline, authenticated updates, federated namespaces and overlays; no silent override of official identities. Snapshot identity/schema/manifest/digest/validation; pinned readers survive replacement. Index identity, codes, namespace, time, jurisdiction, classification and external IDs.
- Original candidate CurrencyRegistry trait: resolve(&self, &CurrencyQuery) -> Result<CurrencyResolution,CurrencyError>; definition(&self,&CurrencyDefinitionId) -> Result<CurrencyDefinitionRef,CurrencyError>; search(&self,&CurrencySearch) -> Result<CurrencySearchResult,CurrencyError>; snapshot_id(&self) -> &RegistrySnapshotId. Not final signatures. Ordinary lookup offline without runtime/database.
- Field-specific source authority, ISO 4217/SIX, CLDR, ISO 3166 references, central banks, monetary authorities, IMF, governments, archives and registered issuers; provenance, publication/retrieval, licensing and integrity. Redistribution rights not assumed.
- Updates: validate authenticity/licensing, parse, reconcile identities, detect conflicts, build candidate, verify completeness, authenticate metadata, stage, atomically activate, retain prior snapshots. Network, signing, storage and distribution external. Failure preserves prior valid snapshot. Offline baseline and local import; outdated does not imply unusable.
- Threats: identity substitution, precision tampering, forged definitions, malicious updates, unauthorized namespaces, downgrade, corruption, duplicates, malformed imports, overlay contamination, historical changes. Delegate cryptographic primitives and authorization. Configurable budgets, streaming parse, bounded batches, indexed lookup, shared immutable definitions, pagination; no arbitrary business limits. Localized names, plural forms and symbols where reliable; no identity inferred from display.

## Proposed reconciliation
Use exact rational subdivision and redenomination semantics; pin snapshot and query context; distinguish semantic resolution from trust and authorization. Specify resource exhaustion and incomplete search, stable pagination, snapshot lifetime and typed errors before freeze. Field-specific evidence conflicts must remain explicit. Reuse root numeric, temporal, digest and validation mechanisms; reference other foundations only via approved contracts. No new dependency edges or canonical contract changes. Candidate signatures and physical ownership remain unapproved. No Rust tests executed. Next offset 45001.


---

## Retained evidence: common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-04.md

# Currency original recovery 04 — Batch 260

Source: rust/crates/common/currency/CURRENCY-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 5182f7e3b4c568b4928582775f023bce7c8ae712, characters 45001–60000 of 63400. Semantic digest, not verbatim recovery.

## Recovered requirements
- Localisation never changes identity or calculation; symbols ambiguous. Typed versioned JSON/CSV/source schemas; legacy catalogue currencies/code/name/decimal_places/count generated from canonical registry. New schema exposes identity, revision, lifecycle, precision status, provenance.
- Pinned snapshot resolution preserves committed monetary meaning. Ledger record changes require separate Ledger Core migration. Currency never posts or mutates journals. Common specialist and Book integration examples are not dependency admissions. Functional/presentation/approved currency policy external; universal recognition including free tier.
- Typed errors distinguish unknown/ambiguous/invalid identity, collisions, namespace conflict/authority, unknown/unsupported precision, invalid definition/period/lifecycle/denomination/redenomination, missing definition/snapshot, snapshot conflict, schema/manifest, integrity/signature, untrusted/incomplete source, rejected update, budget and compatibility. Missing, invalid, unsupported and temporary failures distinct.
- Incremental migration: preserve fixtures, define schemas, build registry, import legacy and authoritative datasets, adapters, external migration, historical verification, remove duplicate authority, deprecate obsolete functions, verify readiness. converted/written remain monetary wrappers. Preserve Money, FX, ledger contracts; document-specific interpretation separately reconciled.
- Original proposes common -> currency independent package, while master proposes root prerequisite for Currency. Proposed resolution: internal specialist by default; no new Cargo edges or workspace member. ADR-003/R1 approval required. Consumer inventory and migration remain external evidence, not prerequisite to generic interface design.
- Completeness measured against pinned applicable active/withdrawn source records and jurisdiction relationships, required identities and historical references (100%); zero duplicate identities, unresolved authoritative conflicts in activated snapshots, silent defaults, unsafe owned code, arbitrary currency count limits. Tests: case, code reuse, namespace, symbols, digital networks, custom isolation; zero/three/four/higher precision, nondecimal, unknown/not applicable; replacement, withdrawal, reintroduction, overlapping circulation, historical precision; pinned readers, atomic activation, failed updates; fuzz Unicode, oversized records, malformed dates/ratios/manifests. Integration targets external, derived from graph.
- Performance: indexed identity and temporal lookup, streaming/pagination, atomic activation, consistent readers, budget-aware validation, incremental import, deterministic search, constrained startup. Report registry size, hardware, memory, elapsed time, concurrency. No invented universal limits.
- Per-file contracts: purpose, scope/non-scope, public contracts, dependencies, invariants, errors, security, concurrency, resources, compatibility, verification, acceptance and freeze. Reconcile AGENTS.md before implementation.
- Readiness requires approved boundaries, acyclic graph, complete schemas, API, source licensing, threat model, immutable history, migration evidence, tests and per-file contracts. Original checklist begins at end of range; remainder pending.

## Status
Proposed dispositions only. Preserve all canonical registers and routes; no implementation admission. No Rust tests executed. Next offset 60001. All seven implementation gates open.


---

## Retained evidence: common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-05.md

# Currency original recovery 05 — B261
Source: rust/crates/common/currency/CURRENCY-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 5182f7e3b4c568b4928582775f023bce7c8ae712; characters 60001–63400; inspection complete. Semantic digest, not verbatim recovery.

Original acceptance checklist, proposed local trace labels CUR-A01–20 (not canonical FC replacements): active ISO coverage; withdrawn ISO coverage; source-based completeness; historical identity; custom/non-ISO; digital/community; no silent defaults; single catalogue; no duplicate Money/FX; no Ledger Core duplication; authenticated updates; atomic activation/recovery; offline; concurrent access; historical precision/redenomination; consumer migration; historical readability; Safe Rust; per-file docs; workspace/integration tests. All are future acceptance criteria, not passed tests. Consumer migration and workspace integration belong to system assurance, not consumer-specific Common design. Currency owns monetary-unit reference semantics; adding definitions is a data operation. Independent package proposal remains subject to ADR-003/R1; no new edges. Original source records outstanding governance, datasets, file contracts and readiness. No implementation admission.

