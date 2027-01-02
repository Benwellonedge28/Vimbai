**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### Vimbai — Internationalisation Crate Design Specification

Proposed directory: `rust/crates/common/internationalisation/` Proposed package: `vimbai_internationalisation` Implementation language: Safe Rust Architectural layer: Common foundations Target design readiness: D4 Operational scope: Worldwide, offline-first, self-hosted, distributed and federated environments.

### 1\. Purpose

The Internationalisation crate shall provide Vimbai's shared linguistic, cultural, regional and textual infrastructure.

It shall enable Vimbai to accommodate additional languages, writing systems, regional conventions and numbering systems without rewriting the financial engine, accounting domains, runtime or application architecture.

The fundamental principle shall be:

One internationalisation foundation. Extensible worldwide language support. Independent financial semantics. Consistent interpretation across every supported platform.

Internationalisation shall never change the authoritative monetary value, financial meaning, identity, ownership or posting status of a transaction.

### PART I — VERIFIED REPOSITORY BASELINE

### 2\. Actual repository inspection

I accessed the Vimbai repository through the Repository Manager and retrieved the complete `rust/crates/common/` directory inventory.

| Property                            | Verified result                          |
| ----------------------------------- | ---------------------------------------- |
| Repository                          | Benwellonedge28/Vimbai                   |
| Inspected commit                    | 1f4d632c7025e310b38b8423d286fe02c93c4de1 |
| Common directory entries            | 47                                       |
| Existing common specialist designs  | 15                                       |
| Internationalisation directory      | Not present                              |
| Internationalisation Cargo manifest | Not present                              |
| Existing shared common package      | vimbai_common                            |
| Existing implementation language    | Rust                                     |

[View the verified common directory](https://github.com/Benwellonedge28/Vimbai/tree/1f4d632c7025e310b38b8423d286fe02c93c4de1/rust/crates/common).

Internationalisation is therefore a genuinely new directory proposal. However, some related formatting and representation responsibilities already exist and must be reconciled.

### 3\. Actual existing common directory

```text
rust/crates/common/
├── Cargo.toml
├── actuarial/
│   └── ACTUARIAL-DESIGN.md
├── calendar/
│   └── CALENDAR-DESIGN.md
├── classification/
│   └── CLASSIFICATION-DESIGN.md
├── commodities/
│   └── COMMODITIES-DESIGN.md
├── contracts/
│   └── CONTRACTS-DESIGN.md
├── currency/
│   └── CURRENCY-DESIGN.md
├── economic_events/
│   └── ECONOMIC-EVENTS-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
├── financial_math/
│   └── FINANCIAL-MATH-DESIGN.md
├── jurisdiction/
│   └── JURISDICTION-DESIGN.md
├── market_data/
│   └── MARKET-DATA-DESIGN.md
├── standards/
│   └── STANDARDS-DESIGN.md
├── statistics/
│   └── STATISTICS-DESIGN.md
├── units/
│   └── UNITS-DESIGN.md
├── valuation/
│   └── VALUATION-DESIGN.md
├── src/
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── lib.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
└── tests/
    └── secret.rs
```

The proposed Internationalisation crate shall be added alongside these existing foundations.

### 4\. Verified source-code findings

I inspected the actual shared common implementation, including the complete `lib.rs`, `numbers.rs`, `normal.rs` and `Cargo.toml`, together with relevant portions of the currency and date implementations.

| Existing file         | Actual responsibility                                             | Required treatment                                                        |
| --------------------- | ----------------------------------------------------------------- | ------------------------------------------------------------------------- |
| src/lib.rs            | Shared exports, numeric helpers and English classification labels | Preserve semantics; separate translated presentation                      |
| src/numbers.rs        | Floating-point rounding and Python-compatible formatting          | Preserve legacy compatibility; do not use for exact monetary localisation |
| src/normal.rs         | Normal distribution and Black–Scholes mathematics                 | Unrelated to Unicode normalisation; leave unchanged                       |
| src/currencies.rs     | Currency lookup, precision, conversion and formatting             | Preserve currency authority                                               |
| src/iso_currencies.rs | Existing ISO currency catalogue                                   | Reference, not duplicate                                                  |
| src/money.rs          | Authoritative exact Money representation                          | Consume through approved boundaries                                       |
| src/dates.rs          | Calendar and temporal operations                                  | Preserve Calendar authority                                               |
| src/clock.rs          | System-clock operations                                           | Preserve temporal authority                                               |
| Cargo.toml            | Existing common package configuration                             | Reconcile workspace integration                                           |

### 5\. Specific implementation issues requiring attention

### 5.1 Existing English classification labels

The existing `common/src/lib.rs` contains:

```rust
pub fn favorable_adverse(value: f64) -> &'static str {
    if value > 0.0 {
        "Favorable"
    } else {
        "Adverse"
    }
}
```

This combines classification behaviour with English-language presentation.

The proposed migration shall introduce stable semantic classification identifiers and translate them at the presentation boundary.

Existing API behaviour must remain compatible until consumers have been migrated.

Internationalisation shall translate the classification; it shall not decide whether a financial variance is favourable or adverse.

### 5.2 Existing two-decimal helper

The existing `common/src/numbers.rs` contains:

```rust
pub fn money(value: f64) -> f64 {
    round_dp(value, 2)
}
```

This helper must not become the basis of worldwide monetary formatting.

Vimbai must distinguish:

* Authoritative exact monetary values.

* Currency-specific minor units.

* Financial rounding requirements.

* Display precision.

* Localised decimal and grouping separators.

Internationalisation shall own only the linguistic and presentation aspects.

### 5.3 Existing currency precision fallback

The existing currency implementation contains:

```rust
pub fn decimal_places(code: &str) -> i64 {
    find(code).map_or(2, |one| one.minor_units)
}
```

The source documents that callers are expected to have validated the currency beforehand.

Internationalisation shall not propagate this fallback into an unchecked worldwide currency formatter.

An unknown currency must produce an explicit unresolved-currency outcome or an approved code-only presentation. It must not silently acquire two decimal places.

### 5.4 Existing date functionality

The existing date implementation already provides shared calendar operations.

Internationalisation shall not introduce another Gregorian calendar algorithm, time-zone calculation engine or business-date arithmetic implementation.

It shall render and parse culturally appropriate representations using validated temporal fields supplied through the Calendar boundary.

### 6\. Existing architectural constraints

The repository's [dependency rules](https://github.com/Benwellonedge28/Vimbai/blob/1f4d632c7025e310b38b8423d286fe02c93c4de1/docs/architecture/dependency-rules.md) establish that common foundations must remain independent of higher architectural layers.

Rule R1 currently permits no internal workspace dependencies for the common family.

Consequently, Internationalisation must initially be designed as an independent, pure foundation receiving validated data through neutral input contracts.

Direct dependencies on sibling common crates must not be introduced until the repository's common-family dependency rules explicitly permit them.

The existing XTASK boundary verification shall remain authoritative.

### PART II — FUNDAMENTAL ARCHITECTURE

### 7\. Architectural position

Unicode

BCP 47

CLDR

Language registries

Writing systems

Approved custom locales

### Internationalisation

Language · Locale · Text · Grammar · Formatting · Parsing · Terminology

Application orchestration

Financial reporting

Business documents

External integrations

Notifications

Flutter applications

Multimodal processing

Intelligence

### Independent financial authority

Money · Accounting · Currency · Calendar · Ledger Core

Localisation changes representation, never financial truth.

### 8\. Fundamental capabilities

| Capability                 | Responsibility                                           |
| -------------------------- | -------------------------------------------------------- |
| Language infrastructure    | Identify and resolve languages                           |
| Locale infrastructure      | Resolve cultural and regional conventions                |
| Writing systems            | Represent scripts and text direction                     |
| Unicode processing         | Normalisation and character handling                     |
| Number presentation        | Localised exact decimal representation                   |
| Monetary presentation      | Currency symbols, names and display patterns             |
| Temporal presentation      | Localised date and time representation                   |
| Measurement presentation   | Localised measurement names and patterns                 |
| Grammar                    | Pluralisation and grammatical variation                  |
| Collation                  | Linguistically appropriate sorting                       |
| Segmentation               | Character, word and sentence boundaries                  |
| Transliteration            | Approved writing-system transformations                  |
| Terminology                | Consistent multilingual vocabulary                       |
| Message formatting         | Parameterised multilingual messages                      |
| Name presentation          | Culturally appropriate personal and organisational names |
| Address presentation       | Culturally appropriate address layouts                   |
| Locale negotiation         | Resolve supported preferences                            |
| Reference data             | Versioned linguistic and cultural datasets               |
| Compatibility              | Consistent behaviour across supported platforms          |
| Historical reproducibility | Preserve previous formatting and terminology versions    |

### 9\. Architectural principles

Internationalisation shall be:

* Data-driven.

* Language-independent.

* Region-independent.

* Unicode-aware.

* Offline-first.

* Deterministic.

* Thread-safe.

* Extensible.

* Historically reproducible.

* Resource-adaptive.

* Privacy-preserving.

* Platform-independent.

* Independently verifiable.

* Safe against malformed and malicious input.

* Independent of external translation services.

No language, culture or region shall require a separate financial engine.

### PART III — RESPONSIBILITY BOUNDARIES

### 10\. Non-duplication matrix

| Existing or proposed component | Authoritative responsibility              | Internationalisation responsibility            |
| ------------------------------ | ----------------------------------------- | ---------------------------------------------- |
| Common Money                   | Exact monetary arithmetic                 | Render validated decimal values                |
| Currency                       | Currency identity and monetary rules      | Currency display names and symbols             |
| Calendar                       | Dates, time zones and temporal arithmetic | Localised temporal presentation                |
| Jurisdiction                   | Legal and geographic jurisdictions        | Localised jurisdiction names                   |
| Units                          | Quantities, dimensions and conversions    | Measurement labels and patterns                |
| Commodities                    | Commodity definitions                     | Localised commodity terminology                |
| Financial instruments          | Instrument definitions                    | Localised instrument names                     |
| Standards                      | Standards and framework definitions       | Translated standard descriptions               |
| Classification                 | Classification identities                 | Localised classification labels                |
| Financial mathematics          | Financial calculations                    | Presentation of results                        |
| Statistics                     | Statistical computation                   | Localised statistical output                   |
| Actuarial                      | Actuarial computation                     | Presentation of actuarial results              |
| Accounting                     | Accounting semantics                      | Accounting terminology                         |
| Ledger Core                    | Authoritative posting                     | No posting responsibility                      |
| Reporting                      | Financial report construction             | Localised report content                       |
| Documents                      | Document lifecycle and generation         | Linguistic presentation contracts              |
| Data                           | Data governance and transformation        | Text-processing primitives                     |
| Intelligence                   | Analysis and recommendations              | Language-aware presentation                    |
| Multimodal                     | OCR and recognition                       | Text normalisation and language metadata       |
| Identity                       | User and organisational identities        | Name presentation                              |
| Security                       | Authorisation and security decisions      | Unicode security diagnostics                   |
| Runtime                        | Execution and resource management         | Pure resource-aware operations                 |
| Integrations                   | External-system communication             | Language-neutral interchange support           |
| Flutter                        | User interface and accessibility          | Shared localisation contracts                  |
| XTASK                          | Repository tooling                        | Dataset generation and verification invocation |

### 11\. Prohibited responsibilities

The crate shall not implement:

* Financial calculations or posting.

* Currency conversion.

* Taxation rules.

* Calendar arithmetic.

* Unit conversion.

* Legal jurisdiction resolution.

* Authentication or access control.

* Financial database storage.

* Synchronisation protocols.

* OCR engines.

* Speech recognition engines.

* General-purpose AI translation models.

* Font rendering engines.

* Application widgets.

* Document layout engines.

* Network download services.

* Independent package-management infrastructure.

These responsibilities shall remain within their authoritative components.

### PART IV — COMPLETE PROPOSED DIRECTORY STRUCTURE

### 12\. Master directory

```text
rust/crates/common/internationalisation/
├── Cargo.toml
├── README.md
├── AGENTS.md
├── INTERNATIONALISATION-DESIGN.md
├── INTERNATIONALISATION-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── DEPENDENCY-POLICY.md
├── DATA-PROVENANCE.md
├── LANGUAGE-COVERAGE.md
├── LOCALE-COVERAGE.md
├── UNICODE-CONFORMANCE.md
├── SECURITY.md
├── PRIVACY.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── VERIFICATION.md
├── IMPLEMENTATION-STATUS.md
├── CHANGELOG.md
├── LICENSES/
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── identifiers/
│   ├── languages/
│   ├── scripts/
│   ├── locales/
│   ├── negotiation/
│   ├── preferences/
│   ├── unicode/
│   ├── text/
│   ├── segmentation/
│   ├── directionality/
│   ├── collation/
│   ├── transliteration/
│   ├── orthography/
│   ├── grammar/
│   ├── numbering/
│   ├── formatting/
│   ├── parsing/
│   ├── messages/
│   ├── terminology/
│   ├── translations/
│   ├── names/
│   ├── addresses/
│   ├── cultural/
│   ├── accessibility/
│   ├── reference_data/
│   ├── providers/
│   ├── extensions/
│   ├── resolution/
│   ├── versioning/
│   ├── historical/
│   ├── security/
│   ├── validation/
│   ├── compatibility/
│   ├── performance/
│   ├── diagnostics/
│   └── verification/
│
├── data/
│   ├── manifests/
│   ├── registries/
│   ├── generated/
│   ├── terminology/
│   ├── custom/
│   └── provenance/
│
├── schemas/
│   ├── languages/
│   ├── locales/
│   ├── scripts/
│   ├── messages/
│   ├── terminology/
│   └── datasets/
│
├── tests/
│   ├── conformance/
│   ├── financial_presentation/
│   ├── interoperability/
│   ├── historical/
│   ├── security/
│   ├── concurrency/
│   ├── compatibility/
│   ├── property/
│   └── regression/
│
├── fixtures/
│   ├── unicode/
│   ├── languages/
│   ├── locales/
│   ├── numbering/
│   ├── financial/
│   ├── grammar/
│   ├── messages/
│   ├── malformed/
│   └── historical/
│
├── benches/
├── verification/
├── evidence/
├── examples/
└── docs/
```

All directories and files in this tree are proposed. They shall be implemented according to actual responsibilities, not created as empty placeholders.

### PART V — FOUNDATION INFRASTRUCTURE

### 13\. Foundation directory

```text
src/foundation/
├── mod.rs
├── types.rs
├── errors.rs
├── result.rs
├── context.rs
├── capabilities.rs
├── invariants.rs
├── limits.rs
├── policies.rs
├── traits.rs
├── provenance.rs
├── metadata.rs
├── resolution.rs
└── contracts/
    ├── mod.rs
    ├── language.rs
    ├── locale.rs
    ├── text.rs
    ├── formatting.rs
    ├── parsing.rs
    ├── provider.rs
    └── dataset.rs
```

### 14\. Proposed fundamental types

| Type              | Purpose                                     |
| ----------------- | ------------------------------------------- |
| LanguageId        | Canonical language identifier               |
| LanguageTag       | Structured BCP 47 language tag              |
| ScriptId          | Writing-system identifier                   |
| LocaleId          | Canonical locale identifier                 |
| LocaleProfile     | Validated regional presentation preferences |
| LocaleContext     | Immutable context for an operation          |
| TextDirection     | Writing direction                           |
| NumberingSystemId | Numbering-system reference                  |
| MessageId         | Stable message identifier                   |
| TermId            | Stable terminology identifier               |
| DatasetVersion    | Reference-data version                      |
| ResolutionTrace   | Locale-resolution evidence                  |
| FormattingResult  | Rendered representation and metadata        |
| ParsingResult     | Parsed candidate and validation outcome     |
| CoverageProfile   | Supported locale capabilities               |

These types are proposed and are not claims about existing repository APIs.

### 15\. Error architecture

Errors shall distinguish:

* Invalid language identifier.

* Unsupported language.

* Unsupported locale.

* Invalid script.

* Missing locale data.

* Ambiguous number.

* Ambiguous date.

* Invalid grouping.

* Unsupported numbering system.

* Invalid message pattern.

* Missing translation.

* Incompatible dataset.

* Malformed Unicode input at byte boundaries.

* Resource exhaustion.

* Unsafe text representation.

* Unavailable historical version.

Machine-readable error codes shall remain stable across languages.

A translated error message must never become the authoritative error identifier.

### PART VI — INTERNATIONAL IDENTIFIERS

### 16\. Identifier directory

```text
src/identifiers/
├── mod.rs
├── language.rs
├── script.rs
├── locale.rs
├── region.rs
├── variant.rs
├── extension.rs
├── numbering_system.rs
├── message.rs
├── terminology.rs
├── dataset.rs
├── canonicalisation/
│   ├── mod.rs
│   ├── casing.rs
│   ├── aliases.rs
│   ├── deprecated.rs
│   └── preferred_values.rs
└── validation/
    ├── mod.rs
    ├── syntax.rs
    ├── registry.rs
    └── compatibility.rs
```

Identifiers shall distinguish language, script, region, variant, extensions and private-use information.

For example:

| Identifier | Meaning                                           |
| ---------- | ------------------------------------------------- |
| sn-ZW      | Shona associated with Zimbabwe                    |
| en-ZW      | English associated with Zimbabwe                  |
| zu-ZA      | Zulu associated with South Africa                 |
| ar-EG      | Arabic associated with Egypt                      |
| zh-Hans-CN | Simplified-script Chinese associated with China   |
| zh-Hant-TW | Traditional-script Chinese associated with Taiwan |
| sr-Latn    | Serbian written in Latin script                   |
| sr-Cyrl    | Serbian written in Cyrillic script                |

Language tags shall not be used as proof of citizenship, physical location, ethnicity or legal jurisdiction.

### PART VII — UNIVERSAL LANGUAGE INFRASTRUCTURE

### 17\. Language directory

```text
src/languages/
├── mod.rs
├── definition.rs
├── registry.rs
├── metadata.rs
├── aliases.rs
├── autonyms.rs
├── exonyms.rs
├── status.rs
├── coverage.rs
├── relationships/
│   ├── mod.rs
│   ├── families.rs
│   ├── macrolanguages.rs
│   ├── varieties.rs
│   └── dialects.rs
├── historical/
│   ├── mod.rs
│   ├── deprecated.rs
│   ├── renamed.rs
│   └── historical_languages.rs
├── custom/
│   ├── mod.rs
│   ├── registration.rs
│   ├── validation.rs
│   └── private_use.rs
└── resolution/
    ├── mod.rs
    ├── lookup.rs
    ├── matching.rs
    └── fallback.rs
```

### 18\. Worldwide language support

The architecture shall accommodate:

| Language category       | Requirement                               |
| ----------------------- | ----------------------------------------- |
| International languages | Widely used languages                     |
| National languages      | Country-specific official languages       |
| Indigenous languages    | Community and indigenous languages        |
| Regional languages      | Regional linguistic conventions           |
| Minority languages      | Languages with limited commercial support |
| Historical languages    | Historical documents where supported      |
| Constructed languages   | Valid registered or custom definitions    |
| Sign languages          | Language identification and metadata      |
| Dialects and varieties  | Extensible regional distinctions          |
| Multilingual content    | Multiple languages within one document    |

Support for a language identifier does not mean that Vimbai already possesses a complete translation for that language.

### 19\. Language support levels

| Level | Capability                                            |
| ----- | ----------------------------------------------------- |
| L0    | Language identifiable                                 |
| L1    | Unicode text supported                                |
| L2    | Basic locale formatting supported                     |
| L3    | Grammar and terminology supported                     |
| L4    | Core application translation reviewed                 |
| L5    | Financial documents and reports reviewed              |
| L6    | Specialist and jurisdictional terminology reviewed    |
| L7    | Comprehensive verified coverage within declared scope |

These are proposed language coverage levels, separate from Vimbai's D0–D7 engineering readiness model.

### PART VIII — WRITING SYSTEMS

### 20\. Scripts directory

```text
src/scripts/
├── mod.rs
├── registry.rs
├── definition.rs
├── identifiers.rs
├── properties.rs
├── direction.rs
├── coverage.rs
├── detection/
│   ├── mod.rs
│   ├── character_script.rs
│   ├── script_runs.rs
│   └── mixed_scripts.rs
├── relationships/
│   ├── mod.rs
│   ├── language_scripts.rs
│   └── script_variants.rs
└── validation/
    ├── mod.rs
    ├── script_compatibility.rs
    └── identifier_scripts.rs
```

### 21\. Writing-system coverage

### Vimbai

Latin

### المحاسبة

Arabic

### 会计

Chinese

### Учёт

Cyrillic

### लेखांकन

Devanagari

### חשבונאות

Hebrew

### ሂሳብ

Ethiopic

### 会計

Japanese

### 회계

Korean

### การบัญชี

Thai

### হিসাবরক্ষণ

Bengali

### Λογιστική

Greek

These are illustrative writing-system examples, not verified Vimbai translations.

The architecture shall accommodate all applicable Unicode-encoded scripts, including newly introduced scripts through versioned reference-data updates.

Actual font availability, glyph shaping, keyboard input and screen rendering remain platform responsibilities.

### PART IX — LOCALE INFRASTRUCTURE

### 22\. Locale directory

```text
src/locales/
├── mod.rs
├── identifier.rs
├── definition.rs
├── profile.rs
├── registry.rs
├── metadata.rs
├── aliases.rs
├── capabilities.rs
├── inheritance/
│   ├── mod.rs
│   ├── parents.rs
│   ├── overrides.rs
│   ├── fallback.rs
│   └── cycle_detection.rs
├── extensions/
│   ├── mod.rs
│   ├── unicode_extensions.rs
│   ├── transformed_extensions.rs
│   └── private_use.rs
├── matching/
│   ├── mod.rs
│   ├── exact.rs
│   ├── language.rs
│   ├── script.rs
│   ├── region.rs
│   └── distance.rs
├── defaults/
│   ├── mod.rs
│   ├── numbering.rs
│   ├── date_patterns.rs
│   ├── hour_cycle.rs
│   └── measurement_preferences.rs
└── custom/
    ├── mod.rs
    ├── definition.rs
    ├── inheritance.rs
    ├── overrides.rs
    └── validation.rs
```

### 23\. Independent preference dimensions

Vimbai must allow users to select independent preferences.

### Illustrative locale configuration

Demonstrates independent preferences, not an existing Vimbai settings screen.Interface languageShonaRegional formattingZimbabweBook currencyUSDDisplay calendarGregorianLegal jurisdictionZimbabwe

Resolved independent preferences

Language

sn-ZW

Formatting locale

en-ZW

Book currency

USD

Display calendar

Gregorian

Jurisdiction

Zimbabwe

The Internationalisation crate shall resolve linguistic preferences. It shall not independently assign a Book currency, accounting calendar or legal jurisdiction.

### PART X — LOCALE NEGOTIATION

### 24\. Negotiation directory

```text
src/negotiation/
├── mod.rs
├── request.rs
├── response.rs
├── preference_order.rs
├── supported_locales.rs
├── quality_weights.rs
├── matching.rs
├── fallback.rs
├── resolution_trace.rs
└── sources/
    ├── mod.rs
    ├── explicit.rs
    ├── user.rs
    ├── document.rs
    ├── organisation.rs
    ├── device.rs
    └── protocol.rs
```

### 25\. Locale resolution

Explicit operation or document locale

Applicable user preferences

Permitted organisational defaults

Device or protocol preferences

Supported language and script matching

Configured fallback locale

Resolved locale and provenance

The caller shall determine which preference sources are applicable. Internationalisation shall execute the supplied resolution policy deterministically.

A mandatory regulatory document language must not be overridden merely because the user prefers another interface language.

Fallback must be explicit and traceable.

### PART XI — UNICODE INFRASTRUCTURE

### 26\. Unicode directory

```text
src/unicode/
├── mod.rs
├── version.rs
├── scalar.rs
├── properties.rs
├── categories.rs
├── encoding/
│   ├── mod.rs
│   ├── utf8.rs
│   ├── utf16.rs
│   ├── decoding.rs
│   └── validation.rs
├── normalisation/
│   ├── mod.rs
│   ├── canonical.rs
│   ├── compatibility.rs
│   ├── composition.rs
│   └── decomposition.rs
├── casing/
│   ├── mod.rs
│   ├── uppercase.rs
│   ├── lowercase.rs
│   ├── titlecase.rs
│   ├── casefold.rs
│   └── locale_sensitive.rs
├── characters/
│   ├── mod.rs
│   ├── combining_marks.rs
│   ├── whitespace.rs
│   ├── punctuation.rs
│   ├── controls.rs
│   ├── symbols.rs
│   └── variation_selectors.rs
└── equivalence/
    ├── mod.rs
    ├── canonical.rs
    ├── compatibility.rs
    └── comparison.rs
```

### 27\. Unicode normalisation

| Form | Purpose                     |
| ---- | --------------------------- |
| NFC  | Canonical composition       |
| NFD  | Canonical decomposition     |
| NFKC | Compatibility composition   |
| NFKD | Compatibility decomposition |

Normalisation must be context-specific.

Original user-provided names, financial descriptions and document evidence shall remain preservable.

A normalised search representation must not silently replace the original evidence.

Cryptographic signatures, identifiers and canonical ledger payloads must never be transformed by an unauthorised Unicode normalisation operation.

### 28\. Text architecture

```text
src/text/
├── mod.rs
├── representation.rs
├── original.rs
├── normalised.rs
├── multilingual.rs
├── annotated.rs
├── language_runs.rs
├── script_runs.rs
├── whitespace.rs
├── punctuation.rs
├── line_endings.rs
├── transformations.rs
└── comparison.rs
```

The architecture shall distinguish original text, display text, normalised search text and canonical protocol text.

These representations are not interchangeable.

### PART XII — SEGMENTATION AND DIRECTIONALITY

### 29\. Segmentation directory

```text
src/segmentation/
├── mod.rs
├── grapheme.rs
├── word.rs
├── sentence.rs
├── line.rs
├── boundaries.rs
├── dictionary_provider.rs
├── locale_tailoring.rs
├── streaming.rs
└── validation.rs
```

Text processing shall not assume that:

* One byte represents one character.

* One Unicode scalar represents one visible character.

* Every language separates words with spaces.

* Every sentence ends with an English full stop.

### 30\. Directionality directory

```text
src/directionality/
├── mod.rs
├── direction.rs
├── bidi.rs
├── embedding.rs
├── isolation.rs
├── mixed_content.rs
├── numeric_runs.rs
├── control_characters.rs
├── logical_order.rs
└── validation.rs
```

Left-to-right presentation

Invoice total

USD 1,250.00

Right-to-left presentation example

USD 1,250.00

إجمالي الفاتورة

Both representations refer to the same financial value.

The crate shall provide directionality information and safe text-isolation primitives. Flutter and document renderers shall remain responsible for actual layout.

### PART XIII — COLLATION AND MULTILINGUAL SEARCH

### 31\. Collation directory

```text
src/collation/
├── mod.rs
├── collator.rs
├── configuration.rs
├── strength.rs
├── sort_key.rs
├── comparison.rs
├── tailoring.rs
├── numeric_order.rs
├── case_order.rs
├── accent_handling.rs
├── search/
│   ├── mod.rs
│   ├── equivalence.rs
│   ├── matching.rs
│   ├── prefix.rs
│   └── token_comparison.rs
└── versioning/
    ├── mod.rs
    ├── compatibility.rs
    └── key_version.rs
```

### 32\. Collation requirements

Vimbai shall support linguistically appropriate ordering of customers, suppliers, employees, products, organisations and documents.

Collation shall accommodate:

* Accent-sensitive and accent-insensitive comparison.

* Locale-sensitive case handling.

* Numeric ordering.

* Language-specific alphabet ordering.

* Script-specific tailoring.

* Stable secondary ordering.

Collation keys shall be versioned because linguistic sorting rules may change.

Database indexes, search engines and pagination implementations remain outside this crate.

Financial posting order shall never depend on linguistic collation.

### PART XIV — TRANSLITERATION AND ORTHOGRAPHY

### 33\. Transliteration directory

```text
src/transliteration/
├── mod.rs
├── identifiers.rs
├── registry.rs
├── rules.rs
├── transformation.rs
├── direction.rs
├── reversible.rs
├── lossy.rs
├── provenance.rs
├── streaming.rs
└── validation.rs
```

Transliteration changes writing systems. It is not semantic translation.

For example, a Cyrillic or Arabic personal name may be represented in Latin script for a particular document, while the original name remains preserved.

Lossy transformations shall be explicitly identified.

### 34\. Orthography directory

```text
src/orthography/
├── mod.rs
├── conventions.rs
├── variants.rs
├── spelling_profiles.rs
├── punctuation.rs
├── quotation.rs
├── capitalisation.rs
├── abbreviations.rs
└── validation.rs
```

The crate shall support different orthographic conventions without automatically correcting legally significant names or financial evidence.

General-purpose spell-checking, language recognition and machine translation engines shall remain external providers or appropriate higher-level components.

### PART XV — GRAMMAR INFRASTRUCTURE

### 35\. Grammar directory

```text
src/grammar/
├── mod.rs
├── features.rs
├── grammatical_number.rs
├── grammatical_gender.rs
├── grammatical_case.rs
├── noun_classes.rs
├── agreement.rs
├── pluralisation/
│   ├── mod.rs
│   ├── cardinal.rs
│   ├── ordinal.rs
│   ├── ranges.rs
│   ├── operands.rs
│   └── rules.rs
├── inflection/
│   ├── mod.rs
│   ├── patterns.rs
│   ├── selection.rs
│   └── provider.rs
└── validation/
    ├── mod.rs
    ├── rule_validation.rs
    └── coverage.rs
```

### 36\. Pluralisation

Vimbai shall not assume every language has only singular and plural forms.

The infrastructure shall support locale-specific plural categories, including zero, one, two, few, many and other where applicable.

Grammar selection shall use the appropriate numeric operands, including visible fractional digits where required by the applicable rules.

Grammatical gender shall describe linguistic properties and shall not be used to infer personal identity characteristics.

### PART XVI — UNIVERSAL NUMBERING SYSTEMS

### 37\. Numbering directory

```text
src/numbering/
├── mod.rs
├── registry.rs
├── definition.rs
├── symbols.rs
├── digits.rs
├── positional.rs
├── algorithmic.rs
├── grouping.rs
├── decimal_separator.rs
├── sign_patterns.rs
├── exponent_patterns.rs
├── conversion/
│   ├── mod.rs
│   ├── digit_mapping.rs
│   ├── canonical_digits.rs
│   └── display_digits.rs
├── spellout/
│   ├── mod.rs
│   ├── rules.rs
│   ├── cardinal.rs
│   └── ordinal.rs
└── validation/
    ├── mod.rs
    ├── digit_sequences.rs
    ├── grouping.rs
    └── mixed_numbering.rs
```

### 38\. Worldwide numeric presentation

### Exact decimal localisation demonstration

Canonical decimal value

Presentation locale

English — Zimbabwe

German — Germany

French — France

English — India

Arabic — Egypt

Localised representation

### 1,234,567.89

Original value: 1234567.89Illustrative formatter preserving decimal digits; not the implemented Rust crate or a complete CLDR formatter.

The production implementation shall use verified locale patterns and exact decimal representations.

It shall not convert monetary values to binary floating point for localisation.

### PART XVII — UNIVERSAL FORMATTING

### 39\. Formatting directory

```text
src/formatting/
├── mod.rs
├── context.rs
├── options.rs
├── result.rs
├── patterns.rs
├── numbers/
│   ├── mod.rs
│   ├── integers.rs
│   ├── decimals.rs
│   ├── grouping.rs
│   ├── percentages.rs
│   ├── scientific.rs
│   ├── compact.rs
│   └── signs.rs
├── monetary/
│   ├── mod.rs
│   ├── input.rs
│   ├── currency_names.rs
│   ├── currency_symbols.rs
│   ├── currency_codes.rs
│   ├── positive_patterns.rs
│   ├── negative_patterns.rs
│   ├── accounting_patterns.rs
│   ├── precision_display.rs
│   └── ambiguity.rs
├── temporal/
│   ├── mod.rs
│   ├── date_fields.rs
│   ├── time_fields.rs
│   ├── date_patterns.rs
│   ├── time_patterns.rs
│   ├── calendar_names.rs
│   ├── month_names.rs
│   ├── weekday_names.rs
│   ├── era_names.rs
│   ├── day_periods.rs
│   ├── timezone_names.rs
│   └── intervals.rs
├── measurements/
│   ├── mod.rs
│   ├── unit_names.rs
│   ├── compound_units.rs
│   ├── quantity_patterns.rs
│   └── display_width.rs
├── lists/
│   ├── mod.rs
│   ├── conjunction.rs
│   ├── disjunction.rs
│   └── sequences.rs
└── ranges/
    ├── mod.rs
    ├── numeric.rs
    ├── monetary.rs
    └── temporal.rs
```

### 40\. Financial presentation rules

| Value                | Illustrative presentation |
| -------------------- | ------------------------- |
| USD 1234.56          | $1,234.56                 |
| EUR 1234.56          | 1.234,56 €                |
| JPY 1234             | ¥1,234                    |
| KWD 1234.567         | KWD 1,234.567             |
| Negative USD 1234.56 | (USD 1,234.56)            |

These are examples of possible presentation patterns. The exact result shall depend on the selected locale, currency metadata and display policy.

A currency symbol such as `$` shall not be treated as an unambiguous currency identifier.

### 41\. Exact monetary formatting architecture

### Authoritative Money

Exact decimal value

### Currency and financial policy

Validated currency and applicable precision

### Internationalisation

Digits · Separators · Symbols · Sign patterns

### Localised financial representation

Original authoritative value remains unchanged

The crate shall respect Vimbai's existing monetary policy, including its six-decimal wire and journal boundary, without treating six decimal places as the universal internal or display precision.

Display rounding must be explicitly authorised by the caller's presentation policy. It must never be written back as the authoritative transaction amount merely because the value was displayed.

### PART XVIII — UNIVERSAL PARSING

### 42\. Parsing directory

```text
src/parsing/
├── mod.rs
├── context.rs
├── result.rs
├── confidence.rs
├── ambiguity.rs
├── strictness.rs
├── numbers/
│   ├── mod.rs
│   ├── integers.rs
│   ├── decimals.rs
│   ├── digits.rs
│   ├── grouping.rs
│   ├── percentages.rs
│   └── signs.rs
├── monetary/
│   ├── mod.rs
│   ├── amount.rs
│   ├── symbol_candidates.rs
│   ├── code_candidates.rs
│   └── validation.rs
├── temporal/
│   ├── mod.rs
│   ├── date_candidates.rs
│   ├── time_candidates.rs
│   ├── month_names.rs
│   └── ambiguity.rs
├── measurements/
│   ├── mod.rs
│   ├── quantity.rs
│   └── unit_candidates.rs
└── validation/
    ├── mod.rs
    ├── full_consumption.rs
    ├── unexpected_characters.rs
    ├── malformed_input.rs
    └── resource_budget.rs
```

### 43\. Financial input ambiguity

The same input can have different meanings in different locales.

Input

### 1,234

English grouping convention

### 1234

German decimal convention

### 1.234

Without a resolved parsing locale, silently selecting either interpretation could create a material financial error.

Similarly, `03/04/2026` may represent 3 April or 4 March.

Internationalisation shall return an explicit ambiguity outcome when the applicable context cannot resolve the input safely.

### 44\. Parsing outcomes

| Outcome            | Meaning                                      |
| ------------------ | -------------------------------------------- |
| Exact              | Input has one valid interpretation           |
| Normalised         | Representation changed without semantic loss |
| Ambiguous          | Multiple interpretations remain              |
| Invalid            | Input violates applicable syntax             |
| Unsupported        | Required locale capability is unavailable    |
| Incomplete         | Additional information is required           |
| Resource exhausted | Processing budget was exceeded               |

Invalid or missing financial input must never become zero automatically.

Parsing shall not commit transactions.

### PART XIX — MESSAGE FORMATTING

### 45\. Messages directory

```text
src/messages/
├── mod.rs
├── identifier.rs
├── descriptor.rs
├── arguments.rs
├── pattern.rs
├── registry.rs
├── resolution.rs
├── formatting/
│   ├── mod.rs
│   ├── interpolation.rs
│   ├── selection.rs
│   ├── plural_selection.rs
│   ├── grammatical_selection.rs
│   └── escaping.rs
├── validation/
│   ├── mod.rs
│   ├── placeholders.rs
│   ├── argument_types.rs
│   ├── missing_arguments.rs
│   └── pattern_complexity.rs
└── compatibility/
    ├── mod.rs
    ├── legacy_messages.rs
    └── schema_versions.rs
```

### 46\. Structured message contract

A financial component should return a stable message identity and typed arguments rather than permanently embedding English sentences into its semantic result.

Proposed example:

```json
{
  "message_id": "accounting.journal.posted",
  "arguments": {
    "entry_reference": "JE-2026-0001"
  }
}
```

The message communicates an existing authoritative outcome.

Internationalisation may render the message in another language, but it cannot establish that the journal was posted.

### 47\. Message security

Message patterns shall not execute arbitrary Rust, JavaScript, shell commands or external programs.

Interpolation must distinguish trusted templates from untrusted user-provided arguments.

Output-specific HTML, XML and document escaping shall remain coordinated with the appropriate renderer.

### PART XX — UNIVERSAL TERMINOLOGY

### 48\. Terminology directory

```text
src/terminology/
├── mod.rs
├── identifier.rs
├── concept_reference.rs
├── term.rs
├── definition.rs
├── registry.rs
├── synonyms.rs
├── abbreviations.rs
├── usage.rs
├── grammatical_metadata.rs
├── contexts/
│   ├── mod.rs
│   ├── accounting.rs
│   ├── finance.rs
│   ├── taxation.rs
│   ├── banking.rs
│   ├── insurance.rs
│   ├── pensions.rs
│   ├── investment.rs
│   ├── treasury.rs
│   ├── commerce.rs
│   └── general.rs
├── resolution/
│   ├── mod.rs
│   ├── language.rs
│   ├── jurisdiction_reference.rs
│   ├── framework_reference.rs
│   └── fallback.rs
└── verification/
    ├── mod.rs
    ├── review_status.rs
    ├── consistency.rs
    └── provenance.rs
```

The context modules shall provide terminology selection and validation, not financial domain implementations.

### 49\. Financial terminology

| Concept                      | Example English label |
| ---------------------------- | --------------------- |
| accounting.asset             | Asset                 |
| accounting.liability         | Liability             |
| accounting.equity            | Equity                |
| accounting.revenue           | Revenue               |
| accounting.expense           | Expense               |
| accounting.debit             | Debit                 |
| accounting.credit            | Credit                |
| accounting.retained_earnings | Retained earnings     |
| finance.cash_flow            | Cash flow             |
| insurance.premium            | Insurance premium     |
| actuarial.present_value      | Present value         |

These are proposed concept references. Actual semantic identifiers shall be reconciled with the existing authoritative domains and classifications.

Different accounting frameworks may require different terminology for related concepts.

Internationalisation shall preserve those distinctions rather than assuming that all translations are semantically interchangeable.

### PART XXI — TRANSLATION INFRASTRUCTURE

### 50\. Translations directory

```text
src/translations/
├── mod.rs
├── catalogue.rs
├── entry.rs
├── source_reference.rs
├── language_pair.rs
├── context.rs
├── provenance.rs
├── review_status.rs
├── coverage.rs
├── resolution.rs
├── fallback.rs
├── validation/
│   ├── mod.rs
│   ├── completeness.rs
│   ├── placeholders.rs
│   ├── terminology.rs
│   └── compatibility.rs
└── interchange/
    ├── mod.rs
    ├── catalogue_contract.rs
    └── resource_mapping.rs
```

### 51\. Translation lifecycle

Authoritative semantic concept

Source-language message

Translation proposal

Linguistic review

Financial or specialist review where required

Versioned catalogue publication

Verified localised presentation

### 52\. Translation status

| Status                  | Meaning                                   |
| ----------------------- | ----------------------------------------- |
| Missing                 | No translation available                  |
| Draft                   | Proposed translation                      |
| Machine-assisted        | Generated with automated assistance       |
| Linguistically reviewed | Reviewed for language quality             |
| Specialist reviewed     | Reviewed for applicable financial meaning |
| Approved                | Eligible for declared use                 |
| Deprecated              | Replaced by a newer version               |
| Withdrawn               | No longer approved                        |

Financially significant and legally required translations shall receive appropriate specialist review.

Machine-assisted translation must not silently become an authoritative interpretation of a financial standard or legal obligation.

### 53\. Flutter translation boundary

Flutter shall continue to own application-specific translated interface resources, including ARB resources where adopted by its design.

The Rust Internationalisation crate shall own shared linguistic contracts, terminology, backend message descriptors and reusable locale behaviour.

Shared translations should be generated or synchronised from one approved source where appropriate. Two independently maintained copies of the same financial terminology shall be avoided.

### PART XXII — PERSONAL AND ORGANISATIONAL NAMES

### 54\. Names directory

```text
src/names/
├── mod.rs
├── presentation_fields.rs
├── personal/
│   ├── mod.rs
│   ├── patterns.rs
│   ├── mononyms.rs
│   ├── multiple_names.rs
│   ├── prefixes.rs
│   ├── suffixes.rs
│   └── initials.rs
├── organisational/
│   ├── mod.rs
│   ├── display_names.rs
│   ├── legal_name_presentation.rs
│   └── abbreviations.rs
├── formatting.rs
├── sorting.rs
├── transliteration.rs
└── validation.rs
```

Vimbai must not assume every person has a first name and surname.

The architecture shall accommodate mononyms, patronymics, matronymics, multiple surnames, compound names, different name orders and names written in multiple scripts.

Identity shall retain ownership of authoritative personal and organisational records.

Internationalisation shall only determine how supplied name fields are presented.

### PART XXIII — INTERNATIONAL ADDRESS PRESENTATION

### 55\. Addresses directory

```text
src/addresses/
├── mod.rs
├── presentation_fields.rs
├── patterns.rs
├── formatting.rs
├── line_order.rs
├── script_preferences.rs
├── postal_presentation.rs
├── rural_presentation.rs
├── incomplete_addresses.rs
├── international_presentation.rs
└── validation.rs
```

Address presentation shall support countries with different ordering conventions, rural addresses, informal addresses and addresses without postal codes.

Jurisdiction and applicable identity or organisational components shall remain responsible for geographic and authoritative address information.

This crate shall not implement geocoding, postal delivery validation or location tracking.

### PART XXIV — CULTURAL AND ACCESSIBILITY INFRASTRUCTURE

### 56\. Cultural directory

```text
src/cultural/
├── mod.rs
├── conventions.rs
├── punctuation.rs
├── quotation_styles.rs
├── paper_size_preferences.rs
├── measurement_preferences.rs
├── hour_cycle_preferences.rs
├── naming_preferences.rs
├── language_register.rs
└── overrides.rs
```

Cultural preferences shall be configurable.

They must not become assumptions about an individual based on nationality, language or physical location.

### 57\. Accessibility directory

```text
src/accessibility/
├── mod.rs
├── language_annotations.rs
├── pronunciation_metadata.rs
├── spoken_number_patterns.rs
├── spoken_currency_patterns.rs
├── abbreviation_expansion.rs
├── text_direction_metadata.rs
├── simplified_terminology.rs
└── validation.rs
```

The crate shall provide language-related accessibility primitives for consumption by Flutter and document renderers.

It shall not implement screen readers, speech synthesis engines or platform accessibility APIs.

### PART XXV — INTERNATIONAL REFERENCE DATA

### 58\. Standards and data sources

Vimbai should consume recognised international standards and verified reference datasets instead of manually inventing global linguistic rules.

| Standard or dataset           | Responsibility                             |
| ----------------------------- | ------------------------------------------ |
| Unicode Standard              | Character representation                   |
| Unicode CLDR                  | Locale data and cultural conventions       |
| UTS #35                       | Interpretation of locale data              |
| BCP 47                        | Language tagging                           |
| IANA Language Subtag Registry | Registered language subtags                |
| ISO 639                       | Language identifiers                       |
| ISO 15924                     | Writing-system identifiers                 |
| UAX #9                        | Bidirectional text                         |
| UAX #14                       | Line breaking                              |
| UAX #15                       | Unicode normalisation                      |
| UAX #29                       | Text segmentation                          |
| UTS #10                       | Unicode collation                          |
| UTS #39                       | Unicode security mechanisms                |
| XLIFF                         | Translation interchange where applicable   |
| ICU MessageFormat             | Candidate message-pattern interoperability |

Unicode's CLDR specification covers locale identifiers, inheritance, formatting, collation, grammar and other internationalisation functions. It also provides mechanisms for custom locale data and conformance testing. unicode.org

Actual standards versions shall be pinned and recorded. Supporting a subset of a standard must not be advertised as complete conformance.

### 59\. Reference-data source directory

```text
src/reference_data/
├── mod.rs
├── manifest.rs
├── dataset.rs
├── dataset_id.rs
├── metadata.rs
├── version.rs
├── provenance.rs
├── coverage.rs
├── compatibility.rs
├── loading/
│   ├── mod.rs
│   ├── embedded.rs
│   ├── supplied_bytes.rs
│   └── validated_snapshot.rs
├── validation/
│   ├── mod.rs
│   ├── schema.rs
│   ├── references.rs
│   ├── inheritance.rs
│   ├── integrity_metadata.rs
│   └── resource_budget.rs
└── indexing/
    ├── mod.rs
    ├── languages.rs
    ├── locales.rs
    ├── scripts.rs
    └── resources.rs
```

### 60\. Physical data directory

```text
data/
├── README.md
├── manifests/
│   ├── dataset-index.json
│   ├── unicode.json
│   ├── cldr.json
│   └── language-registry.json
├── registries/
│   ├── languages/
│   ├── scripts/
│   ├── locales/
│   └── numbering_systems/
├── generated/
│   ├── language_metadata/
│   ├── locale_patterns/
│   ├── grammar_rules/
│   ├── collation_data/
│   ├── text_properties/
│   └── display_names/
├── terminology/
│   ├── common/
│   ├── financial/
│   └── specialist/
├── custom/
│   ├── languages/
│   ├── locales/
│   └── terminology/
└── provenance/
    ├── source-references.json
    ├── licences.json
    ├── generation-manifest.json
    └── SHA256SUMS
```

Large upstream datasets shall not be copied indiscriminately into the repository.

The implementation shall determine whether to embed compact generated data, use approved external data packages or reference a future shared reference-data distribution service.

Internationalisation owns the interpretation of linguistic datasets, not their network distribution.

### PART XXVI — DATA PROVIDERS

### 61\. Providers directory

```text
src/providers/
├── mod.rs
├── contracts.rs
├── capabilities.rs
├── embedded.rs
├── supplied.rs
├── composite.rs
├── fallback.rs
├── snapshot.rs
├── compatibility.rs
└── validation.rs
```

### 62\. Provider architecture

| Provider               | Responsibility                                |
| ---------------------- | --------------------------------------------- |
| Embedded provider      | Baseline offline linguistic data              |
| Supplied-data provider | Validated caller-provided datasets            |
| Composite provider     | Resolve approved datasets together            |
| Historical provider    | Resolve retained historical versions          |
| Custom provider        | Approved user or community locale definitions |

The common crate shall not directly contact remote servers.

Platform or application components may acquire datasets and provide validated snapshots through the common provider contract.

### 63\. Library selection

Existing mature Rust internationalisation libraries should be evaluated before implementing algorithms manually.

Potential candidates include ICU4X and appropriate Unicode and BCP 47 libraries.

Dependency selection must verify:

| Requirement                | Verification                              |
| -------------------------- | ----------------------------------------- |
| Safe Rust policy           | Repository-compatible implementation      |
| Unicode correctness        | Applicable conformance suites             |
| Offline operation          | No mandatory network calls                |
| Portability                | Native and applicable WebAssembly targets |
| Exact numeric presentation | No monetary floating-point conversion     |
| Resource consumption       | Suitable for constrained devices          |
| Licensing                  | Compatible with repository policy         |
| Data versioning            | Reproducible snapshots                    |
| Maintenance                | Sustainable upstream support              |

No specific dependency version is mandated by this design before the dependency audit.

### PART XXVII — CUSTOM LANGUAGES AND LOCALE EXTENSIONS

### 64\. Extensions directory

```text
src/extensions/
├── mod.rs
├── manifest.rs
├── language_extension.rs
├── locale_extension.rs
├── terminology_extension.rs
├── numbering_extension.rs
├── inheritance.rs
├── compatibility.rs
├── resolution.rs
└── validation/
    ├── mod.rs
    ├── identifiers.rs
    ├── references.rs
    ├── patterns.rs
    ├── conflicts.rs
    └── resource_budget.rs
```

### 65\. Adding another language

Identify or register the language

Define applicable scripts and locale relationships

Supply approved linguistic data

Supply translations and financial terminology

Validate references, patterns and coverage

Complete linguistic and specialist review

Publish a versioned compatible dataset

Resolve through the existing Internationalisation crate

Adding a language shall ordinarily require new data, not changes to the core Rust algorithms.

New linguistic behaviour unsupported by the existing algorithms may require an implementation extension, but shall not require rewriting the entire crate.

### PART XXVIII — VERSIONING AND HISTORICAL REPRODUCIBILITY

### 66\. Versioning directory

```text
src/versioning/
├── mod.rs
├── dataset_version.rs
├── schema_version.rs
├── algorithm_version.rs
├── unicode_version.rs
├── cldr_version.rs
├── catalogue_version.rs
├── compatibility.rs
├── change_classification.rs
└── migration_contract.rs
```

### 67\. Historical directory

```text
src/historical/
├── mod.rs
├── snapshot_reference.rs
├── locale_snapshot.rs
├── terminology_snapshot.rs
├── formatting_snapshot.rs
├── resolution.rs
├── reproduction.rs
└── unavailable_version.rs
```

### 68\. Historical financial presentation

Suppose an organisation generates a financial report in 2026 and a terminology or locale dataset changes in 2030.

Vimbai should distinguish:

| Operation                                | Expected behaviour                                      |
| ---------------------------------------- | ------------------------------------------------------- |
| Reproduce original report                | Use original retained presentation metadata             |
| Render historical figures today          | Use explicitly selected current locale data             |
| Translate historical report              | Preserve financial values and identify new presentation |
| Verify original document                 | Verify original artifact and provenance                 |
| Regenerate unavailable historical format | Report the limitation explicitly                        |

Internationalisation shall not modify historical ledger entries.

Original document bytes and document retention remain the responsibility of the Documents and Data components.

### PART XXIX — SECURITY ARCHITECTURE

### 69\. Internationalisation security directory

```text
src/security/
├── mod.rs
├── text_risk.rs
├── confusables.rs
├── mixed_scripts.rs
├── invisible_characters.rs
├── bidi_controls.rs
├── identifier_diagnostics.rs
├── suspicious_numbers.rs
├── malformed_patterns.rs
├── expansion_budget.rs
├── recursion_budget.rs
├── sanitisation_contract.rs
└── validation.rs
```

### 70\. Internationalisation-specific threats

| Threat                           | Required protection               |
| -------------------------------- | --------------------------------- |
| Visually similar characters      | Confusable-character diagnostics  |
| Hidden direction controls        | Context-sensitive detection       |
| Mixed numbering systems          | Strict financial parsing policies |
| Ambiguous separators             | Explicit locale resolution        |
| Malicious translation patterns   | Restricted pattern execution      |
| Excessive text expansion         | Configurable processing budgets   |
| Recursive locale inheritance     | Cycle detection                   |
| Malformed datasets               | Schema and semantic validation    |
| Misleading currency symbols      | Currency identity preservation    |
| Invisible identifier differences | Identifier-specific validation    |
| Historical dataset substitution  | Version and integrity references  |

The crate shall produce relevant diagnostics and validation outcomes.

Actual access-control decisions, cryptographic trust establishment and incident response shall remain within their authoritative security components.

### 71\. Privacy

Language preferences shall be treated as user-controlled configuration.

Internationalisation shall not infer a person's ethnicity, religion, citizenship or political affiliation from their language, writing system or name.

It shall not require external telemetry or remote translation services.

### PART XXX — CONCURRENCY AND RESOURCE EFFICIENCY

### 72\. Performance directory

```text
src/performance/
├── mod.rs
├── resource_profile.rs
├── immutable_snapshot.rs
├── compact_data.rs
├── lazy_resolution.rs
├── bounded_processing.rs
├── streaming.rs
├── batch_formatting.rs
├── allocation_policy.rs
└── diagnostics.rs
```

### 73\. Concurrent execution

Locale contexts and dataset snapshots shall be immutable or safely shared.

A global mutable locale must not control every request in a distributed Vimbai installation.

For example, one server must be capable of formatting a Shona financial report, an Arabic invoice and a Japanese statement concurrently without their locale preferences interfering with each other.

Runtime shall remain responsible for task scheduling and distributed execution.

### 74\. Resource adaptation

| Environment             | Required behaviour                             |
| ----------------------- | ---------------------------------------------- |
| Low-memory phone        | Load only necessary linguistic resources       |
| Offline installation    | Use available local datasets                   |
| Battery-powered device  | Avoid unnecessary background processing        |
| Large enterprise        | Efficient batch formatting                     |
| Distributed system      | Consistent versioned snapshots                 |
| Air-gapped installation | Import verified data through approved channels |
| WebAssembly             | Use compatible providers and bounded memory    |
| Multilingual report     | Resolve only required languages                |

No arbitrary maximum number of languages, locales or translation entries shall be established as a permanent architectural limit.

However, configurable input, recursion, allocation and processing budgets shall protect the system from resource exhaustion.

### PART XXXI — PUBLIC API ARCHITECTURE

### 75\. Proposed public module surface

```rust
#![forbid(unsafe_code)]

pub mod foundation;
pub mod identifiers;
pub mod languages;
pub mod scripts;
pub mod locales;
pub mod negotiation;
pub mod preferences;
pub mod unicode;
pub mod text;
pub mod segmentation;
pub mod directionality;
pub mod collation;
pub mod transliteration;
pub mod orthography;
pub mod grammar;
pub mod numbering;
pub mod formatting;
pub mod parsing;
pub mod messages;
pub mod terminology;
pub mod translations;
pub mod names;
pub mod addresses;
pub mod cultural;
pub mod accessibility;
pub mod reference_data;
pub mod providers;
pub mod extensions;
pub mod resolution;
pub mod versioning;
pub mod historical;
pub mod security;
pub mod validation;
pub mod compatibility;
pub mod performance;
pub mod diagnostics;
pub mod verification;
```

This is a proposed module organisation, not existing compilable source.

The final `lib.rs` shall expose only approved public interfaces. Internal implementation details shall remain private where appropriate.

### 76\. Dependency-neutral formatting contract

The following illustrates how the crate could preserve the current R1 dependency boundary:

```rust
pub struct DecimalPresentation<'a> {
    pub canonical_decimal: &'a str,
    pub minimum_fraction_digits: Option<u32>,
    pub maximum_fraction_digits: Option<u32>,
}

pub struct MonetaryPresentation<'a> {
    pub amount: DecimalPresentation<'a>,
    pub currency_code: &'a str,
    pub currency_display_name: Option<&'a str>,
    pub currency_symbol: Option<&'a str>,
}

pub struct LocaleContext<'a> {
    pub locale: &'a str,
    pub dataset_version: &'a str,
}
```

These proposed inputs represent presentation contracts.

The authoritative Money and Currency components shall supply validated values through the appropriate composition layer.

Internationalisation shall not introduce a competing Money type.

### 77\. Cargo manifest

```toml
[package]
name = "vimbai_internationalisation"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Shared internationalisation foundations for Vimbai"

[dependencies]
serde = { workspace = true }
```

This is an initial proposed manifest skeleton.

Additional dependencies shall be introduced only after auditing the selected libraries and the existing workspace dependency policy.

### PART XXXII — INTEGRATION WITH EXISTING VIMBAI COMPONENTS

### 78\. Accounting and Ledger Core

The accounting domain shall produce authoritative accounting concepts and financial values.

Internationalisation shall render those concepts and values in the requested language.

A journal entry viewed in Shona, English, Arabic or Japanese must retain the same authoritative financial identity and amounts.

Changing language shall never trigger financial reposting.

### 79\. Reporting and documents

Reporting shall determine report contents, accounting periods and financial calculations.

Documents shall determine document generation, layout and lifecycle.

Internationalisation shall provide localised labels, formatted values, terminology, text direction and message patterns.

Multilingual invoices and statements may be produced without creating separate financial records for each language.

### 80\. Multimodal and OCR+

Multimodal shall own document recognition, extraction and recognition evidence.

Internationalisation shall assist through language metadata, Unicode processing, number parsing, script handling and terminology resolution.

Recognised text remains a candidate until verified through the appropriate application workflow.

### 81\. Integrations and wire adapters

External financial interfaces shall preserve language-neutral canonical values.

Localised numeric strings shall not replace canonical monetary serialization.

A machine-readable amount such as `1234.56` shall remain independent of whether a user sees `1.234,56` or `1,234.56`.

### 82\. Flutter

Flutter shall consume applicable locale preferences, translated interface resources and shared formatting contracts.

Cross-platform conformance tests shall ensure that Android, iOS, Windows, macOS, Linux and Web do not produce materially inconsistent financial representations under equivalent configurations.

### 83\. Capability packs

If the proposed system-wide capability-pack architecture is adopted, Internationalisation shall provide linguistic pack schemas and validation contracts.

The platform capability manager shall own installation, activation, dependency resolution and distribution orchestration.

Internationalisation shall not create another capability-pack manager.

### PART XXXIII — TESTING AND VERIFICATION

### 84\. Complete test structure

```text
tests/
├── conformance/
│   ├── language_tags.rs
│   ├── locale_resolution.rs
│   ├── unicode_normalisation.rs
│   ├── unicode_segmentation.rs
│   ├── bidirectional_text.rs
│   ├── collation.rs
│   ├── numbering_systems.rs
│   └── plural_rules.rs
├── financial_presentation/
│   ├── exact_decimals.rs
│   ├── large_amounts.rs
│   ├── currency_patterns.rs
│   ├── negative_amounts.rs
│   ├── display_precision.rs
│   ├── ambiguous_amounts.rs
│   ├── monetary_roundtrip.rs
│   └── semantic_preservation.rs
├── interoperability/
│   ├── canonical_wire_values.rs
│   ├── flutter_conformance.rs
│   ├── message_catalogues.rs
│   └── dataset_compatibility.rs
├── historical/
│   ├── locale_snapshots.rs
│   ├── terminology_versions.rs
│   └── reproducibility.rs
├── security/
│   ├── confusables.rs
│   ├── bidi_controls.rs
│   ├── malformed_unicode.rs
│   ├── mixed_digits.rs
│   ├── recursive_patterns.rs
│   └── resource_exhaustion.rs
├── concurrency/
│   ├── independent_contexts.rs
│   ├── shared_snapshots.rs
│   └── concurrent_formatting.rs
├── compatibility/
│   ├── legacy_messages.rs
│   ├── legacy_numeric_helpers.rs
│   └── dataset_migrations.rs
├── property/
│   ├── canonicalisation.rs
│   ├── exact_decimal_preservation.rs
│   ├── formatting_parsing.rs
│   └── deterministic_resolution.rs
└── regression/
    ├── currency_fallback.rs
    ├── ambiguous_separators.rs
    ├── ambiguous_dates.rs
    └── locale_isolation.rs
```

### 85\. Financial conformance requirements

| Scenario                       | Required result                 |
| ------------------------------ | ------------------------------- |
| Change interface language      | Financial values unchanged      |
| Change numbering system        | Exact value preserved           |
| Change grouping convention     | Exact value preserved           |
| Change currency display symbol | Currency identity unchanged     |
| Display fewer decimal places   | Authoritative amount unchanged  |
| Parse invalid amount           | Explicit error                  |
| Parse ambiguous amount         | Explicit ambiguity              |
| Change date presentation       | Authoritative date unchanged    |
| Change text direction          | Numeric meaning preserved       |
| Translate a posted journal     | No additional posting           |
| Upgrade locale data            | Historical references preserved |
| Concurrent locale operations   | No cross-request interference   |
| Missing translation            | Explicit fallback               |
| Unknown currency               | No silent precision assumption  |

### 86\. Benchmarks

```text
benches/
├── locale_resolution.rs
├── language_matching.rs
├── unicode_normalisation.rs
├── segmentation.rs
├── collation.rs
├── exact_decimal_formatting.rs
├── monetary_formatting.rs
├── message_formatting.rs
├── dataset_loading.rs
├── batch_reporting.rs
└── concurrent_contexts.rs
```

Performance targets shall be established through measured workloads across supported device classes.

The crate shall not claim universal performance guarantees without benchmark evidence.

### PART XXXIV — DOCUMENTATION AND DATA GOVERNANCE

### 87\. Documentation structure

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── dependency_boundaries.md
│   ├── locale_resolution.md
│   ├── linguistic_data.md
│   └── integration_model.md
├── languages/
│   ├── adding_languages.md
│   ├── indigenous_languages.md
│   ├── language_identifiers.md
│   └── coverage_levels.md
├── locales/
│   ├── adding_locales.md
│   ├── custom_locales.md
│   ├── inheritance.md
│   └── fallback.md
├── financial/
│   ├── exact_amount_presentation.md
│   ├── currency_symbols.md
│   ├── financial_terminology.md
│   └── parsing_safety.md
├── translations/
│   ├── contribution.md
│   ├── specialist_review.md
│   ├── catalogue_management.md
│   └── translation_quality.md
├── integration/
│   ├── accounting.md
│   ├── reporting.md
│   ├── documents.md
│   ├── flutter.md
│   ├── multimodal.md
│   └── external_systems.md
├── security/
│   ├── unicode_security.md
│   ├── text_ambiguity.md
│   └── resource_protection.md
└── operations/
    ├── dataset_updates.md
    ├── historical_versions.md
    ├── offline_installations.md
    └── troubleshooting.md
```

Each implemented directory and significant source file shall document its purpose, invariants, ownership, inputs, outputs, errors and applicable verification requirements.

### PART XXXV — MANDATORY ARCHITECTURAL INVARIANTS

### 88\. Financial invariants

| ID       | Requirement                                                              |
| -------- | ------------------------------------------------------------------------ |
| I18N-001 | Never duplicate Ledger Core                                              |
| I18N-002 | Never implement financial posting                                        |
| I18N-003 | Never introduce competing Money arithmetic                               |
| I18N-004 | Never change financial meaning through translation                       |
| I18N-005 | Never change authoritative amounts through formatting                    |
| I18N-006 | Never silently convert currencies                                        |
| I18N-007 | Never infer currency identity from a symbol alone                        |
| I18N-008 | Never assume universal two-decimal precision                             |
| I18N-009 | Never convert exact financial amounts to floating point for localisation |
| I18N-010 | Never convert invalid financial input into zero                          |
| I18N-011 | Never silently resolve ambiguous financial input                         |
| I18N-012 | Never alter financial posting order                                      |
| I18N-013 | Preserve canonical wire representation                                   |
| I18N-014 | Preserve financial classification identity                               |
| I18N-015 | Preserve original financial evidence                                     |

### 89\. Language and locale invariants

| ID       | Requirement                                        |
| -------- | -------------------------------------------------- |
| I18N-016 | Separate language from jurisdiction                |
| I18N-017 | Separate language from currency                    |
| I18N-018 | Separate locale from identity                      |
| I18N-019 | Separate display calendar from accounting period   |
| I18N-020 | Support extensible language identifiers            |
| I18N-021 | Support extensible writing systems                 |
| I18N-022 | Support custom locale definitions                  |
| I18N-023 | Preserve original text                             |
| I18N-024 | Make fallback traceable                            |
| I18N-025 | Preserve language-independent semantic identifiers |
| I18N-026 | Support multilingual content                       |
| I18N-027 | Avoid mandatory English-language operation         |
| I18N-028 | Distinguish translation from transliteration       |
| I18N-029 | Declare actual language coverage                   |
| I18N-030 | Preserve user-controlled preferences               |

### 90\. Security and resilience invariants

| ID       | Requirement                                         |
| -------- | --------------------------------------------------- |
| I18N-031 | Use safe Rust                                       |
| I18N-032 | Validate external datasets                          |
| I18N-033 | Detect cyclic inheritance                           |
| I18N-034 | Detect applicable Unicode security risks            |
| I18N-035 | Prevent arbitrary message-pattern execution         |
| I18N-036 | Bound resource consumption                          |
| I18N-037 | Support offline operation                           |
| I18N-038 | Preserve deterministic resolution                   |
| I18N-039 | Isolate concurrent locale contexts                  |
| I18N-040 | Preserve immutable dataset snapshots                |
| I18N-041 | Never require mandatory external AI                 |
| I18N-042 | Never require mandatory telemetry                   |
| I18N-043 | Never infer sensitive personal traits from language |
| I18N-044 | Preserve dataset provenance                         |
| I18N-045 | Report unavailable historical versions              |

### 91\. Architectural and maintainability invariants

| ID       | Requirement                                    |
| -------- | ---------------------------------------------- |
| I18N-046 | Respect existing dependency rules              |
| I18N-047 | Never duplicate Currency                       |
| I18N-048 | Never duplicate Calendar                       |
| I18N-049 | Never duplicate Jurisdiction                   |
| I18N-050 | Never duplicate Units                          |
| I18N-051 | Never duplicate Identity                       |
| I18N-052 | Never duplicate Documents                      |
| I18N-053 | Never duplicate Runtime                        |
| I18N-054 | Never duplicate platform synchronisation       |
| I18N-055 | Never duplicate capability-pack distribution   |
| I18N-056 | Reuse mature verified libraries                |
| I18N-057 | Preserve existing consumer compatibility       |
| I18N-058 | Avoid hardcoded worldwide language inventories |
| I18N-059 | Support versioned reference data               |
| I18N-060 | Support independently verified conformance     |
| I18N-061 | Preserve historical reproducibility            |
| I18N-062 | Support constrained devices                    |
| I18N-063 | Support native and applicable browser targets  |
| I18N-064 | Document all implemented responsibilities      |
| I18N-065 | Avoid empty placeholder implementations        |
| I18N-066 | Require evidence for readiness claims          |

### PART XXXVI — IMPLEMENTATION ROADMAP

### 92\. Ordered engineering programme

| Stage | Required implementation                              |
| ----- | ---------------------------------------------------- |
| 1     | Complete applicable repository governance inspection |
| 2     | Audit existing localisation consumers                |
| 3     | Audit Flutter formatting and translation resources   |
| 4     | Audit gateway language negotiation                   |
| 5     | Audit existing report and document formatting        |
| 6     | Reconcile Currency design                            |
| 7     | Reconcile Calendar design                            |
| 8     | Reconcile Jurisdiction design                        |
| 9     | Reconcile Units design                               |
| 10    | Reconcile Standards and Classification designs       |
| 11    | Verify common-family dependency rules                |
| 12    | Evaluate internationalisation dependencies           |
| 13    | Establish crate manifest                             |
| 14    | Register workspace member                            |
| 15    | Establish foundation types                           |
| 16    | Implement stable error contracts                     |
| 17    | Implement language identifiers                       |
| 18    | Implement script identifiers                         |
| 19    | Implement locale identifiers                         |
| 20    | Implement canonicalisation                           |
| 21    | Implement language registry contracts                |
| 22    | Implement locale profiles                            |
| 23    | Implement locale inheritance                         |
| 24    | Implement locale negotiation                         |
| 25    | Implement preference resolution                      |
| 26    | Integrate Unicode processing                         |
| 27    | Implement segmentation interfaces                    |
| 28    | Implement directionality interfaces                  |
| 29    | Implement collation interfaces                       |
| 30    | Implement transliteration interfaces                 |
| 31    | Implement grammar infrastructure                     |
| 32    | Implement pluralisation                              |
| 33    | Implement numbering systems                          |
| 34    | Implement exact decimal formatting                   |
| 35    | Implement monetary presentation                      |
| 36    | Implement strict numeric parsing                     |
| 37    | Implement ambiguity detection                        |
| 38    | Implement temporal presentation                      |
| 39    | Implement measurement presentation                   |
| 40    | Implement message descriptors                        |
| 41    | Implement message formatting                         |
| 42    | Implement terminology infrastructure                 |
| 43    | Implement translation catalogue contracts            |
| 44    | Implement name presentation                          |
| 45    | Implement address presentation                       |
| 46    | Implement cultural preferences                       |
| 47    | Implement linguistic accessibility primitives        |
| 48    | Implement dataset manifests                          |
| 49    | Implement reference-data validation                  |
| 50    | Implement provider interfaces                        |
| 51    | Implement custom locale extensions                   |
| 52    | Implement historical dataset resolution              |
| 53    | Implement Unicode security diagnostics               |
| 54    | Implement resource budgets                           |
| 55    | Implement immutable concurrent contexts              |
| 56    | Establish XTASK data-generation integration          |
| 57    | Migrate existing English message consumers           |
| 58    | Reconcile existing numeric presentation helpers      |
| 59    | Integrate Accounting                                 |
| 60    | Integrate Reporting                                  |
| 61    | Integrate Documents                                  |
| 62    | Integrate Multimodal                                 |
| 63    | Integrate external interfaces                        |
| 64    | Integrate Flutter                                    |
| 65    | Execute Unicode conformance tests                    |
| 66    | Execute financial presentation tests                 |
| 67    | Execute property-based tests                         |
| 68    | Execute security and malformed-input tests           |
| 69    | Execute concurrency tests                            |
| 70    | Execute native and browser compatibility tests       |
| 71    | Execute constrained-device benchmarks                |
| 72    | Verify historical reproducibility                    |
| 73    | Complete implementation documentation                |
| 74    | Complete independent architectural review            |
| 75    | Assess formal readiness                              |

### PART XXXVII — D4 READINESS REQUIREMENTS

### 93\. Proposed acceptance checklist

Proposed Internationalisation design acceptance gates

### 0 / 40

### 0%

Repository governance fully reconciled

Existing localisation consumers audited

Common dependency boundaries approved

Currency responsibilities reconciled

Calendar responsibilities reconciled

Jurisdiction responsibilities reconciled

Units responsibilities reconciled

Public API contracts established

Safe Rust requirements satisfied

Language identifiers specified

Locale negotiation specified

Unicode conformance specified

Writing-system support specified

Exact decimal presentation specified

Monetary precision boundaries specified

Financial parsing ambiguity addressed

Temporal presentation boundaries established

Grammar and pluralisation specified

Message formatting specified

Terminology governance established

Translation review procedures established

Custom locale extension specified

Reference-data provenance established

Dataset versioning established

Historical reproducibility specified

Offline operation specified

Unicode security threat model established

Concurrent locale isolation specified

Resource adaptation specified

Flutter integration reconciled

Reporting and Documents integration reconciled

Multimodal integration reconciled

Canonical wire compatibility established

Existing consumer migration planned

Conformance tests specified

Financial preservation tests specified

Security tests specified

Performance verification specified

Independent architectural review completed

Formal D4 criteria satisfied

Reset checklist

This is a proposed acceptance instrument, not an independently measured readiness assessment.

### PART XXXVIII — WORLDWIDE OPERATIONAL IMPACT

### 94\. Practical capabilities enabled

| User or organisation       | Potential benefit                                |
| -------------------------- | ------------------------------------------------ |
| Rural trader               | Financial operations in a familiar language      |
| Household                  | Locally understandable financial information     |
| Informal business          | Accessible financial terminology                 |
| International business     | Multilingual invoices and reports                |
| Government                 | Applicable official-language reporting           |
| Multinational organisation | Consistent multilingual financial records        |
| International institution  | Multiple languages within one organisation       |
| Migrating user             | Safer interpretation of foreign-language records |
| Indigenous community       | Extensible language support                      |
| Offline installation       | Linguistic functionality without internet access |
| Visually impaired user     | Language-aware accessible financial information  |

The crate shall make these capabilities possible through shared infrastructure. Actual availability depends on reviewed translations, applicable datasets and verified consumer implementations.

### 95\. Adding a country without rewriting Vimbai

Jurisdiction definitions

Currency definitions

Language and locale data

Calendar definitions

Accounting policies

Regulatory policies

Measurement conventions

Industry capabilities

### Existing authoritative common foundations

Internationalisation participates alongside Currency, Calendar, Jurisdiction, Units and Standards

### Existing domains and application services

### One authoritative Ledger Core

Financial correctness independent of language and culture

### PART XXXIX — REPOSITORY INSPECTION STATUS

### 96\. Actual verification performed

| Inspection                             | Status                     |
| -------------------------------------- | -------------------------- |
| Repository access                      | Successful                 |
| Source commit                          | Pinned                     |
| Complete common directory inventory    | Retrieved                  |
| Internationalisation directory absence | Verified                   |
| Existing common Cargo manifest         | Fully inspected            |
| Existing lib.rs                        | Fully inspected            |
| Existing numbers.rs                    | Fully inspected            |
| Existing normal.rs                     | Fully inspected            |
| Existing currency implementation       | Relevant source inspected  |
| Existing date implementation           | Relevant source inspected  |
| Calendar design                        | Opening sections inspected |
| Jurisdiction design                    | Opening sections inspected |
| Units design                           | Opening sections inspected |
| Dependency rules                       | Fully inspected            |
| Unicode CLDR specification             | Consulted                  |
| Complete consumer audit                | Pending                    |
| Complete sibling design reconciliation | Pending                    |
| Dependency library selection           | Pending                    |
| Compilation and testing                | Not executed               |
| Repository modifications               | None                       |
| Formal D4 certification                | Not established            |

### 97\. Design decisions and limitations

I have confirmed that `common/internationalisation/` does not exist in the inspected repository.

The proposed structure is grounded in the actual common implementation and the existing architectural boundaries. However, I have not completed a full inspection of every Flutter localisation consumer, gateway component, report formatter or specialist design document.

The proposed language coverage scale, module hierarchy, provider contracts and public types are new architectural recommendations.

Before implementation, the remaining consumer audit and dependency reconciliation must be completed to prevent duplication.

No files or pull requests have been created, and no implementation has been claimed.

### PART XL — PERMANENT ARCHITECTURAL PRINCIPLE

### 98\. Final architecture

### The world's languages and cultures

Extensible linguistic and regional data

### Vimbai Internationalisation

Universal linguistic and cultural foundation

Individuals

Households

Communities

Businesses

Governments

International institutions

### The same authoritative financial architecture

Unchanged monetary values, accounting semantics, security and ledger integrity

The Internationalisation crate shall enable Vimbai to communicate in the user's language, accommodate their cultural conventions and present financial information in a familiar form without compromising correctness.

Adding another language, dialect, writing system, numbering system or locale should ordinarily mean extending verified linguistic data rather than rewriting Vimbai.

One Internationalisation foundation. Every supported language. Every supported culture. One authoritative financial engine. No duplication of financial authority.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md#L15). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: A search-view text equivalence is not identity equality; preserve original sequences and logical order separately. See [I2](ACCEPTANCE-148.md#i2) (proposed NotRun).

File-specific proposed acceptance (NotRun): I2: compare precomposed and decomposed synthetic accented label records; search equivalence may hold while the source byte strings and record IDs remain distinct.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev148: Internationalisation file-level readiness

The mapped tree now has 546 colocated Rust companions. No source, manifest, dataset or workflow changed. [Acceptance cases](ACCEPTANCE-148.md) remain NotRun.

---

## Reconciled requirements

This design has a second half: [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md). Read both before implementing. This file governs scope, file paths and module layout; the second half adds requirements, interfaces and acceptance cases. A binding ADR outranks both. Where the two halves disagree and no ADR settles it, record the conflict and stop.


---

## How the two halves fit together

Compared on 2026-12-26. This section settles where this design and [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md) differ. Read it
first: where it speaks, it governs both. The rules shared by all sixteen specialists are in
[COMMON-DESIGN.md](../COMMON-DESIGN.md), under "Rules for the sixteen specialists".

### Where each requirement goes

This design's file layout stands. The other half names some files that are not in it. Each such requirement (FC) goes to the files on the
right, under `src/`, and is not a file to create. The first file listed holds the function; the others hold the types and checks it uses.

| Requirement | Named in the other half as | Belongs to |
| --- | --- | --- |
| FC-239 | `compatibility/versions.rs` | `versioning/compatibility.rs`, `historical/resolution.rs`, `historical/unavailable_version.rs` |
| FC-241 | `currency/presentation.rs` | `formatting/monetary/currency_symbols.rs`, `formatting/monetary/currency_codes.rs`, `formatting/monetary/precision_display.rs` |
| FC-243 | `dates/presentation.rs` | `formatting/temporal/date_patterns.rs`, `formatting/temporal/date_fields.rs` |
| FC-244 | `locale/identity.rs` | `locales/identifier.rs`, `locales/inheritance/fallback.rs`, `locales/inheritance/cycle_detection.rs` |
| FC-247 | `numbers/formatting.rs` | `formatting/numbers/decimals.rs`, `formatting/numbers/grouping.rs` |
| FC-249 | `numbers/parsing.rs` | `parsing/numbers/decimals.rs`, `parsing/ambiguity.rs`, `parsing/validation/full_consumption.rs` |
| FC-250 | `text/direction.rs` | `directionality/isolation.rs`, `directionality/validation.rs`, `security/bidi_controls.rs` |
| FC-251 | `text/messages.rs` | `messages/resolution.rs`, `messages/validation/argument_types.rs`, `messages/validation/missing_arguments.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Dependencies | None beyond Common. Section 76 passes plain values in, so Currency and Calendar are not needed as crates |
| Rounding for display | It never changes the amount, and the result says that digits were dropped |
| Missing specifications | The `terminology/` folder and all the tests had none. [One page](src/terminology/mod.rs.md) and [another](tests/suite.rs.md) now cover the 73 files |
| Tests in folders | Cargo would not run them as laid out. `tests/suite.rs` is added to do so |

### Still open

- The Unicode and CLDR version and library are not chosen. Until then the crate holds Vimbai's own table of four languages and four regions,
  with the separators and group sizes their speakers use, and no CLDR file.

### As built, 2026-12-28

The crate `vimbai_internationalisation` exists with `foundation`, `locales`, `negotiation`, `formatting/numbers`, `formatting/monetary`,
`parsing/numbers`, `messages` and `providers`. Every page of the crate says what was built and where it is tested, where its subject lives, or why
it was not built. `tests/suite.rs` runs the test files, as this design decided.

| Case | Test |
| --- | --- |
| I0, showing an amount never changes it | `a_number_rounded_for_show_is_marked_shortened_and_left_as_it_was` in `tests/financial_presentation/display_precision.rs`; the crate takes and gives only exact text |
| I1, a supported language asked for wins; a fallback is traced; with none named nothing is chosen | `tests/conformance/locale_resolution.rs`; a fallback loop is refused in `src/locales/registry.rs` |
| I3, 123456789012345678901.550001 in two languages; `1,234` without a language; anything left over | `tests/financial_presentation/large_amounts.rs` and `ambiguous_amounts.rs` |
| I4, a missing amount stops a message; a translation must keep every place | `tests/interoperability/message_catalogues.rs` |

- The first user is the app in French, Portuguese and Spanish. A person chooses the language on the page "Language"; until they do, the phone's own
  language is used when it is held, and English otherwise. The home page and every service a Book offers are in each language, and a word a language
  does not have is shown in English, never blank. Amounts are written from exact text with every digit, the way the chosen language writes them.
- The app's table of languages, `apps/flutter/lib/core/locale/held_locales.g.dart`, and the amounts it is tested against,
  `apps/flutter/test/core/locale/expected_amounts.json`, are written by this crate (`providers/snapshot.rs`), so the app and the engine write an
  amount the same way.
- Not built: I2 (text normalisation) and I5 (older editions held side by side) wait for the Unicode choice and a second edition. Dates, plurals,
  names, addresses, scripts other than Latin, right-to-left text, sorting and look-alike letters wait for a first user or for that choice.
