# Financial Instruments — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Typed instrument terms and reference identity. Investment holdings, Contracts lifecycle, Accounting classification.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-45 | Financial instruments | OVL-058, OVL-149, OVL-151 | LC-019, LC-024, LC-034 | Supply typed instrument terms; Accounting owns framework classification, Investment holdings, Contracts lifecycle. | Bind instrument and classification evidence; no SPPI or pricing engine. | A changed instrument category alone cannot establish valid recognition; missing terms refuse verified status. |

## Acceptance counterexample

A changed label cannot establish recognition or SPPI eligibility.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

No explicit rewrite key in the master; ledger boundary and indirect review remain required.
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

## Batch 4 — detailed financial_instruments contracts

Ledger boundary: XO-45. Proposed semantic module families relative to this component; not physical source approval.

### FI-01 — `identity/registry/`

**Responsibility:** Typed instrument identity, issuer and edition references; external codes are aliases, not universal identity.

**Acceptance counterexample:** Reused ticker cannot merge two instruments.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### FI-02 — `terms/cash_flows/`

**Responsibility:** Represent fixed, contingent, indexed and floating contractual cash-flow terms using exact numbers and explicit conventions.

**Acceptance counterexample:** Unknown index fixing cannot become zero.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### FI-03 — `terms/debt/`

**Responsibility:** Represent principal, coupon, maturity, seniority, collateral and embedded option references; no amortisation engine.

**Acceptance counterexample:** Missing maturity is distinct from perpetual terms.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### FI-04 — `terms/equity/`

**Responsibility:** Represent share classes, participation, voting and distribution rights; Ownership owns holdings and corporate actions.

**Acceptance counterexample:** Different share classes cannot be treated as identical rights.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### FI-05 — `terms/derivatives/`

**Responsibility:** Represent underlying, strike, exercise, settlement, multiplier and payoff description; no pricing or risk engine.

**Acceptance counterexample:** Reject inconsistent settlement currency or multiplier units.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### FI-06 — `terms/collective/`

**Responsibility:** Represent fund units, participation, redemption and reference portfolio terms; Investment owns positions.

**Acceptance counterexample:** Fund unit is not a direct holding of underlying assets.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### FI-07 — `terms/contingent/`

**Responsibility:** Represent guarantees, insurance-linked and contingent rights with trigger and limit evidence; no actuarial valuation.

**Acceptance counterexample:** Unmet or unknown trigger cannot imply payable amount.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### FI-08 — `classification/evidence/`

**Responsibility:** Expose contractual characteristics for Accounting classification including SPPI evidence; no classification verdict.

**Acceptance counterexample:** Instrument label alone cannot establish SPPI.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### FI-09 — `history/revisions/`

**Responsibility:** Immutable terms revisions, corporate-action references and lineage; no lifecycle mutation.

**Acceptance counterexample:** Historical valuation retains original terms edition.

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

#### OVL-008 — Equity and Ownership

- Common interfaces: financial_instruments, contracts, common.
- Proposed obligation: Represent instrument terms and legal-interest references separately.
- External ownership and acceptance: Ownership and Equity own registers; test issuance ID differs from ownership ID.
- Original master acceptance: One ownership register and linked issuance facts.

#### OVL-010 — Finance investment monitoring

- Common interfaces: financial_instruments, market_data, common.
- Proposed obligation: Supply instrument identity and dated observations without holdings state.
- External ownership and acceptance: Investment owns holdings; test quote update does not create a holding.
- Original master acceptance: Single holdings authority; Finance consumes it.

#### OVL-011 — Treasury debt

- Common interfaces: financial_instruments, contracts, common.
- Proposed obligation: Supply debt terms and exact obligation references.
- External ownership and acceptance: Treasury consumes authoritative obligations; test principal terms do not substitute for outstanding balance.
- Original master acceptance: Debt balances reconcile to authoritative obligations.

#### OVL-013 — Debentures

- Common interfaces: financial_instruments, contracts.
- Proposed obligation: Represent debenture terms without a debt register.
- External ownership and acceptance: Verify source before migration; test instrument definition does not imply issuance.
- Original master acceptance: Verify source before migration; no duplicate debt register.

#### OVL-014 — Equity journal preparation

- Common interfaces: financial_instruments, common, currency.
- Proposed obligation: Represent supplied nominal value and currency without defaults.
- External ownership and acceptance: Equity/Accounting own issuance and posting; test missing nominal value fails rather than assuming one.
- Original master acceptance: No hardcoded nominal value or competing posting contract.

#### OVL-022 — Sovereign treasury

- Common interfaces: financial_instruments, jurisdiction, common.
- Proposed obligation: Represent sovereign instrument terms and issuer jurisdiction.
- External ownership and acceptance: Treasury owns debt register; test issuer reference does not establish debt balance.
- Original master acceptance: No competing sovereign debt or fiscal register.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-047 — Trade finance

- Common interfaces: financial_instruments, contracts, statistics.
- Proposed obligation: Supply versioned instrument terms and risk inputs.
- External ownership and acceptance: Finance and Risk own decisions; test instrument status cannot prove settlement.
- Original master acceptance: Versioned terms and risk methodology; no status-only settlement.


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
| CO-04 | units | commodities financial_instruments valuation | Dimensional algebra and conversion | Commodity quality supplies context; Units owns conversion mathematics; no currency conversion via generic unit factor. | Reject addition of mass and volume without explicit contextual conversion. |
| CO-08 | classification | commodities financial_instruments economic_events standards | Generic scheme and mapping semantics | Specialists own their vocabulary and evidence, not independent crosswalk engines. | Broader mapping cannot be treated as exact equivalence. |
| CO-09 | standards | jurisdiction valuation financial_instruments | Standards editions and provision references | No recognition policy or legal applicability engine; preserve edition and adoption references. | Withdrawn edition remains resolvable for historical evidence. |
| CO-12 | contracts | financial_instruments economic_events actuarial | Generic contractual rights, obligations and revisions | Instrument-specific terms extend shared references; domain Contracts owns lifecycle. | Amendment retains original revision and evidence. |
| CO-13 | financial_instruments | contracts market_data valuation actuarial | Instrument-specific terms and identity | Contract primitives reused; no holdings, SPPI decision or pricing engine. | Two instruments with same label but distinct terms remain distinct. |
| CO-14 | economic_events | contracts financial_instruments commodities | Economic occurrence semantics | No delivery queue, recognition decision or commitment receipt; reference effects only. | Duplicate delivery cannot create a second authoritative occurrence by itself. |
| CO-17 | actuarial | valuation financial_instruments | Life-contingent mathematical semantics | Use Statistics for probabilities and Financial Math for discounting; no insurance administration. | Survival probabilities and contingent cash flows reproduce under pinned assumptions. |
| CO-18 | market_data | currency valuation financial_instruments commodities | Observed quotes and market provenance | Currency owns identity; Banking approves rates; Valuation computes estimates. | Missing rate cannot become one; conflicting quotes retain provenance. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-13 | units | commodities financial_instruments | Dimensional algebra | dimensions/algebra | Instrument contract multiplier remains instrument term. | Reject incompatible dimensions even with equal numeric value. |
| DA-18 | classification | commodities financial_instruments economic_events | Generic crosswalk logic | mappings/crosswalk | Specialists own vocabulary; mapping is not business classification decision. | Partial mapping cannot become exact. |
| DA-19 | standards | jurisdiction valuation financial_instruments | Standards edition lookup | editions/validity | Jurisdiction supplies legal context; Accounting selects applicable policy. | Withdrawn edition remains available historically. |
| DA-22 | contracts | financial_instruments economic_events actuarial | Generic rights and obligations | terms/rights | Instrument-specific payoffs remain Financial Instruments. | Amendment preserves prior revision. |
| DA-23 | contracts | financial_instruments economic_events | Agreement revision lineage | amendments/lineage | No lifecycle approval or persistence in Common. | Novation links but does not overwrite original. |
| DA-24 | financial_instruments | market_data valuation actuarial | Instrument terms and payoff descriptors | terms/cash_flows | Valuation evaluates payoff; Accounting classifies; no competing instrument identity. | Same ticker with distinct terms remains distinct. |
| DA-25 | economic_events | contracts financial_instruments commodities | Occurrence identity and causal links | relationships/causality | Root supplies IDs; Platform Events owns delivery; ledger owns commitments. | Redelivery cannot establish new occurrence or receipt. |
| DA-32 | actuarial | valuation financial_instruments | Survival and mortality models | survival/transitions | Insurance and Pensions own business assumptions and decisions. | Survival remains monotone under valid single-decrement assumptions. |
| DA-33 | market_data | currency valuation financial_instruments commodities | Market quote provenance | observations/identity | Currency owns identity; Banking approves rates; no inferred price. | Conflicting quotes retain both sources. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/financial_instruments/classification/evidence.rs` | FI-08 — Expose contractual characteristics for Accounting classification including SPPI evidence; no classification verdict. |
| `src/financial_instruments/classification/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_instruments/history/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_instruments/history/revisions.rs` | FI-09 — Immutable terms revisions, corporate-action references and lineage; no lifecycle mutation. |
| `src/financial_instruments/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_instruments/identity/registry.rs` | FI-01 — Typed instrument identity, issuer and edition references; external codes are aliases, not universal identity. |
| `src/financial_instruments/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_instruments/terms/cash_flows.rs` | FI-02 — Represent fixed, contingent, indexed and floating contractual cash-flow terms using exact numbers and explicit conventions. |
| `src/financial_instruments/terms/collective.rs` | FI-06 — Represent fund units, participation, redemption and reference portfolio terms; Investment owns positions. |
| `src/financial_instruments/terms/contingent.rs` | FI-07 — Represent guarantees, insurance-linked and contingent rights with trigger and limit evidence; no actuarial valuation. |
| `src/financial_instruments/terms/debt.rs` | FI-03 — Represent principal, coupon, maturity, seniority, collateral and embedded option references; no amortisation engine. |
| `src/financial_instruments/terms/derivatives.rs` | FI-05 — Represent underlying, strike, exercise, settlement, multiplier and payoff description; no pricing or risk engine. |
| `src/financial_instruments/terms/equity.rs` | FI-04 — Represent share classes, participation, voting and distribution rights; Ownership owns holdings and corporate actions. |
| `src/financial_instruments/terms/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/financial_instruments/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/financial_instruments/contracts.rs` | Positive, negative and boundary cases for FI-01, FI-02, FI-03, FI-04, FI-05, FI-06, FI-07, FI-08, FI-09. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Specify instrument terms and contingent payoff boundaries; no settlement or posting. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/financial_instruments/PAYOFF-SEMANTICS.md`
- `src/financial_instruments/classification/evidence.rs`
- `src/financial_instruments/classification/mod.rs`
- `src/financial_instruments/history/mod.rs`
- `src/financial_instruments/history/revisions.rs`
- `src/financial_instruments/identity/mod.rs`
- `src/financial_instruments/identity/registry.rs`
- `src/financial_instruments/mod.rs`
- `src/financial_instruments/terms/cash_flows.rs`
- `src/financial_instruments/terms/collective.rs`
- `src/financial_instruments/terms/contingent.rs`
- `src/financial_instruments/terms/debt.rs`
- `src/financial_instruments/terms/derivatives.rs`
- `src/financial_instruments/terms/equity.rs`
- `src/financial_instruments/terms/mod.rs`
- `test_vectors/financial_instruments/vectors.json`
- `tests/financial_instruments/contracts.rs`


## Batch 23 — individual specialist source contracts

### FC-280 — `src/financial_instruments/classification/evidence.rs`

- **Responsibility:** Bind instrument classification evidence
- **Inputs:** Instrument revision, scheme edition, source
- **Outputs:** Classification references
- **Invariant:** No accounting classification verdict
- **Failure:** Missing or ambiguous mapping
- **Semantic prerequisite:** identity/registry.rs; Classification
- **Acceptance:** Multiple candidates remain visible

### FC-281 — `src/financial_instruments/classification/mod.rs`

- **Responsibility:** Declare and curate financial_instruments/classification module
- **Inputs:** Qualified child declarations: src/financial_instruments/classification/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/classification/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-282 — `src/financial_instruments/history/mod.rs`

- **Responsibility:** Declare and curate financial_instruments/history module
- **Inputs:** Qualified child declarations: src/financial_instruments/history/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/history/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-283 — `src/financial_instruments/history/revisions.rs`

- **Responsibility:** Preserve instrument term changes
- **Inputs:** Prior revision, successor, effective and recorded dates
- **Outputs:** Versioned lineage
- **Invariant:** No retroactive overwrite
- **Failure:** Cycle or conflicting revision
- **Semantic prerequisite:** identity/registry.rs
- **Acceptance:** Earlier as-known terms remain reproducible

### FC-284 — `src/financial_instruments/identity/mod.rs`

- **Responsibility:** Declare and curate financial_instruments/identity module
- **Inputs:** Qualified child declarations: src/financial_instruments/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-285 — `src/financial_instruments/identity/registry.rs`

- **Responsibility:** Identify instruments and term editions
- **Inputs:** Namespace, ID, issuer reference, revision
- **Outputs:** Validated instrument reference
- **Invariant:** Ticker not identity
- **Failure:** Conflicting binding
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Reused ticker not merged

### FC-286 — `src/financial_instruments/mod.rs`

- **Responsibility:** Declare and curate financial_instruments module
- **Inputs:** Qualified child declarations: src/financial_instruments/classification/mod.rs, src/financial_instruments/history/mod.rs, src/financial_instruments/identity/mod.rs, src/financial_instruments/terms/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/classification/mod.rs; src/financial_instruments/history/mod.rs; src/financial_instruments/identity/mod.rs; src/financial_instruments/terms/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-287 — `src/financial_instruments/terms/cash_flows.rs`

- **Responsibility:** Describe conditional cash-flow terms
- **Inputs:** Amount expression, currency, date, condition
- **Outputs:** Cash-flow candidates
- **Invariant:** No actual settlement assertion
- **Failure:** Unknown condition or currency
- **Semantic prerequisite:** Contracts; Calendar; Common Money
- **Acceptance:** Unresolved coupon not zero

### FC-288 — `src/financial_instruments/terms/collective.rs`

- **Responsibility:** Describe pooled instrument terms
- **Inputs:** Unit rights, pool reference, redemption terms
- **Outputs:** Collective instrument descriptor
- **Invariant:** No NAV calculation
- **Failure:** Missing unit rights
- **Semantic prerequisite:** Contracts; identity/registry.rs
- **Acceptance:** Redemption restriction retained

### FC-289 — `src/financial_instruments/terms/contingent.rs`

- **Responsibility:** Describe contingent instrument obligations
- **Inputs:** Trigger evidence, cap, currency, expiry
- **Outputs:** Conditional payoff terms
- **Invariant:** Unknown trigger not satisfied
- **Failure:** Missing evidence or invalid cap
- **Semantic prerequisite:** Contracts; Common Money
- **Acceptance:** Guarantee not automatically paid

### FC-290 — `src/financial_instruments/terms/debt.rs`

- **Responsibility:** Describe debt instrument terms
- **Inputs:** Principal, rate convention, maturity, schedule
- **Outputs:** Debt descriptor
- **Invariant:** No accrual posting
- **Failure:** Invalid maturity or missing convention
- **Semantic prerequisite:** Contracts; Calendar; Financial Mathematics
- **Acceptance:** Floating coupon without fixing unresolved

### FC-291 — `src/financial_instruments/terms/derivatives.rs`

- **Responsibility:** Describe derivative payoff expression
- **Inputs:** Underlying reference, strike, exercise terms, notional
- **Outputs:** Typed payoff expression
- **Invariant:** No valuation or execution
- **Failure:** Incompatible units or unknown underlying
- **Semantic prerequisite:** Contracts; Common numeric
- **Acceptance:** Option payoff at strike exactly zero

### FC-292 — `src/financial_instruments/terms/equity.rs`

- **Responsibility:** Describe equity instrument rights
- **Inputs:** Class, voting and distribution terms, issuer
- **Outputs:** Equity descriptor
- **Invariant:** No ownership register or dividend declaration
- **Failure:** Missing class or rights
- **Semantic prerequisite:** Contracts; identity/registry.rs
- **Acceptance:** Preferred and ordinary rights distinct

### FC-293 — `src/financial_instruments/terms/mod.rs`

- **Responsibility:** Declare and curate financial_instruments/terms module
- **Inputs:** Qualified child declarations: src/financial_instruments/terms/cash_flows.rs, src/financial_instruments/terms/collective.rs, src/financial_instruments/terms/contingent.rs, src/financial_instruments/terms/debt.rs, src/financial_instruments/terms/derivatives.rs, src/financial_instruments/terms/equity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_instruments/terms/cash_flows.rs; src/financial_instruments/terms/collective.rs; src/financial_instruments/terms/contingent.rs; src/financial_instruments/terms/debt.rs; src/financial_instruments/terms/derivatives.rs; src/financial_instruments/terms/equity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-443 — `specifications/financial_instruments/PAYOFF-SEMANTICS.md`

- **Responsibility:** Maintain normative design for PAYOFF-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; call at strike returns zero; missing fixing remains unresolved

### FC-444 — `test_vectors/financial_instruments/vectors.json`

- **Responsibility:** Portable independent oracle dataset for financial_instruments
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** call at strike returns zero; missing fixing remains unresolved

### FC-445 — `tests/financial_instruments/contracts.rs`

- **Responsibility:** Execute financial_instruments positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** call at strike returns zero; missing fixing remains unresolved


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `financial_instruments` has 17 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 28 — Semantic traceability supplement

Component-qualified identifiers disambiguate earlier local contract IDs from collective ownership IDs. Exact candidate path matches are proposed implementation anchors, not evidence of source equivalence. Original requirements and counterexamples remain controlling.

| Contract | Candidate path | FC | Original responsibility | Acceptance obligation |
|---|---|---|---|---|
| financial_instruments:FI-01 | `src/financial_instruments/identity/registry.rs` | FC-285 | Typed instrument identity, issuer and edition references; external codes are aliases, not universal identity. | Reused ticker cannot merge two instruments. |
| financial_instruments:FI-02 | `src/financial_instruments/terms/cash_flows.rs` | FC-287 | Represent fixed, contingent, indexed and floating contractual cash-flow terms using exact numbers and explicit conventions. | Unknown index fixing cannot become zero. |
| financial_instruments:FI-03 | `src/financial_instruments/terms/debt.rs` | FC-290 | Represent principal, coupon, maturity, seniority, collateral and embedded option references; no amortisation engine. | Missing maturity is distinct from perpetual terms. |
| financial_instruments:FI-04 | `src/financial_instruments/terms/equity.rs` | FC-292 | Represent share classes, participation, voting and distribution rights; Ownership owns holdings and corporate actions. | Different share classes cannot be treated as identical rights. |
| financial_instruments:FI-05 | `src/financial_instruments/terms/derivatives.rs` | FC-291 | Represent underlying, strike, exercise, settlement, multiplier and payoff description; no pricing or risk engine. | Reject inconsistent settlement currency or multiplier units. |
| financial_instruments:FI-06 | `src/financial_instruments/terms/collective.rs` | FC-288 | Represent fund units, participation, redemption and reference portfolio terms; Investment owns positions. | Fund unit is not a direct holding of underlying assets. |
| financial_instruments:FI-07 | `src/financial_instruments/terms/contingent.rs` | FC-289 | Represent guarantees, insurance-linked and contingent rights with trigger and limit evidence; no actuarial valuation. | Unmet or unknown trigger cannot imply payable amount. |
| financial_instruments:FI-08 | `src/financial_instruments/classification/evidence.rs` | FC-280 | Expose contractual characteristics for Accounting classification including SPPI evidence; no classification verdict. | Instrument label alone cannot establish SPPI. |
| financial_instruments:FI-09 | `src/financial_instruments/history/revisions.rs` | FC-283 | Immutable terms revisions, corporate-action references and lineage; no lifecycle mutation. | Historical valuation retains original terms edition. |

## Batch 85 — Financial Instruments initial closure review

See `common/rust/crates/common/assurance/FINANCIAL-INSTRUMENTS-ORIGINAL-CLOSURE-REVIEW.md`. Fresh original design evidence at pinned commit; XO-45 and OVL-058/149/151 retained. Exact terms, immutable revisions, explicit fixing and settlement evidence; no holdings, recognition, pricing or ledger execution in this foundation. Twelve proposed qualification contracts; no executable evidence, new FC or dependency edges. Initial specialist reviews: 9/16. Full original clause comparison and consumer verification pending.
