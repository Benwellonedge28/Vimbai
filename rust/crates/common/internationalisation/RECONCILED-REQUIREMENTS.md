> **Second half of the design, not a rival to it.** [INTERNATIONALISATION-DESIGN.md](INTERNATIONALISATION-DESIGN.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Internationalisation — authoritative reconciliation design

Status: individual consolidation in progress, B382. Existing archive evidence controls; original repository feature confirmation pending. ADR003/R1 root-internal default; no package or dependency admission. Consumer-independent presentation and explicit parsing; no consumer registry, reverse domain dependencies, book workflows or mandatory external services. Safe Rust, immutable locale editions, explicit resource budgets, typed errors, deterministic offline operation. Canonical Money, Currency, Calendar, Units, identifiers, wire and Ledger Core remain authoritative. Presentation is never a financial mutation. No host locale, implicit currency, timezone or rounding defaults. Display rounding is lossy and cannot be treated as authoritative input. Locale fallback must be explicit, finite and cycle-checked. Unicode normalization only for declared display fields; preserve signed and canonical identifier bytes. Templates use typed placeholders and versioned plural rules; no executable untrusted templates. Missing resources are explicit; no fabricated translation. Collation never determines financial ordering. Platform owns distribution and activation; UI owns rendering and accessibility. Historical source findings are migration evidence, not fresh defects. FC238–252 retained: eight functional and seven assembly; FC485–487 supporting anchors. Five individual prerequisite routes remain open (FC241 currency registry, FC243 calendar validation, FC244 identifiers, FC247 rounding, FC249 decimal parsing). Candidate bindings not approved edges. Historical 1206 Decimal round trips are restricted reference checks, not Rust or comprehensive locale validation. No implementation admission. Original design blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc; full confirmation at pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7 pending.

## Retained source evidence
The following archive documents are reproduced as historical evidence, subordinate to the controlling summary and canonical registers. Repeated passages and historical status statements do not create additional requirements or promote readiness.


## Evidence: specifications/internationalisation/PRESENTATION.md

# Internationalisation presentation

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Locale configuration is pinned by identity and rules edition, with explicit fallback chain and no host defaults. Formatting is a projection: decimal and Money values remain unchanged; display quantization uses explicit policy and reports loss. Currency symbols are not identity. Parsing requires explicit locale and validates grouping, sign and decimal separator before exact decimal conversion; ambiguous text fails. Dates use validated calendar and zone evidence, never infer a timestamp from display text. Bidirectional isolation protects presentation without altering canonical bytes. Templates accept typed arguments, no executable code or sensitive default interpolation. Missing templates or arguments are typed failures. Acceptance: ambiguous 1,234, leading zeros in identifiers, tiny decimal display, historical grouping, RTL mixed identifiers, missing argument and locale fallback cycle. Wire and ledger canonical encodings remain locale-independent.


## Batch 67 — Reference lifecycle reconciliation

Locale catalogue updates affect presentation only; canonical financial values and identifiers remain unchanged.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.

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


## Evidence: specifications/internationalisation/PRESENTATION-ISOLATION-CONTRACT.md

# Presentation Isolation Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md` blob `027a0a043adc0c03874e80f8c0e63d54b5bc2bbc`. Opening section inspected only; full comparison pending.

## Ownership
Presentation never owns financial identity, posting, canonical encoding or accounting policy.

## Interface
Input: Typed canonical value, locale edition, display or parse policy.
Output: Display text or validated typed parse candidate.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Ambiguous separators or currency symbols require clarification; never commit parsed text directly. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test RTL, alternate digits, ambiguous separators, locale switching and unchanged canonical hashes. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the internationalisation reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.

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


## Evidence: assurance/INTERNATIONALISATION-ORIGINAL-CLOSURE-REVIEW.md

# Batch 84 — Internationalisation original closure review

Status: proposed reconciliation; not D4. Source: repository Benwellonedge28/Vimbai, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc. Opening 16,000 characters reviewed, not full clause comparison. Source findings below are reported by the original design, not freshly verified consumer code.

## Evidence and ownership
Original sections 1–11 distinguish presentation from semantic authority; R1 prohibits internal workspace dependencies for Common family. Retain root-internal module proposal pending package approval. Original examples: favorable_adverse combines English labels with sign policy; numbers::money rounds f64 to two places; currencies::decimal_places defaults unknown codes to two. Preserve legacy interfaces until migration; semantic variance owner decides classification, Internationalisation renders stable message keys. Money owns exact values; Currency owns denomination and quantum; Calendar owns temporal validation; Units owns dimensions. Wire owns canonical serialization; Identity owns identifier equivalence; Security owns access decisions. Unicode diagnostics are not authentication. Platform owns dataset distribution and UI owns accessibility and rendering. No external translation service required.

## Existing trace dispositions
OVL-057: explicit locale and immutable edition for presentation and parsing; canonical financial bytes independent of locale. OVL-107: linguistic dataset semantic validation belongs here, acquisition and activation orchestration belong to platform. XO-59: no change to Ledger Core or journal interchange. All statuses retained; no new edges or FC identifiers.

## Proposed contracts
Locale resolution returns requested and resolved tags, explicit fallback chain and edition. Unknown locale must not silently use host defaults. Decimal parsing returns exact lexical value plus locale and parser revision, or typed ambiguous/invalid/resource error; grouping and digit policy explicit. Display rounding is non-mutating and labelled when precision is reduced. Currency symbols never establish identity. Date parsing returns candidates for Calendar validation; no implicit zone. Unicode normalization applies only to declared text fields; canonical IDs and signed bytes are untouched. Message formatting uses typed arguments, versioned plural rules and escaped untrusted text; missing translation explicit. Collation is versioned and never controls financial ordering. Offline missing edition returns unavailable; atomic immutable snapshot publication by platform, no network in pure functions. Resource budgets bound input, fallback depth and output expansion; no silent truncation. Preserve historical presentation evidence separately from canonical records.

## Acceptance vectors (not executed)
- en-US 1,234.50 and de-DE 1.234,50 parse to exact 1234.50 under explicit policies; absent locale rejects ambiguous input.
- Currency symbol $ alone cannot resolve denomination.
- Display 1.234567 as 1.23 without changing stored amount or digest.
- Unknown currency must not acquire default two-place precision.
- Ambiguous 03/04/2026 requires explicit date convention and Calendar validation.
- Bidirectional controls in display text cannot mutate identifier bytes.
- Missing translation returns declared fallback and provenance.
- Locale dataset update leaves committed bytes unchanged; old edition remains resolvable or explicitly unavailable.
- Malformed grouping and mixed digits rejected according to declared policy.
- Resource exhaustion returns typed failure, never partial canonical data.

## Remaining gates
Full original clause comparison, fresh consumer and dependency-rule inspection, individual FC bindings, package approval, migration and executable independent verification. No source edits or tests. No D4 promotion.


## Evidence: assurance/INTERNATIONALISATION-INTERFACE-CLOSURE.md

# Internationalisation interface closure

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


## Evidence: assurance/INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md

# Batch 154 — Internationalisation and commodities prerequisites

Archive-based assessment; all 12 anchors remain open. No fresh source retrieval.

## FC-241 — currency registry

Original: | FC-241 `src/internationalisation/currency/presentation.rs` | currency registry → provider candidate: FC-166 src/currency/identity/registry.rs | 115 | Bind exact export of FC-166 `src/currency/identity/registry.rs`; prove currency registry semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-166 `src/currency/identity/registry.rs`. Resolve currency edition before formatting; unknown code fails, no default two places. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-243 — calendar civil validation

Original: | FC-243 `src/internationalisation/dates/presentation.rs` | calendar civil validation → provider candidate: FC-183 src/calendar/civil/validation.rs | 115 | Bind exact export of FC-183 `src/calendar/civil/validation.rs`; prove calendar civil validation semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-183 `src/calendar/civil/validation.rs`. Validate civil date in selected calendar before rendering; no normalization of invalid dates. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-244 — Common identifiers

Original: | FC-244 `src/internationalisation/locale/identity.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 115 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Locale identity is namespaced; aliases require explicit mapping, not display equality. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-247 — Common numeric rounding

Original: | FC-247 `src/internationalisation/numbers/formatting.rs` | Common numeric rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | 101, 115 | Bind exact export of FC-134 `src/numeric/rounding/mod.rs`; prove Common numeric rounding semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-016 `src/numeric/rounding/quantization.rs`. Quantize only a presentation copy under explicit rounding mode FC-015; retain residual FC-017. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-249 — Common decimal parsing

Original: | FC-249 `src/internationalisation/numbers/parsing.rs` | Common decimal parsing → provider candidate: FC-002 src/numeric/decimal/parsing.rs | 101, 115 | Bind exact export of FC-002 `src/numeric/decimal/parsing.rs`; prove Common decimal parsing semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-002 `src/numeric/decimal/parsing.rs`. Validate locale grammar before exact decimal parsing; ambiguous separators fail. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.



## Evidence: internationalisation/RECONCILIATION-WORKING.md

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


## Relevant extracts: assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md

### FC-238 — `src/internationalisation/compatibility/mod.rs`
### FC-239 — `src/internationalisation/compatibility/versions.rs`
### FC-240 — `src/internationalisation/currency/mod.rs`
### FC-241 — `src/internationalisation/currency/presentation.rs`
### FC-242 — `src/internationalisation/dates/mod.rs`
### FC-243 — `src/internationalisation/dates/presentation.rs`
### FC-244 — `src/internationalisation/locale/identity.rs`
### FC-245 — `src/internationalisation/locale/mod.rs`
### FC-246 — `src/internationalisation/mod.rs`
### FC-247 — `src/internationalisation/numbers/formatting.rs`
### FC-248 — `src/internationalisation/numbers/mod.rs`
### FC-249 — `src/internationalisation/numbers/parsing.rs`
### FC-250 — `src/internationalisation/text/direction.rs`
### FC-251 — `src/internationalisation/text/messages.rs`
### FC-252 — `src/internationalisation/text/mod.rs`


## Relevant extracts: assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md

| FC-216 | `src/classification/labels/localisation.rs` | 2 | 6 | FC-221, FC-244 |  | Two concepts may share label |
## FC-238 — `src/internationalisation/compatibility/mod.rs`
| FC-238 | `src/internationalisation/compatibility/mod.rs` | 3 | 7 | FC-239 |  | Compile checks resolve each child once and reject private imports |
## FC-239 — `src/internationalisation/compatibility/versions.rs`
| FC-239 | `src/internationalisation/compatibility/versions.rs` | 2 | 6 | FC-244 |  | Old grouping rules reproduce original presentation |
## FC-240 — `src/internationalisation/currency/mod.rs`
| FC-240 | `src/internationalisation/currency/mod.rs` | 4 | 10 | FC-241 |  | Compile checks resolve each child once and reject private imports |
## FC-241 — `src/internationalisation/currency/presentation.rs`
| FC-241 | `src/internationalisation/currency/presentation.rs` | 3 | 9 | FC-247 | FC-166 | Ambiguous dollar symbol not identity |
## FC-242 — `src/internationalisation/dates/mod.rs`
| FC-242 | `src/internationalisation/dates/mod.rs` | 3 | 7 | FC-243 |  | Compile checks resolve each child once and reject private imports |
## FC-243 — `src/internationalisation/dates/presentation.rs`
| FC-243 | `src/internationalisation/dates/presentation.rs` | 2 | 6 | FC-244 | FC-183 | Same date displays differently without changing value |
## FC-244 — `src/internationalisation/locale/identity.rs`
| FC-244 | `src/internationalisation/locale/identity.rs` | 1 | 5 |  | FC-135 | Missing locale fails absent explicit fallback |
## FC-245 — `src/internationalisation/locale/mod.rs`
| FC-245 | `src/internationalisation/locale/mod.rs` | 2 | 6 | FC-244 |  | Compile checks resolve each child once and reject private imports |
## FC-246 — `src/internationalisation/mod.rs`
| FC-246 | `src/internationalisation/mod.rs` | 5 | 11 | FC-238, FC-240, FC-242, FC-245, FC-248, FC-252 |  | Compile checks resolve each child once and reject private imports |
## FC-247 — `src/internationalisation/numbers/formatting.rs`
| FC-247 | `src/internationalisation/numbers/formatting.rs` | 2 | 6 | FC-244 | FC-134 | 0.0000001 retained despite shorter display |
## FC-248 — `src/internationalisation/numbers/mod.rs`
| FC-248 | `src/internationalisation/numbers/mod.rs` | 3 | 7 | FC-247, FC-249 |  | Compile checks resolve each child once and reject private imports |
## FC-249 — `src/internationalisation/numbers/parsing.rs`
| FC-249 | `src/internationalisation/numbers/parsing.rs` | 2 | 6 | FC-244 | FC-002 | 1,234 requires explicit locale |
## FC-250 — `src/internationalisation/text/direction.rs`
| FC-250 | `src/internationalisation/text/direction.rs` | 2 | 6 | FC-244 |  | Mixed RTL and numeric identifier preserves logical order |
## FC-251 — `src/internationalisation/text/messages.rs`
| FC-251 | `src/internationalisation/text/messages.rs` | 3 | 7 | FC-244, FC-247 |  | Missing amount argument fails rather than displaying zero |
## FC-252 — `src/internationalisation/text/mod.rs`
| FC-252 | `src/internationalisation/text/mod.rs` | 4 | 8 | FC-250, FC-251 |  | Compile checks resolve each child once and reject private imports |


## B383 — Original feature confirmation: characters 1–15000

Source: Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, total 87778 characters, next offset 15001. Sections 1–9 complete, section 10 partial. Original standalone vimbai_internationalisation proposal is subordinate to ADR-003/R1; no new package or edge admitted.

Historical baseline at 1f4d632c7025e310b38b8423d286fe02c93c4de1: 47 Common entries, 15 specialist designs, no Internationalisation directory or manifest at that historical commit. Not a current tree assertion. Historical source findings: lib.rs favorable_adverse combines English labels and classification (zero adverse); numbers.rs money helper rounds f64 to two decimals; currencies.rs decimal_places defaults unknown code to two, with documented prevalidation requirement; dates.rs already provides temporal operations. Preserve legacy API compatibility externally, translate stable semantic identifiers rather than classify; never use f64 helper for exact localisation; unknown currency unresolved or explicit approved code-only presentation; Calendar validates temporal fields. normal.rs is statistical/pricing mathematics, not Unicode normalisation. iso_currencies catalogue, Money, clock and Cargo ownership preserved. R1 forbids internal workspace dependencies absent approved change; neutral validated inputs and XTASK boundary verification remain controlling.

Original twenty capability groups: language identification/resolution; locale cultural conventions; scripts and direction; Unicode normalisation and character handling; exact decimal presentation; monetary names/symbols/patterns; temporal presentation; measurement names/patterns; grammar/pluralisation; collation; segmentation; transliteration; terminology; parameterised messages; name presentation; address presentation; locale negotiation; versioned reference data; cross-platform compatibility; historical reproduction. Preserve as semantic scope under FC-238–252; capabilities beyond admitted signatures remain conditional collective design work, not new files. Original fifteen principles: data-driven, language-independent, region-independent, Unicode-aware, offline-first, deterministic, thread-safe, extensible, historically reproducible, resource-adaptive, privacy-preserving, platform-independent, independently verifiable, safe against malformed/malicious inputs, independent of external translation services.

Original partial non-duplication matrix: Money arithmetic; Currency identity/rules; Calendar dates/zones/arithmetic; Jurisdiction legal/geographic identity; Units dimensions/conversions; Commodities definitions; Financial Instruments definitions; Standards frameworks; Classification identities; Financial Mathematics calculations; Statistics computation; Actuarial computation; Accounting semantics; Ledger Core posting; Reporting report construction; Documents lifecycle/generation; Data governance/transformation; Intelligence analysis; Multimodal recognition; Identity identities; Security authorisation; Runtime execution/resources. Internationalisation provides presentation, text primitives and diagnostics only. Named consumers are illustrative migration evidence, never registration requirements. Unicode diagnostics are not authorisation. Names and addresses are presentation, not identity or legal jurisdiction validation. Normalisation/transliteration/collation must not replace canonical identifiers or signed bytes. These latter safeguards are reconciliation clarifications, not verbatim source claims.

Proposed verification obligations (not executed): preserve zero classification semantics externally; exact decimal presentation without f64; unknown currency no implicit minor units; explicit code-only fallback; validated date fields; no clock dependency; locale independent canonical hashes; Unicode normalisation not identity equivalence; transliteration not identity equivalence; collation ties not deduplication; names and addresses not identity validation; missing locale resource typed outcome; pinned resource edition replay; offline execution; bounded malformed text processing; thread-safe immutable contexts; no mandatory translation service; no reverse consumer dependencies; no duplicated currency catalogue; no duplicated Calendar arithmetic. All five existing individual prerequisite routes remain open; no Rust tests or implementation admission.


## B384 — Original feature confirmation: identifiers, languages, locales and Unicode

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, characters 15001–30000 of 87778. Completes section 10, sections 11–27, partial 28. Original proposals below are logical coverage, not new admitted files or dependency edges.

### Ownership and directory disposition
Integrations owns communication, Flutter UI/accessibility, XTASK tooling; neutral interchange, shared presentation and dataset verification invocation are optional external uses. Seventeen exclusions: financial calculation/posting, FX, taxation, calendar arithmetic, unit conversion, legal jurisdiction resolution, authentication/access control, financial storage, synchronisation, OCR, speech recognition, general AI translation, font rendering, widgets, document layout, network downloads, package management.
Original master tree proposes 37 logical source groups: foundation, identifiers, languages, scripts, locales, negotiation, preferences, unicode, text, segmentation, directionality, collation, transliteration, orthography, grammar, numbering, formatting, parsing, messages, terminology, translations, names, addresses, cultural, accessibility, reference_data, providers, extensions, resolution, versioning, historical, security, validation, compatibility, performance, diagnostics, verification. Retain capabilities under FC238–252; uncovered executable responsibilities require collective candidate review, not automatic admission. ADR003/R1 controls packaging. No placeholders. Original data groups manifests, registries, generated, terminology, custom, provenance; schemas languages/locales/scripts/messages/terminology/datasets; tests conformance/financial presentation/interoperability/historical/security/concurrency/compatibility/property/regression; fixtures Unicode/languages/locales/numbering/financial/grammar/messages/malformed/historical. Benches, evidence, examples, docs and verification are assurance artifacts, not competing runtime authorities.

### Foundation and identifiers
Original 15 proposed types: LanguageId, LanguageTag, ScriptId, LocaleId, LocaleProfile, LocaleContext, TextDirection, NumberingSystemId, MessageId, TermId, DatasetVersion, ResolutionTrace, FormattingResult, ParsingResult, CoverageProfile. Not admitted signatures. Reuse canonical identity, context, budget, evidence and error contracts. Foundation contracts language/locale/text/formatting/parsing/provider/dataset. Sixteen error meanings: invalid language identifier, unsupported language, unsupported locale, invalid script, missing locale data, ambiguous number, ambiguous date, invalid grouping, unsupported numbering system, invalid message pattern, missing translation, incompatible dataset, malformed Unicode bytes, resource exhaustion, unsafe text representation, unavailable historical version. Stable machine codes independent of translated messages.
Identifier dimensions language/script/region/variant/extension/private use; numbering, message, terminology and dataset references. Canonicalisation casing, aliases, deprecated and preferred values; syntax, registry and compatibility validation. Examples sn-ZW, en-ZW, zu-ZA, ar-EG, zh-Hans-CN, zh-Hant-TW, sr-Latn, sr-Cyrl. Never infer citizenship, location, ethnicity or legal jurisdiction from tags.

### Languages and scripts
Language registry definition, metadata, aliases, autonyms, exonyms, status, coverage; family/macrolanguage/variety/dialect relationships; deprecated/renamed/historical entries; custom registration, validation, private use; lookup/matching/fallback. Ten profiles international, national, indigenous, regional, minority, historical, constructed, sign languages (metadata), dialects/varieties, multilingual content. L0 identifiable; L1 Unicode text; L2 basic formatting; L3 grammar/terminology; L4 reviewed core translation; L5 reviewed financial reports/documents; L6 reviewed specialist/jurisdictional terminology; L7 comprehensive verified declared scope. Separate from D0–D7; no automatic translation coverage from identifier recognition. Script registry definitions, identifiers, properties, direction, coverage; character script, runs, mixed-script diagnostics; language-script and variant relationships; compatibility and identifier-script validation. Original twelve illustrative writing examples Latin, Arabic, Chinese, Cyrillic, Devanagari, Hebrew, Ethiopic, Japanese, Korean, Thai, Bengali, Greek are not verified translations or a closed script taxonomy. Unicode editions enable new encoded scripts; fonts, shaping, keyboards and rendering external.

### Locale and negotiation
Locale definition/profile/registry/metadata/aliases/capabilities; inheritance parents/overrides/fallback/cycle detection; Unicode/transformed/private-use extensions; exact/language/script/region/distance matching; numbering/date pattern/hour cycle/measurement preferences; custom definition/inheritance/overrides/validation. Independent preferences interface language sn-ZW, formatting en-ZW, book currency USD, Gregorian display calendar, Zimbabwe jurisdiction are original illustrative inputs, not defaults. Locale never assigns currency, accounting calendar or jurisdiction. Negotiation request/response, preference order, supported locales, quality weights, matching, fallback, trace. Explicit operation/document locale, applicable user preferences, permitted organisational defaults, device/protocol preferences, supported language/script matching, configured fallback, resolved locale/provenance: original illustrative precedence; caller supplies applicable policy. Mandatory document language cannot be silently overridden. No hardcoded consumer registry or ambient device lookup.

### Unicode and text
Version, scalar, properties, categories; UTF-8/UTF-16 decoding and validation; canonical/compatibility composition/decomposition; upper/lower/titlecase/casefold/locale-sensitive casing; combining marks, whitespace, punctuation, controls, symbols, variation selectors; canonical/compatibility equivalence and comparison. NFC canonical composition, NFD canonical decomposition, NFKC compatibility composition, NFKD compatibility decomposition. Preserve original names, financial descriptions and evidence; search representation cannot replace originals. No unauthorised normalisation of signatures, identifiers or canonical ledger payloads. Text groups representation/original/normalised/multilingual/annotated/language runs/script runs/whitespace/punctuation/line endings/transformations/comparison. Distinguish original, display, search and canonical protocol text. Section 28 continues in next batch.

### Proposed reconciliation safeguards and verification obligations (not executed)
1. Invalid UTF-8 rejected or explicit replacement policy with evidence. 2. Unpaired UTF-16 surrogate diagnosed. 3. Unicode scalar excludes surrogates. 4. NFC idempotence under pinned edition. 5. NFD idempotence. 6. NFKC not identity equivalence. 7. NFKD not evidence replacement. 8. Original bytes preserved. 9. Canonical ledger bytes unchanged. 10. Locale casing not identifier mutation. 11. Unknown tag distinct from malformed tag. 12. Private-use scope preserved. 13. Deprecated alias resolution trace. 14. Language identification not translation coverage. 15. Mixed-script diagnostic not access decision. 16. Script metadata not font availability. 17. Locale inheritance cycles rejected. 18. Missing parent explicit. 19. Fallback trace retained. 20. Equal matching scores resolved by declared policy or ambiguity. 21. Invalid quality weight rejected. 22. Required document locale not silently overridden. 23. Currency unaffected by language. 24. Jurisdiction unaffected by locale. 25. Calendar identity unaffected by display pattern. 26. Missing historical edition explicit. 27. Bounded traversal and decoding. 28. No implicit device/network access. 29. Error code stable across translations. 30. Coverage claims scoped to edition and reviewed resources.

All five Internationalisation prerequisite routes remain open. No Rust tests executed. No new canonical contracts, edges, or implementation admission.

## B385 — Text, grammar, formatting, parsing and translation
Source: commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, characters 30001–45000 of 87778. Completes 28, sections 29–51, partial 52. Logical coverage only; FC238–252 and ADR003/R1 remain controlling.

### Text and linguistic processing
Segmentation: grapheme, word, sentence, line, boundaries, dictionary provider, locale tailoring, streaming, validation. Byte, scalar and grapheme distinct; spaces and English full stops not universal boundaries. Directionality: bidi, embedding, isolation, mixed content, numeric runs, controls, logical order, validation. FC250 provides safe isolation, renderer owns layout. Collation: configuration, strength, sort keys, comparison, tailoring, numeric and case ordering, accents, search equivalence/matching/prefix/token comparison, compatibility and key edition. Six requirements: accent sensitivity, locale case, numeric order, alphabet order, script tailoring, stable secondary ordering. No financial posting order or identity deduplication from collation; indexes, search engines and pagination external. Transliteration: identifiers, registry, rules, transformation, direction, reversible/lossy, provenance, streaming, validation. Not semantic translation; preserve original names. Orthography: conventions, variants, spelling, punctuation, quotation, capitalisation, abbreviations, validation. No automatic correction of legal names or evidence; spellchecking, recognition and machine translation external.
Grammar: features, number, gender, case, noun classes, agreement, cardinal/ordinal/range pluralisation, operands/rules, inflection patterns/selection/provider, validation and coverage. Zero/one/two/few/many/other are locale rule categories, not universal thresholds; visible fractional digits matter. Grammatical gender is not personal identity.

### Numbering and formatting
Numbering registry, definitions, symbols, digits, positional and algorithmic systems, grouping, decimal separator, sign/exponent patterns, digit mapping/canonical/display digits, spellout cardinal/ordinal, digit/grouping/mixed-system validation. Original example 1234567.89 with en-ZW, de-DE, fr-FR, en-IN, ar-EG; only first output supplied in retrieved text. No binary float conversion. Formatting context/options/result/patterns; numbers integers/decimals/grouping/percent/scientific/compact/signs; monetary input/names/symbols/codes/positive/negative/accounting patterns/display precision/ambiguity; temporal date/time fields and patterns/calendar/month/weekday/era/day period/timezone names/intervals; measurements unit names/compound units/quantity patterns/display width; lists conjunction/disjunction/sequences; ranges numeric/monetary/temporal. Original five illustrative values USD1234.56 $1,234.56; EUR1234.56 1.234,56 €; JPY1234 ¥1,234; KWD1234.567 KWD 1,234.567; negative USD1234.56 (USD 1,234.56). Not universal locale patterns. Currency symbol not identity. Money exact, Currency and caller policy supply precision, i18n renders digits/separators/symbols/signs. Six-decimal wire not display limit; display rounding explicitly authorised and never written back. FC241/243/247 govern admitted presentation contracts.

### Parsing
Context/result/confidence/ambiguity/strictness; integer/decimal/digits/grouping/percent/sign; monetary amount/symbol candidates/code candidates/validation; temporal date/time candidates/month names/ambiguity; measurements quantity/unit candidates; full consumption/unexpected characters/malformed input/budget. FC249 exact parsing; calendar validation and currency identity external. 1,234 can mean 1234 or 1.234; 03/04/2026 can mean April 3 or March 4. Seven outcomes exact, normalised, ambiguous, invalid, unsupported, incomplete, resource exhausted. No missing or invalid to zero, no posting. Confidence not proof of unique interpretation.

### Messages and terminology
Message identity/descriptor/arguments/pattern/registry/resolution; interpolation, selection, plural and grammatical selection, escaping; placeholder/type/missing argument/complexity validation; legacy messages and schema editions. Original illustrative accounting.journal.posted with entry_reference JE-2026-0001 communicates an existing outcome, never establishes posting. FC251 controls templates. No executable Rust/JS/shell/external programs; trusted templates distinct from untrusted arguments; output-specific escaping coordinated with renderer. Terminology identity, concept reference, term, definition, registry, synonyms, abbreviations, usage, grammatical metadata; original ten contexts accounting/finance/taxation/banking/insurance/pensions/investment/treasury/commerce/general are data scopes, not hardcoded consumer modules. Language/jurisdiction/framework/fallback resolution; review status, consistency, provenance. Eleven example concepts asset/liability/equity/revenue/expense/debit/credit/retained earnings/cash flow/insurance premium/present value are illustrative references, not new semantic identifiers. Preserve framework distinctions; translation equivalence not semantic identity.
Translation catalogue/entry/source/language pair/context/provenance/review/coverage/resolution/fallback; completeness/placeholders/terminology/compatibility validation; catalogue interchange/resource mapping. Lifecycle authoritative concept → source message → proposal → linguistic review → specialist review where needed → versioned publication → verified presentation. Status partial: missing, draft, machine-assisted, linguistically reviewed, specialist reviewed, approved (description continues). No claim approval from machine generation. Remaining original capabilities outside admitted contracts require collective candidate review, not new files or dependencies.

### Proposed verification obligations (not executed)
1. Grapheme boundaries not byte offsets. 2. Streaming segmentation preserves boundary context. 3. Mixed RTL/LTR amount isolation preserves logical digits. 4. Unbalanced controls diagnosed. 5. Collation key editions incompatible unless declared. 6. Equal keys do not merge identities. 7. Stable secondary ordering explicit. 8. Posting order unchanged. 9. Lossy transliteration labelled. 10. Original name preserved. 11. No automatic legal spelling correction. 12. Fractional plural operands preserved. 13. Unsupported grammar explicit. 14. No inference of personal gender. 15. Exact large decimal formatting. 16. Indian grouping validation. 17. Mixed digit systems policy explicit. 18. Algorithmic numbering unsupported outcome where unavailable. 19. Currency symbol ambiguity. 20. Display rounding not writeback. 21. Percent scaling explicit. 22. Full input consumption. 23. Ambiguous date candidates retained. 24. Invalid input not zero. 25. Resource budget termination. 26. Missing template argument error. 27. Argument type mismatch. 28. No executable templates. 29. Renderer-specific escaping. 30. Message cannot establish posting. 31. Framework-specific terminology retained. 32. Machine-assisted translation not approved. 33. Historical catalogue edition pinned. 34. Missing translation explicit fallback or failure.
Five prerequisite routes remain open; no Rust tests or implementation admission.


## B386 — Original capability confirmation: translation governance, cultural presentation, reference data and security

Source: repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, characters 45001–60000 of 87778. Section 52 completed, 53–73 covered, 74 partial. Original capability inventory is retained below as logical scope, not physical file or dependency admission.

### Translation and cultural presentation
Eight translation statuses: missing, draft, machine-assisted, linguistically reviewed, specialist reviewed, approved, deprecated, withdrawn. Eligibility is scoped to declared use; machine assistance does not establish financial or legal interpretation. Flutter owns application resources (including ARB where adopted); shared terminology and backend descriptors use approved common sources, not independent duplicate catalogues. No mandatory Flutter dependency.
Names: supplied presentation fields, personal patterns, mononyms, multiple names, prefixes, suffixes, initials, organisational display and legal names, abbreviations, formatting, sorting, transliteration, validation. Accommodate patronymics, matronymics, multiple surnames, compound names, multiple scripts and variable ordering. Never invent missing name fields or replace authoritative identity. Addresses: presentation fields, patterns, line order, script preferences, postal, rural, incomplete and international presentation, validation. No mandatory postal code; no geocoding, delivery validation or tracking. Cultural conventions: punctuation, quotation, paper size, measurement, hour cycle, naming, register and overrides; configurable, not inferred individual characteristics. Accessibility: language annotations, pronunciation metadata, spoken numbers/currency, abbreviation expansion, direction metadata, simplified terminology and validation. No speech synthesis, screen reader or platform API ownership.

### Reference data and extensions
Fifteen original references: Unicode, CLDR, UTS 35, BCP 47, IANA Language Subtag Registry, ISO 639, ISO 15924, UAX 9, UAX 14, UAX 15, UAX 29, UTS 10, UTS 39, XLIFF, ICU MessageFormat (candidate). Pin applicable editions and declared subsets; no conformance claim from design alone. Reference data contracts cover manifest, dataset identity, metadata, version, provenance, coverage, compatibility, embedded/supplied/snapshot loading, schema/reference/inheritance/integrity/budget validation, language/locale/script/resource indexing. Physical data proposal retains manifests (dataset index, Unicode, CLDR, language registry), language/script/locale/numbering registries, generated language metadata, locale patterns, grammar rules, collation data, text properties, display names, common/financial/specialist terminology, custom language/locale/terminology, source references, licences, generation manifest and digests. Do not indiscriminately vendor large upstream datasets. Distribution external.
Five provider profiles: embedded, supplied, composite, historical, custom. Contracts, capabilities, fallback, snapshot, compatibility and validation are pure; no remote calls. ICU4X and Unicode/BCP47 libraries are candidates only. Nine selection checks: Safe Rust policy, conformance, offline, native/applicable WASM portability, exact numeric presentation, resources, licensing, data versioning, maintenance. No dependency approval or version selection here.
Extensions cover manifests, language, locale, terminology, numbering, inheritance, compatibility, resolution, identifier/reference/pattern/conflict/budget validation. Eight onboarding steps: identify/register language; scripts/locale relationships; approved linguistic data; translations/terminology; validate references/patterns/coverage; linguistic/specialist review; publish versioned compatible dataset; resolve using existing foundation. Ordinarily data-only; unsupported algorithms may require qualified extensions. No executable untrusted extensions or consumer registration.

### Historical presentation
Version dimensions: dataset, schema, algorithm, Unicode, CLDR, catalogue; compatibility, change classification, migration contract. Historical snapshot references for locale, terminology and formatting; resolution, reproduction and explicit unavailable version. Five operations: original presentation using retained metadata; current presentation of historical figures using explicitly selected current data; translation preserving financial values and identifying new presentation; original artifact verification by authoritative owner; explicit unavailable historical format. Reproducing linguistic presentation is not a guarantee of byte-identical document rendering. Original bytes and retention external. No ledger changes.

### Security, privacy and concurrent execution
Eleven original threats and protections: confusables/diagnostics; hidden direction controls/context detection; mixed numbering/strict parsing; ambiguous separators/locale resolution; malicious patterns/restricted execution; expansion/configurable budgets; recursive inheritance/cycle detection; malformed datasets/schema and semantic validation; misleading currency symbols/preserve identity; invisible identifier differences/identifier-specific validation; historical substitution/version and integrity references. Security logical inventory: text risk, confusables, mixed scripts, invisible characters, bidi controls, identifier diagnostics, suspicious numbers, malformed patterns, expansion/recursion budgets, sanitisation contract, validation. Diagnostics are not authentication or authorisation; digest alone is not trust. No ethnicity, religion, citizenship or political affiliation inference from language/script/name. No required telemetry or remote translation.
Performance inventory: resource profile, immutable snapshot, compact data, lazy resolution, bounded processing, streaming, batch formatting, allocation policy, diagnostics. Immutable or safely shared contexts and snapshots; no mutable global locale. Concurrent Shona, Arabic and Japanese presentation must remain isolated; scheduling/distribution external. Section 74 resource adaptation table not yet inspected.

### Proposed verification obligations (not executed)
1. Machine-assisted entry not implicitly approved. 2. Withdrawn entry not eligible for new approved use. 3. Historical approved edition retained with status evidence. 4. Specialist review scope preserved. 5. Shared catalogue provenance preserved. 6. Mononym without invented surname. 7. Multiple scripts preserve original name. 8. Incomplete rural address without invented postcode. 9. Cultural override independent of nationality. 10. Spoken amount preserves currency identity. 11. Accessibility metadata does not alter value. 12. Partial standard support not full conformance. 13. Unknown dataset edition explicit. 14. Incompatible composite rejected. 15. Inheritance cycle rejected. 16. Missing reference rejected. 17. Malformed manifest rejected. 18. Licence metadata retained. 19. Embedded operation offline. 20. Custom locale conflict explicit. 21. Historical rendering pins editions. 22. Current rendering explicitly selected. 23. Translation preserves amounts. 24. Missing historical edition explicit. 25. Confusable diagnostic not identity equivalence. 26. Hidden bidi control contextual validation. 27. Mixed digits strict policy. 28. Template expansion budget enforced. 29. Recursion budget enforced. 30. Digest mismatch rejected without claiming authentication. 31. Concurrent contexts isolated. 32. No remote calls required. 33. No sensitive-trait inference. 34. No canonical financial mutation.

Canonical FC-238–252 and existing five prerequisite routes unchanged. No new graph edges, physical file admission, package approval or implementation admission. Accounting and Ledger Core untouched. Collective qualification, independent verification and freeze pending.


## B387 — Resource adaptation, API and assurance confirmation

Source: repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, characters 60001–75000 of 87778. Completes section 74, sections 75–90, partial 91. This is feature confirmation, not a fresh source audit or implementation admission.

### Resource and interface contracts

Eight profiles: low-memory phone (necessary resources only), offline installation (local datasets), battery-powered device (avoid unnecessary background work), enterprise (batch formatting), distributed (consistent versioned snapshots), air-gapped (verified imports), WebAssembly (compatible providers and bounded memory), multilingual report (required languages only). No permanent language/locale/catalogue count ceiling; explicit input, recursion, allocation and processing budgets. Checked resource accounting and typed exhaustion, no silent partial success.

Original public surface repeats 37 logical modules; expose only approved canonical interfaces, not every implementation detail. Original illustrative DecimalPresentation carries canonical decimal string and optional minimum/maximum fractional digits; MonetaryPresentation carries amount, currency code, optional display name/symbol; LocaleContext carries locale and dataset version. Validate exact decimal syntax, precision bounds and compatible immutable editions; no competing Money or implicit rounding. These illustrations do not replace canonical signatures. Original serde-only standalone manifest is historical proposal, subordinate to ADR003/R1 internal packaging and dependency qualification; no new dependency admitted.

### Composition boundaries

Accounting supplies authoritative concepts and values; Ledger Core records; language change never reposts. Reporting owns content and periods; Documents owns layout and lifecycle; multilingual documents do not duplicate financial records. Multimodal owns recognition evidence; recognised text remains a candidate until externally verified. Canonical wire decimal 1234.56 is independent of display 1.234,56 or 1,234.56. Flutter owns UI resources; equivalent configurations across Android, iOS, Windows, macOS, Linux and Web require conformance evidence. Conditional capability packs: linguistic schema/validation only; platform owns installation, activation, dependency resolution and distribution. These are external composition examples, not consumer registrations or new graph edges.

### Original verification inventory (43 proposed files, logical coverage)

- conformance: language_tags, locale_resolution, unicode_normalisation, unicode_segmentation, bidirectional_text, collation, numbering_systems, plural_rules.
- financial_presentation: exact_decimals, large_amounts, currency_patterns, negative_amounts, display_precision, ambiguous_amounts, monetary_roundtrip, semantic_preservation.
- interoperability: canonical_wire_values, flutter_conformance, message_catalogues, dataset_compatibility.
- historical: locale_snapshots, terminology_versions, reproducibility.
- security: confusables, bidi_controls, malformed_unicode, mixed_digits, recursive_patterns, resource_exhaustion.
- concurrency: independent_contexts, shared_snapshots, concurrent_formatting.
- compatibility: legacy_messages, legacy_numeric_helpers, dataset_migrations.
- property: canonicalisation, exact_decimal_preservation, formatting_parsing, deterministic_resolution.
- regression: currency_fallback, ambiguous_separators, ambiguous_dates, locale_isolation.

All names denote original .rs proposals, not newly admitted physical files. Roundtrip equality applies only to lossless presentation with compatible context; rounded/compact output cannot reconstruct discarded digits. Fourteen financial scenarios: language, numbering, grouping, symbol, reduced precision, invalid amount, ambiguous amount, date presentation, direction, translated journal, dataset upgrade, concurrent locales, missing translation, unknown currency. Preserve authoritative values/identity/date/order; explicit errors or ambiguity, traceable fallback or unavailable outcome; no reposting or default precision.

Eleven benchmark proposals: locale_resolution, language_matching, unicode_normalisation, segmentation, collation, exact_decimal_formatting, monetary_formatting, message_formatting, dataset_loading, batch_reporting, concurrent_contexts. Measure workload, dataset edition, device class, allocation and concurrency; no fabricated performance guarantees.

Documentation coverage: architecture (overview, boundaries, resolution, data, integration); languages (addition, indigenous languages, identifiers, coverage); locales (addition, custom, inheritance, fallback); financial (exact amounts, symbols, terminology, parsing safety); translations (contribution, review, catalogues, quality); integration (external migration guidance only); security (Unicode, ambiguity, resources); operations (updates, history, offline, troubleshooting). Each significant file documents purpose, invariants, ownership, inputs, outputs, errors and verification.

### Original invariants I18N-001–056 (complete in this slice)

001 no Ledger Core duplication; 002 no posting; 003 no competing Money; 004 translation preserves financial meaning; 005 formatting preserves authoritative amount; 006 no silent FX; 007 symbol alone not currency identity; 008 no universal two decimals; 009 no exact-money float conversion; 010 invalid input not zero; 011 no silent ambiguity resolution; 012 no posting-order alteration; 013 canonical wire preserved; 014 classification identity preserved; 015 original evidence preserved.

016 language distinct from jurisdiction; 017 language distinct from currency; 018 locale distinct from identity; 019 display calendar distinct from accounting period; 020 extensible language IDs; 021 extensible scripts; 022 custom locales; 023 original text preserved; 024 traceable fallback; 025 language-neutral semantic IDs; 026 multilingual content; 027 no mandatory English; 028 translation distinct from transliteration; 029 declared coverage; 030 user-controlled preferences.

031 Safe Rust; 032 external dataset validation; 033 inheritance cycle detection; 034 applicable Unicode risk diagnostics; 035 no arbitrary pattern execution; 036 bounded resources; 037 offline operation; 038 deterministic resolution; 039 concurrent context isolation; 040 immutable snapshots; 041 no mandatory external AI; 042 no mandatory telemetry; 043 no sensitive trait inference from language; 044 provenance; 045 explicit unavailable historical editions.

046 dependency rules; 047 no Currency duplication; 048 no Calendar duplication; 049 no Jurisdiction duplication; 050 no Units duplication; 051 no Identity duplication; 052 no Documents duplication; 053 no Runtime duplication; 054 no platform sync duplication; 055 no capability-pack distribution duplication; 056 reuse mature verified libraries. I18N-057 is truncated at source boundary and remains pending confirmation.

### Proposed assurance refinements (not executed)

Verify budget exhaustion for each resource dimension; no allocation from unchecked size; independent locale contexts under concurrent failure; pinned dataset editions across batches; no silent fallback on unavailable history; lossless exact roundtrip only; explicit display-rounding loss; invalid precision range rejected; symbol collision does not resolve identity; canonical wire unaffected by locale; recognition candidate not authoritative; translated success message not posting proof; capability pack schema does not install; no consumer-specific dispatch; public facade hides internal details; benchmark claims require measured evidence. All five existing prerequisite routes remain open. No new canonical contracts, graph edges, dependencies or implementation admission. Accounting and Ledger Core untouched.


## B388 — Final original feature confirmation and individual consolidation closure

Source: Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc, characters 75001–87778. Completes section 91 and sections 92–98. All 98 numbered sections inspected across B383–388.

### Remaining original invariants
I18N-057 preserve existing consumer compatibility; 058 avoid hardcoded worldwide language inventories; 059 versioned reference data; 060 independently verified conformance; 061 historical reproducibility; 062 constrained devices; 063 native and applicable browser targets; 064 document implemented responsibilities; 065 no empty placeholders; 066 evidence for readiness claims. Together with B387, all 66 retained.

### Original roadmap traceability (not implementation admission)
1 governance; 2 localisation consumer audit; 3 Flutter resources; 4 gateway negotiation; 5 report/document formatting (2–5 external migration evidence); 6 Currency; 7 Calendar; 8 Jurisdiction; 9 Units; 10 Standards/Classification; 11 dependency rules (6–11 collective); 12 library evaluation; 13 manifest; 14 workspace registration (13–14 conditional on ADR003/R1, root internal default); 15 foundation types; 16 errors; 17 language IDs; 18 script IDs; 19 locale IDs; 20 canonicalisation; 21 language registry; 22 locale profiles; 23 inheritance; 24 negotiation; 25 preferences; 26 Unicode; 27 segmentation; 28 directionality; 29 collation; 30 transliteration; 31 grammar; 32 plurals; 33 numbering; 34 exact decimals; 35 monetary presentation; 36 strict parsing; 37 ambiguity; 38 temporal presentation; 39 measurements; 40 message descriptors; 41 message formatting; 42 terminology; 43 catalogues; 44 names; 45 addresses; 46 culture; 47 accessibility; 48 manifests; 49 dataset validation; 50 providers; 51 custom locales; 52 historical resolution; 53 Unicode security; 54 budgets; 55 concurrent contexts. Stages 15–55 conditional functional implementation, no new files admitted. 56 XTASK external generation; 57 English message migration; 58 numeric helper compatibility; 59 Accounting; 60 Reporting; 61 Documents; 62 Multimodal; 63 external interfaces; 64 Flutter (external migration, not independent Common admission prerequisites); 65 Unicode tests; 66 financial tests; 67 properties; 68 security/malformed input; 69 concurrency; 70 native/browser; 71 constrained benchmarks; 72 historical reproduction; 73 documentation; 74 independent review; 75 formal readiness. No stages asserted passed by this mapping.

### Original 40 acceptance criteria and disposition
P = independent provider design/assurance; C = collective/governance; M = external migration; F = final assessment. Classification only, not passes.
1 governance C; 2 consumer audit M; 3 dependency boundaries C; 4 Currency C; 5 Calendar C; 6 Jurisdiction C; 7 Units C; 8 API P; 9 Safe Rust P; 10 language IDs P; 11 negotiation P; 12 Unicode P; 13 scripts P; 14 exact decimal P; 15 precision boundaries C; 16 ambiguity P; 17 temporal boundaries C; 18 grammar P; 19 messages P; 20 terminology P; 21 translation review P; 22 custom locales P; 23 provenance P; 24 versioning P; 25 historical reproduction P; 26 offline P; 27 security P; 28 concurrent isolation P; 29 resource adaptation P; 30 Flutter M; 31 Reporting/Documents M; 32 Multimodal M; 33 canonical wire C; 34 migration plan M; 35 conformance tests P; 36 financial preservation tests P; 37 security tests P; 38 performance P; 39 independent review C; 40 formal D4 F. Totals P24 C10 M5 F1. Original 0/40 checklist is an unmeasured instrument, not current score.

### Operational coverage and historical evidence
Original eleven profiles: rural trader, household, informal business, international business, government, multinational, international institution, migrating user, indigenous community, offline installation, visually impaired user. These are examples, not a consumer registry or claims of delivered translations. Country expansion composes jurisdiction, currency, language/locale, calendar, accounting policy, regulatory policy, measurement and industry capability data under their respective authorities. No country-specific financial engine. Original sections 96–97 record historical inspection at 1f4d632c7025e310b38b8423d286fe02c93c4de1: 20 inspection rows, including historical directory absence, partial sibling inspections, pending consumer audit and library selection, no compilation or D4. Historical absence is not current absence: this design exists at the pinned confirmation commit. No fresh source audit claimed.

### Closure
Individual design consolidation complete; collective qualification and freeze remain pending. Preserve FC238–252, all five open prerequisite routes, consumer-neutral interfaces, no new graph edges or physical files. Original broad directory proposals remain logical coverage subject to canonical admission. No competing Money, financial arithmetic, posting, identity, network distribution or rendering. No implementation or Rust tests executed. Next consolidate Root Common, Currency, Units and Calendar from existing reviewed evidence before collective qualification.
