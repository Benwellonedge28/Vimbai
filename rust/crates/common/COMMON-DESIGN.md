**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### Vimbai Common — Master Architecture and Design

Target document: `rust/crates/common/COMMON-DESIGN.md`

The Common crate shall constitute Vimbai's authoritative shared foundation, providing reusable, deterministic, portable and independently verifiable primitives across the entire system.

It shall support Vimbai's financial, accounting, operational and institutional capabilities without absorbing responsibilities belonging to Ledger Core, Ledger Services, Calculations, Platform, Domains, Application, Adapters or Runtime.

The design shall expand the existing Common structure, preserve legitimate functionality and reconcile the responsibilities of all 16 existing specialist Common designs.

### 1\. Repository evidence and baseline

The design is based on the repository at commit:

`ed207525a2c1f32eebb9f021ac54d264f00c1562`

[Common repository directory](https://github.com/Benwellonedge28/Vimbai/tree/ed207525a2c1f32eebb9f021ac54d264f00c1562/rust/crates/common)

The repository inspection confirms that Common is an existing Rust crate, named `vimbai_common`, with the following direct dependencies:

* `serde`

* `serde_json`

* `bigdecimal`

The crate already declares `#![forbid(unsafe_code)]`.

### 1.1 Existing structure

```text
rust/crates/common/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
├── tests/
│   └── secret.rs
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
├── internationalisation/
│   └── INTERNATIONALISATION-DESIGN.md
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
└── valuation/
    └── VALUATION-DESIGN.md
```

The 16 specialist directories contain design documents, not independently implemented Rust crates at this baseline.

### 1.2 Existing responsibilities and required reconciliation

| Existing file     | Observed responsibility                                                                        | Required design correction                                                                    |
| ----------------- | ---------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| lib.rs            | Public exports, rounding, variance classification, JSON identifiers, signing-secret resolution | Separate foundational primitives from compatibility and deployment concerns                   |
| money.rs          | BigDecimal-backed Money                                                                        | Strengthen exact input, arithmetic and conversion contracts                                   |
| numbers.rs        | Floating-point rounding and formatting                                                         | Consolidate numerical helpers and isolate legacy behaviour                                    |
| ids.rs            | Clock-and-counter UUID-shaped identifiers                                                      | Establish collision-resistant distributed identity contracts                                  |
| clock.rs          | Floating-point epoch timestamps                                                                | Introduce exact temporal representations and explicit clock failures                          |
| dates.rs          | Calendar arithmetic                                                                            | Reconcile with Calendar and strengthen date validation                                        |
| currencies.rs     | Shared currency functionality                                                                  | Reconcile with the Currency design                                                            |
| iso_currencies.rs | Currency reference definitions                                                                 | Establish one versioned currency vocabulary                                                   |
| document_money.rs | Currency and exchange-rate extraction                                                          | Separate strict typed values from document payload interpretation                             |
| fx.rs             | Exchange differences and translation                                                           | Preserve existing ADR-authorised shared functionality while separating policy from arithmetic |
| hash.rs           | Handwritten SHA-256                                                                            | Establish one reviewed hashing primitive                                                      |
| ledger.rs         | Party balance replay                                                                           | Retain generic accumulation without assuming ledger authority                                 |
| normal.rs         | Normal distribution and Black–Scholes                                                          | Reconcile Statistics, Valuation and Financial Mathematics ownership                           |

### 1.3 Additional findings from the repository reading

The existing source exposes several important design concerns:

* `Money::from_json` accepts null as zero and converts JSON numbers through floating-point representation.

* `service_id()` constructs UUID-shaped values using a system clock and process-local counter. It does not establish cryptographically random UUID generation or distributed uniqueness.

* `moment()` returns floating-point seconds and substitutes zero when the system clock reports a time before the epoch.

* `day_of()` checks that the day is between 1 and 31, but its visible validation does not establish that the day exists in the specified month.

* `replayed_balances()` substitutes zero for malformed amounts and permits empty party identifiers.

* `sha256_hex()` copies the input into a new buffer before processing it.

* `normal.rs` combines statistical functions, option-pricing models and a JSON payload helper.

* Both `lib.rs` and `numbers.rs` contain legacy floating-point rounding helpers.

* `lib.rs` resolves deployment signing secrets directly from environment variables.

These observations shall inform the design. They are not a claim that every affected production execution path has been audited.

### 2\. Architectural mission

Common shall provide the smallest complete set of shared foundations required for consistent operation throughout Vimbai.

Its architecture shall satisfy:

| Property            | Requirement                                                                 |
| ------------------- | --------------------------------------------------------------------------- |
| Correctness         | Mathematically and semantically valid primitives                            |
| Determinism         | Reproducible results from identical explicit inputs                         |
| Precision           | No silent monetary precision loss                                           |
| Portability         | Consistent behaviour across supported architectures                         |
| Scalability         | No arbitrary business-volume or monetary-value limits                       |
| Security            | Safe Rust, validated inputs and reviewed dependencies                       |
| Privacy             | No unnecessary collection or disclosure of user information                 |
| Offline operation   | No mandatory network dependencies                                           |
| Independence        | No dependency on financial or operational domain crates                     |
| Extensibility       | New currencies, units and standards without rewriting unrelated foundations |
| Compatibility       | Versioned, explicitly governed representations                              |
| Verifiability       | Independent conformance and mathematical verification                       |
| Maintainability     | One authoritative implementation for each shared responsibility             |
| Resource efficiency | Explicit resource budgets and bounded working memory where practical        |

Common shall support everything from an offline personal Book on a mobile device to large distributed institutional deployments.

### 3\. Authority and non-duplication

Common is a foundation, not a financial transaction engine.

| Responsibility                                | Authoritative owner          |
| --------------------------------------------- | ---------------------------- |
| Exact Money representation                    | Root Common                  |
| Generic decimal arithmetic                    | Root Common                  |
| Generic identifiers                           | Root Common                  |
| Generic sequence and version types            | Root Common                  |
| Hashing and digest primitives                 | Root Common                  |
| Currency definitions                          | Common Currency              |
| Measurement definitions                       | Common Units                 |
| Calendar conventions                          | Common Calendar              |
| Statistical methods                           | Common Statistics            |
| Financial mathematical methods                | Common Financial Mathematics |
| Financial instrument vocabulary               | Common Financial Instruments |
| Journal invariants                            | Ledger Core                  |
| Journal commitment structure                  | Ledger Core                  |
| Journal posting and reversal validity         | Ledger Core                  |
| Ledger projections and verification services  | Ledger Services              |
| Accounting recognition and measurement policy | Accounting                   |
| Business-specific calculation orchestration   | Calculations and Application |
| Database transaction atomicity                | Database                     |
| Identity verification and authentication      | Identity                     |
| Access permissions                            | Access Control               |
| Protective security decisions                 | Security                     |
| Distributed conflict resolution               | Offline Sync                 |
| Runtime concurrency and scheduling            | Runtime                      |
| Business operation coordination               | Application                  |

Common shall not create a second journal engine, account registry, transaction coordinator, authentication engine, financial reporting engine or persistence layer.

### 3.1 Architectural dependency direction

Root Common

Money · Numbers · Identifiers · Time · Hashes · Validation

16 specialist Common components

Shared financial, mathematical, economic and reference foundations

Kernel

Calculations

Platform

Domains

Application · Adapters · Runtime · Executables

Conceptual supply of shared foundations. Actual imports must comply with accepted ADRs and the verified dependency graph.

The root Common crate shall not import its consumers.

The specialist Common designs shall not automatically become independent Cargo packages. Their package boundaries must first be reconciled with ADR-003 and the existing R1 dependency rule.

No cyclic dependency shall be introduced.

### 4\. Proposed expanded master directory structure

The following is the target architecture. Existing source files shall be preserved as compatibility facades during an approved migration where necessary.

```text
rust/crates/common/
├── COMMON-DESIGN.md
├── Cargo.toml
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── types.rs
│   │   ├── invariants.rs
│   │   ├── semantics.rs
│   │   └── capabilities.rs
│   │
│   ├── errors/
│   │   ├── mod.rs
│   │   ├── arithmetic.rs
│   │   ├── validation.rs
│   │   ├── conversion.rs
│   │   ├── representation.rs
│   │   ├── temporal.rs
│   │   ├── resource.rs
│   │   └── compatibility.rs
│   │
│   ├── primitives/
│   │   ├── mod.rs
│   │   ├── identifiers/
│   │   │   ├── mod.rs
│   │   │   ├── representation.rs
│   │   │   ├── parsing.rs
│   │   │   ├── generation.rs
│   │   │   ├── namespace.rs
│   │   │   └── validation.rs
│   │   ├── versions/
│   │   │   ├── mod.rs
│   │   │   ├── representation.rs
│   │   │   ├── comparison.rs
│   │   │   └── progression.rs
│   │   ├── sequences/
│   │   │   ├── mod.rs
│   │   │   ├── representation.rs
│   │   │   ├── progression.rs
│   │   │   └── exhaustion.rs
│   │   ├── ranges/
│   │   │   ├── mod.rs
│   │   │   ├── bounds.rs
│   │   │   └── intervals.rs
│   │   └── values/
│   │       ├── mod.rs
│   │       ├── typed_value.rs
│   │       ├── comparison.rs
│   │       └── presence.rs
│   │
│   ├── numeric/
│   │   ├── mod.rs
│   │   ├── decimal/
│   │   │   ├── mod.rs
│   │   │   ├── representation.rs
│   │   │   ├── parsing.rs
│   │   │   ├── canonical.rs
│   │   │   ├── arithmetic.rs
│   │   │   └── comparison.rs
│   │   ├── integer/
│   │   │   ├── mod.rs
│   │   │   ├── checked.rs
│   │   │   └── conversion.rs
│   │   ├── precision/
│   │   │   ├── mod.rs
│   │   │   ├── scale.rs
│   │   │   ├── context.rs
│   │   │   ├── exactness.rs
│   │   │   └── representability.rs
│   │   ├── rounding/
│   │   │   ├── mod.rs
│   │   │   ├── modes.rs
│   │   │   ├── quantization.rs
│   │   │   └── residual.rs
│   │   ├── fractions/
│   │   │   ├── mod.rs
│   │   │   ├── ratio.rs
│   │   │   ├── percentage.rs
│   │   │   └── rational.rs
│   │   └── approximation/
│   │       ├── mod.rs
│   │       ├── tolerance.rs
│   │       ├── error_bounds.rs
│   │       └── finite.rs
│   │
│   ├── monetary/
│   │   ├── mod.rs
│   │   ├── representation/
│   │   │   ├── mod.rs
│   │   │   ├── amount.rs
│   │   │   ├── currency_amount.rs
│   │   │   └── signed_amount.rs
│   │   ├── arithmetic/
│   │   │   ├── mod.rs
│   │   │   ├── addition.rs
│   │   │   ├── subtraction.rs
│   │   │   ├── multiplication.rs
│   │   │   ├── division.rs
│   │   │   └── comparison.rs
│   │   ├── allocation/
│   │   │   ├── mod.rs
│   │   │   ├── proportional.rs
│   │   │   ├── weighted.rs
│   │   │   ├── remainder.rs
│   │   │   └── reconciliation.rs
│   │   ├── conversion/
│   │   │   ├── mod.rs
│   │   │   ├── exact.rs
│   │   │   ├── quantized.rs
│   │   │   └── loss_detection.rs
│   │   └── validation/
│   │       ├── mod.rs
│   │       ├── amount.rs
│   │       ├── scale.rs
│   │       └── currency_compatibility.rs
│   │
│   ├── accumulation/
│   │   ├── mod.rs
│   │   ├── sum.rs
│   │   ├── signed_movement.rs
│   │   ├── keyed.rs
│   │   ├── ordered.rs
│   │   ├── incremental.rs
│   │   └── merge.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── instant.rs
│   │   ├── duration.rs
│   │   ├── civil_date.rs
│   │   ├── offset.rs
│   │   ├── interval.rs
│   │   ├── parsing.rs
│   │   └── clocks/
│   │       ├── mod.rs
│   │       ├── contract.rs
│   │       ├── system.rs
│   │       └── supplied.rs
│   │
│   ├── cryptography/
│   │   ├── mod.rs
│   │   ├── digest/
│   │   │   ├── mod.rs
│   │   │   ├── representation.rs
│   │   │   ├── algorithm.rs
│   │   │   └── validation.rs
│   │   └── hashing/
│   │       ├── mod.rs
│   │       ├── sha256.rs
│   │       ├── streaming.rs
│   │       └── verification.rs
│   │
│   ├── encoding/
│   │   ├── mod.rs
│   │   ├── canonical/
│   │   │   ├── mod.rs
│   │   │   ├── decimal.rs
│   │   │   ├── integer.rs
│   │   │   ├── text.rs
│   │   │   └── ordering.rs
│   │   ├── binary/
│   │   │   ├── mod.rs
│   │   │   ├── hexadecimal.rs
│   │   │   └── base64.rs
│   │   └── structured/
│   │       ├── mod.rs
│   │       ├── presence.rs
│   │       ├── extraction.rs
│   │       └── validation.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── presence.rs
│   │   ├── text.rs
│   │   ├── numeric.rs
│   │   ├── range.rs
│   │   └── resource_budget.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_decimal.rs
│   │   ├── legacy_float.rs
│   │   ├── legacy_rounding.rs
│   │   ├── legacy_timestamp.rs
│   │   ├── legacy_identifier.rs
│   │   ├── legacy_payload.rs
│   │   └── deprecated_exports.rs
│   │
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
│
├── actuarial/
├── calendar/
├── classification/
├── commodities/
├── contracts/
├── currency/
├── economic_events/
├── financial_instruments/
├── financial_math/
├── internationalisation/
├── jurisdiction/
├── market_data/
├── standards/
├── statistics/
├── units/
├── valuation/
│
├── tests/
│   ├── secret.rs
│   ├── conformance/
│   ├── monetary/
│   ├── arithmetic/
│   ├── precision/
│   ├── allocation/
│   ├── identifiers/
│   ├── temporal/
│   ├── cryptography/
│   ├── encoding/
│   ├── determinism/
│   ├── compatibility/
│   ├── concurrency/
│   ├── properties/
│   └── resource_limits/
│
├── benches/
│   ├── monetary.rs
│   ├── allocation.rs
│   ├── accumulation.rs
│   ├── hashing.rs
│   ├── encoding.rs
│   └── identifiers.rs
│
└── test_vectors/
    ├── monetary/
    ├── arithmetic/
    ├── temporal/
    ├── cryptographic/
    └── compatibility/
```

These directories describe responsibilities, not a requirement to create empty modules. Files shall be introduced only when they contain substantive, independently testable functionality.

### 5\. Foundation architecture

### 5.1 `foundation/`

This module shall establish the fundamental contracts shared across Common.

| File            | Responsibility                                                |
| --------------- | ------------------------------------------------------------- |
| types.rs        | Foundational type relationships and shared representations    |
| invariants.rs   | Universal representation invariants                           |
| semantics.rs    | Exactness, ordering, equivalence and representation semantics |
| capabilities.rs | Supported numerical and representation capabilities           |

Foundation shall not contain financial recognition policies, Book configuration, user permissions or business-specific validation.

### 5.2 Foundational invariants

Every authoritative shared value shall have a defined representation, validity contract, comparison semantics, serialization contract and failure behaviour.

Common shall distinguish between:

* Missing and explicitly zero values.

* Invalid and unsupported values.

* Exact and approximate results.

* Unknown and empty values.

* Identical representations and mathematically equivalent representations.

* Wall-clock time and monotonic elapsed time.

* Identifier equality and proof of identity.

* Mathematical validity and business authorisation.

No shared primitive shall silently manufacture a valid value from invalid input.

### 6\. Monetary architecture

### 6.1 Single monetary authority

The existing `Money(BigDecimal)` representation shall remain the foundation of Vimbai's authoritative monetary arithmetic.

Common shall not introduce a competing Money type backed by floating-point numbers, fixed-width integers or a universally fixed decimal scale.

Currency-aware wrappers may contain the authoritative Money value together with currency identity, but shall not implement independent monetary arithmetic.

### 6.2 Monetary precision

Vimbai shall distinguish the following precision boundaries.

| Boundary                       | Required behaviour                                               |
| ------------------------------ | ---------------------------------------------------------------- |
| Internal monetary arithmetic   | Arbitrary precision subject to available computational resources |
| Exact addition and subtraction | No rounding                                                      |
| Exact multiplication           | No implicit rounding                                             |
| Non-terminating division       | Explicit precision and rounding context                          |
| Journal boundary               | Existing six-decimal representability contract                   |
| Authoritative wire boundary    | Exact decimal strings under the applicable contract              |
| Currency denomination          | Currency-specific metadata                                       |
| Accounting measurement         | Explicit accounting policy                                       |
| Financial reporting            | Configurable presentation precision                              |
| Historical compatibility       | Versioned original representation                                |

The six-decimal journal boundary shall not impose a six-decimal limit on internal calculations.

For example:

Illustrative monetary precision boundaries

Internal calculated value

### 1234.56789123456789

Explicitly quantized journal value

### 1234.567891

Example two-decimal presentation

### 1,234.57

Quantization requires an explicit approved policy. An unrepresentable journal amount must otherwise be rejected.

The original calculated value, the quantized result and any residual shall remain distinguishable where required by the consuming component.

### 6.3 Monetary operations

The monetary architecture shall support exact operations for addition, subtraction, multiplication, comparison, sign inversion, absolute value, summation and allocation.

Division shall require a defined numerical context when an exact terminating decimal result cannot be produced.

Common shall provide explicit operations for:

| Operation      | Guarantee                               |
| -------------- | --------------------------------------- |
| Addition       | Exact result                            |
| Subtraction    | Exact result                            |
| Multiplication | Exact result where representable        |
| Division       | Exact or explicitly rounded result      |
| Comparison     | No floating-point conversion            |
| Quantization   | Explicit target scale and rounding mode |
| Allocation     | Conservation of the original total      |
| Conversion     | Explicit precision-loss detection       |
| Serialization  | Lossless decimal representation         |

### 6.4 Monetary parsing

Authoritative parsing shall distinguish strict current representations from legacy inputs.

| Input                                        | Authoritative treatment                                          |
| -------------------------------------------- | ---------------------------------------------------------------- |
| Valid decimal string                         | Accept                                                           |
| Valid exact integer                          | Accept through lossless conversion                               |
| Missing value                                | Return missing-value result                                      |
| Null                                         | Return explicit absence or validation error                      |
| Malformed string                             | Reject                                                           |
| NaN                                          | Reject                                                           |
| Infinity                                     | Reject                                                           |
| Binary floating-point amount                 | Reject at authoritative boundaries                               |
| Unsupported exponent or resource requirement | Return explicit error                                            |
| Negative amount                              | Represent accurately; consuming policy determines permissibility |

Legacy JSON numeric inputs shall be handled only through an explicitly identified compatibility contract.

Common shall never imply that converting an already-rounded binary floating-point number into a decimal recovers its original exact value.

### 6.5 Rounding architecture

Common shall supply numerical rounding mechanisms without deciding when financial rounding is legally or economically appropriate.

Supported modes shall include half-even, half-up, half-down, toward zero, away from zero, toward positive infinity and toward negative infinity.

Accounting, Taxation, Currency and other authorised consumers shall determine the applicable policy.

No universal two-decimal rounding rule shall be imposed.

### 6.6 Allocation architecture

Allocation shall preserve the original monetary total.

\\sum_{i=1}^{n} a_i = T

Where is the original amount and represents each allocated amount.

The allocation engine shall support equal allocation, weighted allocation, proportional allocation, signed allocation and deterministic residual distribution.

### Illustrative exact allocation

Total amount

Recipients

3

Recipient 1

33.34

Recipient 2

33.33

Recipient 3

33.33

Allocated total

### 100.00

Unallocated residual

0.00

This demonstration uses integer cents and equal weights. The production contract shall use arbitrary-precision arithmetic and configurable allocation policies.

Allocation ordering shall be explicit and deterministic. Input iteration order, thread completion order and unordered map traversal shall not accidentally determine who receives a residual.

Common shall not determine entitlement, ownership shares, tax allocation policies or accounting treatment.

### 7\. Numerical architecture

### 7.1 `numeric/decimal/`

This module shall provide shared exact decimal mechanisms used by Money and other exact numerical types.

It shall define parsing, canonical representation, arithmetic, comparison, normalization and checked conversion.

There shall be one authoritative decimal foundation rather than separate decimal implementations for every specialist component.

### 7.2 `numeric/integer/`

Integer operations shall be checked wherever overflow or truncation could affect authoritative results.

The module shall support exact conversions, checked progression, sign validation and representability checks.

An integer received as `12.5` shall not silently become `12`.

### 7.3 `numeric/precision/`

Precision contexts shall distinguish:

| Concept               | Meaning                                             |
| --------------------- | --------------------------------------------------- |
| Scale                 | Decimal positions                                   |
| Significant precision | Meaningful digits                                   |
| Exactness             | Whether a result preserves its mathematical value   |
| Tolerance             | Permitted numerical approximation                   |
| Representability      | Whether a value fits a specified representation     |
| Resource budget       | Computational resources authorised for an operation |

Resource limits shall not be confused with business-value limits.

### 7.4 `numeric/fractions/`

The module shall provide exact ratio, rational and percentage representations.

A percentage of 5% and a decimal ratio of 0.05 shall have explicit conversion semantics.

Zero denominators, undefined ratios and invalid conversions shall return errors rather than fabricated numerical results.

### 7.5 Approximate numerical calculations

Not every mathematical problem has an exact finite decimal solution.

Common shall permit explicitly approximate numerical methods for statistical distributions, transcendental functions and financial modelling where mathematically necessary.

Approximate results shall carry sufficient information about their precision, convergence, tolerance and method to allow the consumer to determine suitability.

Approximate calculations shall not silently become authoritative monetary amounts.

### 8\. Identifier architecture

### 8.1 Existing identifier reconciliation

The existing `service_id()` implementation uses system time and a process-local atomic counter to produce UUID-shaped strings.

The target design shall preserve the ability to generate identifiers offline while establishing stronger guarantees across processes, devices and distributed deployments.

### 8.2 Identifier requirements

Identifiers shall be opaque, stable, serializable, validated and independent of database-generated sequential keys.

The architecture shall support the following concepts:

| Identifier category    | Purpose                                           |
| ---------------------- | ------------------------------------------------- |
| Random identifier      | Independent entity identity                       |
| Namespaced identifier  | Deterministic identity within a defined namespace |
| Operation identifier   | Stable identity of a requested operation          |
| Correlation identifier | Cross-component diagnostic correlation            |
| Reference identifier   | Typed reference to another entity                 |
| Content digest         | Identity derived from canonical content           |

These concepts shall remain distinct.

A content digest is not automatically an operation identifier. An identifier is not evidence that the holder is authorised to access the identified entity.

### 8.3 Generation guarantees

Identifier generation shall use reviewed generation mechanisms and appropriate operating-system entropy when randomness is required.

The architecture shall not rely solely on wall-clock uniqueness, process-local counters, device names or predictable arithmetic.

Deterministic identifier generation shall require an explicit namespace and canonical input.

Common shall provide the generation mechanism; Database shall enforce relevant uniqueness constraints, and consuming components shall determine entity-specific identity policies.

### 9\. Version and sequence architecture

### 9.1 Versions

Common shall provide exact, validated version representations with explicit comparison and progression operations.

Version values shall not pass through floating-point representations.

A version shall not be incremented through unchecked arithmetic.

### 9.2 Sequences

Sequence representations shall support checked advancement, equality, ordering and exhaustion detection.

Common shall not allocate authoritative journal sequence numbers or coordinate distributed sequence ownership.

| Responsibility                  | Owner                                      |
| ------------------------------- | ------------------------------------------ |
| Sequence representation         | Common                                     |
| Checked sequence arithmetic     | Common                                     |
| Journal sequence validity       | Ledger Core                                |
| Atomic sequence persistence     | Database                                   |
| Replication sequence management | Offline Sync                               |
| Distributed execution ordering  | Runtime and relevant authorised components |

A timestamp shall not be substituted for a guaranteed monotonic sequence.

### 9.3 Typed shared values

Common shall provide foundational typed values suitable for consumers such as ABAC.

These may include exact numbers, Money, strings, Boolean values, dates, timestamps, identifiers and explicit absence.

Comparisons between incompatible types shall return a defined incompatibility result.

Common shall not decide whether an ABAC rule permits or denies an operation.

### 10\. Temporal architecture

### 10.1 Time representations

Common shall distinguish civil dates, absolute instants, durations, UTC offsets and temporal intervals.

The representation shall avoid floating-point timestamps for authoritative ordering or financial evidence.

### 10.2 Clock contracts

The clock interface shall permit supplied time values for deterministic execution and testing.

A system-clock implementation may provide actual time when required, but clock failure shall remain distinguishable from a valid epoch timestamp.

| Temporal concept                   | Responsibility                       |
| ---------------------------------- | ------------------------------------ |
| Instant representation             | Root Common                          |
| Duration arithmetic                | Root Common                          |
| Basic civil-date validation        | Root Common                          |
| Business-day conventions           | Common Calendar                      |
| Holiday calendars                  | Common Calendar                      |
| Financial day-count conventions    | Common Calendar                      |
| Accounting period management       | Accounting                           |
| Period posting restrictions        | Ledger Core and Database enforcement |
| Job scheduling                     | Runtime                              |
| Historical exchange-rate selection | Accounting and Banking               |

### 10.3 Date validation

The target date contract shall validate actual calendar dates, including leap years and month-specific day counts.

Invalid dates such as 31 February shall be rejected.

Date arithmetic shall use checked operations and shall not silently overflow.

### 10.4 Deterministic temporal processing

Financial calculations requiring an effective date, valuation date or reporting date shall receive that date explicitly.

Common shall not infer the applicable financial date from the machine clock.

### 11\. Cryptographic foundation

### 11.1 Hashing authority

Common shall establish one reviewed implementation boundary for shared cryptographic hashing.

The existing handwritten SHA-256 implementation and the hashing implementation used by Ledger Core shall be reconciled without changing historical digest values.

The selected implementation shall satisfy dependency review, Safe Rust requirements, published test vectors and cross-platform verification.

### 11.2 Streaming hashing

The target hashing architecture shall support incremental processing so that large inputs do not require an additional full-sized copy in memory.

It shall support digest creation, incremental updates, finalization, representation validation and independent verification.

### 11.3 Digest representation

A digest shall carry or be interpreted under an explicit algorithm identifier and representation version.

Hexadecimal and other supported encodings shall have defined canonical forms.

### 11.4 Ledger separation

Ledger Core

Defines the financial commitment schema, canonical field selection, predecessor relationship and verification rules.

Common

Supplies canonical primitive encoding and the reviewed digest operation.

Digest result

Returned to Ledger Core for interpretation under its commitment contract.

Common shall not define the journal genesis commitment, journal hash-chain structure, financial commitment schema or ledger reversal semantics.

### 11.5 Excluded security responsibilities

Authentication protocols, password policy, signing-key lifecycle, token issuance, key rotation, access decisions, encrypted storage and incident response shall remain outside root Common.

The existing deployment signing-secret resolution helpers shall be reconciled into the appropriate Runtime and Identity configuration boundary, preserving consistent behaviour during migration.

### 12\. Encoding and canonical representation

### 12.1 Canonical primitives

Common shall provide deterministic representations for exact decimals, integers, identifiers, digests, timestamps and other approved foundational values.

Mathematically equivalent decimal values shall have defined canonical equality behaviour.

For example, `1.0`, `1.00` and `1.000` may represent the same numerical value, while a particular historical commitment may require preservation of its original serialized representation.

Common shall distinguish canonical numerical representation from historical byte preservation.

### 12.2 Structured input handling

Shared extraction helpers shall distinguish absent fields, null values, incorrect types and malformed content.

The existing `payload_text()` helper shall be treated as a compatibility mechanism wherever its empty-string default would conceal invalid authoritative data.

### 12.3 Wire separation

Common shall supply foundational serialization primitives.

The Wire adapter shall own public transport schemas, endpoint payloads, protocol versioning and transport-specific validation.

Common shall not become an HTTP request-processing library.

### 13\. Generic accumulation architecture

### 13.1 Existing balance replay reconciliation

The existing `ledger.rs` provides shared party-balance replay used to avoid duplicated accumulation logic.

Its generic mathematical functionality shall be preserved while removing assumptions that belong to financial domains.

The target accumulation module shall accept validated keys and signed movements.

It shall not require hardcoded JSON field names such as `transaction_type`, `debtor_id` or `creditor_id`.

### 13.2 Required guarantees

Accumulation shall provide exact summation, deterministic output ordering, incremental processing, explicit invalid-input errors and mathematically valid merging of partial results.

For a sequence of validated movements:

B_k = B_0+\\sum_{i=1}^{k}m_i

Common supplies the arithmetic. The consumer establishes what constitutes a valid movement.

### 13.3 Ownership separation

| Responsibility                           | Owner                           |
| ---------------------------------------- | ------------------------------- |
| Generic signed accumulation              | Common                          |
| Debtor movement semantics                | Receivables                     |
| Creditor movement semantics              | Payables                        |
| Account debit and credit invariants      | Ledger Core                     |
| Authoritative ledger replay verification | Ledger Core and Ledger Services |
| Persistent balance projections           | Ledger Services and Database    |
| Business transaction coordination        | Application                     |

Common shall not independently determine whether an invoice, payment, adjustment or credit note constitutes a valid financial transaction.

### 14\. Error and validation architecture

Common shall expose structured errors rather than requiring consumers to interpret arbitrary error-message strings.

### 14.1 Error categories

| Category               | Examples                                   |
| ---------------------- | ------------------------------------------ |
| Invalid representation | Malformed decimal or identifier            |
| Missing value          | Required input absent                      |
| Incompatible value     | Currency or type mismatch                  |
| Arithmetic failure     | Division by zero                           |
| Precision failure      | Unrepresentable exact result               |
| Resource exhaustion    | Insufficient approved computational budget |
| Temporal failure       | Invalid date or unavailable clock          |
| Unsupported capability | Unknown representation version             |
| Compatibility failure  | Unsupported historical format              |

Error messages shall not expose secrets, unnecessary financial values or sensitive identifiers.

Machine-readable error categories shall remain separate from user-facing translated messages.

### 14.2 Validation responsibilities

Common validates foundational representations.

Accounting validates accounting treatment. Security validates protective conditions. Access Control validates permissions. Ledger Core validates financial invariants. Database validates persistence constraints.

Common validation shall never substitute for any of these authorities.

### Part II — Specialist Common architecture

### 15\. Existing specialist master designs

All 16 existing specialist designs shall remain under Common and shall be reconciled against this master architecture.

Their detailed directory structures and specialised requirements shall remain governed by their own master design documents.

This document establishes their boundaries rather than duplicating their full contents.

### 16\. Currency

Existing document: `currency/CURRENCY-DESIGN.md`

Currency shall own currency identifiers, monetary denominations, minor-unit definitions, currency lifecycle metadata, historical currencies, redenomination metadata and versioned currency reference information.

It shall support worldwide currencies and extensible non-ISO currency definitions where authorised.

The existing `currencies.rs` and `iso_currencies.rs` shall be reconciled with this specialist design.

Currency shall not introduce another Money representation or independently select the official exchange rate used for a financial posting.

### Ownership boundaries

| Currency owns                       | External owner                                |
| ----------------------------------- | --------------------------------------------- |
| Currency definitions                | Currency                                      |
| Exact monetary arithmetic           | Root Common                                   |
| Market exchange-rate observations   | Market Data                                   |
| Approved Book exchange-rate records | Banking                                       |
| Exchange-difference recognition     | Accounting                                    |
| Currency presentation               | Internationalisation and consuming interfaces |

The accepted exchange-difference architecture in ADR-012 shall be preserved.

Existing `fx.rs` functionality shall remain available through compatible interfaces until any approved responsibility relocation has been completed.

### 17\. Units

Existing document: `units/UNITS-DESIGN.md`

Units shall own measurement dimensions, unit identifiers, conversion factors, compound units, quantity representations and dimensional compatibility.

It shall support scientific, commercial, industrial, agricultural and customary measurement systems.

Units shall not own inventory quantities, production consumption, transportation operations or commodity prices.

The authoritative numerical foundation shall come from Common rather than an independent quantity arithmetic implementation.

### 18\. Calendar

Existing document: `calendar/CALENDAR-DESIGN.md`

Calendar shall own calendar systems, business-day conventions, holidays, date-adjustment conventions, recurrence descriptions and financial day-count conventions.

The existing `dates.rs` functionality shall be reconciled with Calendar.

Basic validated date and duration representations shall remain foundational.

Calendar shall not own accounting period closure, payroll execution, automation scheduling or financial recognition dates.

### 19\. Jurisdiction

Existing document: `jurisdiction/JURISDICTION-DESIGN.md`

Jurisdiction shall own jurisdiction identifiers, geographical and legal hierarchies, effective-dated reference definitions and relationships between jurisdictions.

It shall not independently enforce tax laws, compliance obligations or legal eligibility.

Taxation and Compliance shall interpret applicable jurisdictional rules using their authoritative policies.

Jurisdiction definitions shall be extensible without introducing country-specific branches throughout unrelated Common modules.

### 20\. Classification

Existing document: `classification/CLASSIFICATION-DESIGN.md`

Classification shall own shared classification identifiers, hierarchies, versioned classification schemes, crosswalks and reference mappings.

It shall support international, national, organisational and user-defined classifications.

It shall not decide the accounting classification of a transaction or independently determine an entity's regulatory status.

### 21\. Standards

Existing document: `standards/STANDARDS-DESIGN.md`

Standards shall own shared standards identifiers, editions, effective dates, references, applicability metadata and relationships between standards.

The architecture shall support IFRS, IFRS for SMEs, IPSAS, national accounting frameworks and other approved standards.

Standards shall not become a competing accounting engine.

Accounting shall own recognition and measurement policy. Compliance shall own compliance evaluation. Calculations shall own applicable computational implementations.

### 22\. Commodities

Existing document: `commodities/COMMODITIES-DESIGN.md`

Commodities shall own shared commodity identifiers, grades, specifications, quality characteristics, measurement references and classification metadata.

It shall support physical commodities, agricultural products, energy products, metals and other approved commodity categories.

Commodity prices belong to Market Data as observations. Commodity inventory belongs to Inventory. Trading operations belong to the relevant business domains.

### 23\. Contracts

Existing document: `contracts/CONTRACTS-DESIGN.md`

Contracts shall own shared contractual primitives, obligation descriptions, contractual terms, rights, effective dates, settlement descriptions and contractual reference structures.

It shall not execute contractual workflows, administer legal disputes, recognise revenue or create journal entries.

Financial instrument-specific contractual semantics shall be coordinated with Financial Instruments.

### 24\. Economic Events

Existing document: `economic_events/ECONOMIC-EVENTS-DESIGN.md`

Economic Events shall own reusable economic event vocabulary and shared event descriptions.

It shall distinguish economic occurrences from accounting recognition, operational commands and technical system events.

| Event concept              | Owner                  |
| -------------------------- | ---------------------- |
| Economic event vocabulary  | Common Economic Events |
| Technical event delivery   | Platform Events        |
| Financial recognition      | Accounting             |
| Financial recording        | Ledger Core            |
| Cross-domain reaction      | Application            |
| Event execution scheduling | Runtime                |

Common Economic Events shall not implement an event broker, message queue or distributed event-processing runtime.

### 25\. Financial Instruments

Existing document: `financial_instruments/FINANCIAL-INSTRUMENTS.md`

Financial Instruments shall own reusable instrument definitions, instrument classifications, contractual characteristics, cash-flow descriptions and instrument reference structures.

It shall support equity, debt, derivatives, loans, deposits and other recognised financial instruments.

It shall not administer investment portfolios, originate banking transactions, determine accounting recognition or duplicate financial pricing models.

This specialist design already exists and must be included in the reconciliation sequence.

### 26\. Financial Mathematics

Existing document: `financial_math/FINANCIAL-MATH-DESIGN.md`

Financial Mathematics shall own approved reusable financial mathematical methods, including discounting, compounding, annuity mathematics, interest-rate transformations, cash-flow mathematics and related numerical methods.

It shall consume the exact arithmetic foundation provided by root Common.

It shall not duplicate the complete business-specific calculation workflows under `calculations/`.

Where an existing Calculations package already provides a reusable algorithm, reconciliation shall identify one authoritative implementation and preserve compatible access to it.

### 27\. Statistics

Existing document: `statistics/STATISTICS-DESIGN.md`

Statistics shall own shared statistical methods, probability distributions, estimation, sampling, correlation, covariance and numerical statistical foundations.

The standard normal distribution functionality currently found in `normal.rs` shall be reconciled with Statistics.

Statistics shall not own financial risk policies, financial forecasting workflows, actuarial assumptions or business performance interpretation.

### 28\. Market Data

Existing document: `market_data/MARKET-DATA-DESIGN.md`

Market Data shall own shared representations of market observations, observation timestamps, provenance, quote conventions, data quality and historical observation references.

It shall support exchange rates, commodity prices, interest rates, securities prices, indices and other approved market observations.

Market Data shall not independently fetch external information, maintain network connections or select an official accounting exchange rate.

External acquisition belongs to Integrations. Approved financial use belongs to the relevant authorised domain.

### 29\. Valuation

Existing document: `valuation/VALUATION-DESIGN.md`

Valuation shall own reusable valuation concepts, valuation inputs, valuation methods and valuation-result representations.

It shall consume Financial Mathematics, Statistics, Market Data and Financial Instruments through approved dependency boundaries.

The Black–Scholes functionality currently found in `normal.rs` shall be reconciled with Valuation and the existing calculation engines.

There shall be one authoritative implementation of each approved pricing method.

Valuation shall not determine an organisation's accounting measurement policy, administer assets or post valuation adjustments.

### 30\. Actuarial

Existing document: `actuarial/ACTUARIAL-DESIGN.md`

Actuarial shall own reusable actuarial mathematical foundations, survival models, mortality representations, life contingencies, actuarial present values and shared actuarial assumptions.

It shall consume approved statistical and financial mathematical methods rather than reproduce them.

Insurance and Pensions shall own product-specific obligations, policy administration, pension arrangements and actuarial business workflows.

Accounting shall own the financial recognition of actuarially measured obligations.

### 31\. Internationalisation

Existing document: `internationalisation/INTERNATIONALISATION-DESIGN.md`

Internationalisation shall own shared locale identifiers, language references, formatting conventions, numbering systems and locale-specific representation metadata.

It shall support international use without changing authoritative stored values.

For example, the following representations may display the same exact numerical amount:

| Locale convention | Presentation |
| ----------------- | ------------ |
| English           | 1,234.56     |
| German            | 1.234,56     |
| French            | 1 234,56     |

The underlying authoritative value remains `1234.56`.

Internationalisation shall not own application screens, translation services, user preferences or financial recognition policies.

### Part III — Integration and dependency architecture

### 32\. Specialist dependency relationships

The following is the proposed conceptual dependency order for specialist designs.

It is not yet an approved Cargo dependency graph.

| Specialist            | Potential shared prerequisites                                        |
| --------------------- | --------------------------------------------------------------------- |
| Currency              | Root Common                                                           |
| Units                 | Root Common                                                           |
| Calendar              | Root Common                                                           |
| Jurisdiction          | Root Common                                                           |
| Internationalisation  | Root Common, Currency, Calendar                                       |
| Classification        | Root Common                                                           |
| Standards             | Root Common, Jurisdiction                                             |
| Commodities           | Units, Classification                                                 |
| Contracts             | Calendar, Currency, Jurisdiction                                      |
| Economic Events       | Classification, Contracts, Currency, Units                            |
| Financial Instruments | Contracts, Currency, Classification                                   |
| Financial Mathematics | Root Common, Calendar                                                 |
| Statistics            | Root Common                                                           |
| Market Data           | Currency, Units, Financial Instruments, Calendar                      |
| Valuation             | Financial Mathematics, Statistics, Market Data, Financial Instruments |
| Actuarial             | Statistics, Financial Mathematics, Calendar                           |

Every proposed dependency shall be justified by an actual reusable contract.

A specialist component shall not import another component merely because their subject areas are related.

### 32.1 ADR reconciliation

ADR-003 and the existing dependency enforcement rules shall remain authoritative.

Before specialist components become independent packages, the architecture must resolve:

* Whether independent packages provide a measurable architectural benefit.

* Whether specialist components should instead remain modules within `vimbai_common`.

* Which dependencies require an approved amendment to R1.

* How nested Common packages will be classified by `xtask`.

* How dependency cycles will be prevented.

No accepted architectural decision shall be silently overridden by this master design.

### 33\. Ledger Core integration

Ledger Core shall consume Common's exact monetary arithmetic, identifier representations, digest primitives and other approved foundations.

Ledger Core shall remain the sole authority for universal ledger invariants.

| Ledger guarantee | Common contribution                 | Authoritative enforcement             |
| ---------------- | ----------------------------------- | ------------------------------------- |
| Atomicity        | Validated foundational values       | Database and transaction coordination |
| Consistency      | Exact arithmetic                    | Ledger Core                           |
| Isolation        | Thread-safe shared primitives       | Database and Runtime                  |
| Durability       | Stable representations              | Database                              |
| Immutability     | Immutable value semantics           | Ledger Core and Database              |
| Determinism      | Canonical arithmetic and encoding   | Ledger Core and consumers             |
| Idempotency      | Operation identifier representation | Application and Database              |
| Traceability     | Identifiers, timestamps and digests | Ledger Core and Audit                 |
| Recoverability   | Reproducible primitive operations   | Database and Runtime                  |

Common shall contribute to these guarantees without claiming to enforce the entire ledger lifecycle.

### 34\. Accounting integration

Accounting shall consume Common primitives to perform exact recognition, measurement, classification and posting preparation.

Common shall support calculations over arbitrary valid reporting intervals.

It shall not require a financial period to be closed before an amount can be calculated.

The accounting architecture shall remain responsible for immediate end-to-end processing and continuously available financial statements.

### 35\. Database integration

Database shall persist Common values without losing precision, identity or representation semantics.

Database adapters shall demonstrate equivalent behaviour across supported backends.

Common shall not import database drivers, create database schemas, open transactions, acquire database locks or implement persistence recovery.

Database shall own those responsibilities.

### 36\. Security and identity integration

Identity and Security shall consume reviewed foundational identifiers, digest primitives, exact typed values and temporal representations.

Common shall not accept caller-supplied values as proof of authentication, authorisation or identity.

A valid representation does not establish that the represented claim is trustworthy.

### 37\. Runtime integration

Runtime shall provide execution contexts, scheduling, resource admission, cancellation, concurrency management and distributed execution.

Common operations shall accept explicit resource or precision contexts where needed.

Common shall not introduce its own background worker pool, distributed scheduler or asynchronous execution framework.

### Part IV — Production engineering requirements

### 38\. Concurrency architecture

Common shall support safe concurrent use across threads and execution contexts.

Authoritative value types should be immutable where practical. Shared reference data should be immutable or explicitly versioned.

The architecture shall avoid hidden mutable global state that changes financial calculation results.

Parallel accumulation shall produce the same exact result as sequential accumulation where the operation is mathematically associative and the representation preserves exactness.

Approximate operations shall define their permitted reproducibility tolerances.

Common shall not implement distributed locks or database isolation protocols.

### 39\. Scalability architecture

Common shall support workloads ranging from a single offline device to distributed financial infrastructure.

| Concern                 | Required approach                                      |
| ----------------------- | ------------------------------------------------------ |
| Monetary magnitude      | Arbitrary-precision representation                     |
| Large collections       | Iterator-based and incremental processing              |
| Hashing large inputs    | Streaming processing                                   |
| Large accumulations     | Efficient keyed aggregation                            |
| Large allocations       | Explicit memory and computation budgets                |
| Reference datasets      | Versioned and efficiently accessible representations   |
| Concurrent calculations | Safe independent execution                             |
| Device constraints      | Resource-aware operation                               |
| Distributed consistency | Canonical representations and deterministic arithmetic |

The existing vector-search balance replay shall be evaluated for replacement by efficient keyed accumulation that preserves deterministic output ordering.

No arbitrary limit on the number of customers, suppliers, accounts, currencies, transactions or organisations shall be introduced in Common.

Physical resource exhaustion shall nevertheless be handled explicitly and safely.

### 40\. Resource management

Arbitrary precision does not mean infinite memory or computational capacity.

The architecture shall distinguish business scalability from operational resource protection.

Common shall support explicit budgets for numerical input size, allocation work, temporary memory, parsing depth and numerical iteration where relevant.

These budgets shall be supplied or governed by the consuming execution environment rather than concealed as arbitrary financial restrictions.

Mathematical constants, cryptographic algorithm constants and calendar invariants are legitimate fixed definitions. They shall not be confused with hardcoded business limits.

### 41\. Offline-first and sovereignty

Common shall remain fully usable without internet access, remote authentication, external calculation services or managed infrastructure.

All authoritative primitive operations shall be executable locally.

Specialist reference datasets shall support versioned offline availability.

The same valid input and applicable reference-data version shall produce equivalent authoritative results regardless of deployment location.

### 42\. Resilience and failure isolation

Common shall fail explicitly when an operation cannot produce a valid result.

| Failure                | Required response                      |
| ---------------------- | -------------------------------------- |
| Invalid amount         | Structured validation error            |
| Division by zero       | Arithmetic error                       |
| Precision loss         | Explicit conversion or precision error |
| Sequence exhaustion    | Checked failure                        |
| Invalid date           | Temporal validation error              |
| Missing clock value    | Explicit clock failure                 |
| Unsupported encoding   | Representation error                   |
| Resource exhaustion    | Resource-budget failure                |
| Invalid reference data | Validation failure                     |

Common shall not retry failed financial transactions, recover database state or restart distributed services.

Those responsibilities remain with the appropriate execution and persistence components.

### 43\. Compatibility and migration

Existing public Common interfaces shall not be removed indiscriminately.

The migration shall preserve valid consumers while establishing stricter authoritative interfaces.

### 43.1 Existing file reconciliation plan

| Existing file     | Target disposition                                                        |
| ----------------- | ------------------------------------------------------------------------- |
| lib.rs            | Stable public facade; remove misplaced policy gradually                   |
| money.rs          | Preserve authoritative Money API and delegate expanded internals          |
| numbers.rs        | Delegate exact operations; isolate legacy floating-point helpers          |
| ids.rs            | Preserve compatible identity interface with reviewed generation           |
| clock.rs          | Introduce exact temporal contracts and compatibility conversion           |
| dates.rs          | Delegate basic dates and specialist calendar functionality                |
| currencies.rs     | Reconcile with Currency authority                                         |
| iso_currencies.rs | Preserve one currency reference implementation                            |
| document_money.rs | Retain shared validation; relocate document-specific interpretation       |
| fx.rs             | Preserve ADR-012 functionality; reconcile arithmetic and policy ownership |
| hash.rs           | Delegate to reviewed shared digest implementation                         |
| ledger.rs         | Compatibility facade over generic accumulation                            |
| normal.rs         | Reconcile Statistics and Valuation; preserve compatible exports           |
| tests/secret.rs   | Preserve relevant regression coverage until secret resolution is migrated |

### 43.2 Historical representations

Historical monetary values, identifiers, timestamps and financial commitments shall not be rewritten simply to conform to a newer representation.

Compatibility mechanisms shall identify the historical representation version and preserve the information required for verification.

Legacy rounding and float-formatting behaviour shall be isolated from current authoritative processing.

Existing references to Python parity shall be reconciled with the accepted repository language policy. Independent verification shall use approved Rust-based test mechanisms and published mathematical vectors.

### 44\. Cargo and dependency governance

The existing `vimbai_common` package identity shall be preserved.

Current dependencies shall be reviewed before introducing additional dependencies.

A proposed dependency shall be evaluated for correctness, licensing, maintenance, security, portability, Safe Rust compatibility, resource consumption and offline build reproducibility.

Common shall not acquire dependencies on database engines, HTTP frameworks, business domains, ledger services, runtime executors or external provider SDKs.

No dependency shall be added solely to create a directory structure or satisfy an unused abstraction.

### Part V — Verification and acceptance

### 45\. Testing architecture

Common shall establish a comprehensive verification architecture.

| Test category       | Required coverage                                            |
| ------------------- | ------------------------------------------------------------ |
| Arithmetic          | Exact operations, signs, zero and large magnitudes           |
| Precision           | Scale, representability and explicit rounding                |
| Allocation          | Conservation, deterministic residuals and weighted results   |
| Parsing             | Malformed values, missing values and invalid representations |
| Identifiers         | Validity, generation behaviour and concurrency               |
| Temporal            | Leap years, invalid dates, offsets and overflow              |
| Cryptography        | Published vectors and streaming equivalence                  |
| Encoding            | Canonical representation and round-trip equality             |
| Compatibility       | Historical representations and preserved public interfaces   |
| Properties          | Mathematical invariants over generated inputs                |
| Concurrency         | Independent and parallel operation                           |
| Resource protection | Oversized inputs and computational exhaustion                |
| Cross-platform      | Equivalent authoritative results                             |
| Integration         | Consistent consumer interpretation                           |

### 45.1 Monetary conformance

The following invariants shall be independently tested.

a+b=b+a(a+b)+c=a+(b+c)a-a=0a+0=a\\operatorname{parse}(\\operatorname{serialize}(a))=a

These properties apply to the defined exact operations, not to operations that explicitly quantize intermediate results.

### 45.2 Required regression cases

| Case                                                 | Expected outcome                             |
| ---------------------------------------------------- | -------------------------------------------- |
| 9007199254740993                                     | Preserve exact integer value                 |
| 0.1 + 0.2                                            | Exact decimal 0.3                            |
| 1 / 3                                                | Explicit non-terminating division context    |
| Null amount                                          | Not silently converted to zero               |
| Invalid party identifier                             | Explicit rejection                           |
| 2026-02-31                                           | Invalid date                                 |
| 2024-02-29                                           | Valid leap-year date                         |
| Fractional sequence                                  | Rejection                                    |
| Exhausted sequence                                   | Checked failure                              |
| Cross-currency addition                              | Reject unless explicitly converted           |
| Journal amount with excess nonzero fractional digits | Reject unless authorised quantization occurs |
| Historical digest verification                       | Preserve historical commitment semantics     |
| Streaming SHA-256                                    | Match equivalent complete-input digest       |

### 46\. Independent verification

Common's correctness shall not depend exclusively on tests that reproduce the same implementation logic.

Independent verification shall use published cryptographic vectors, independently derived mathematical expectations, reference datasets, algebraic properties, cross-platform comparisons and independently reviewed numerical test cases.

A passing unit test shall not by itself establish production readiness.

### 47\. Performance verification

Benchmarks shall measure monetary arithmetic, parsing, serialization, allocation, accumulation, identifier generation and hashing.

Performance verification shall cover constrained mobile devices as well as server-class environments.

Benchmarks shall report input sizes, execution conditions, memory usage and observed performance.

Performance improvements shall not weaken exactness, validation or determinism.

### 48\. Reconciliation register alignment

The master Common design shall address the previously identified reconciliation references as follows.

| Reference | Design resolution                                          |
| --------- | ---------------------------------------------------------- |
| OVL-058   | Separate Common and Calculations responsibilities          |
| OVL-069   | Isolate historical numerical compatibility                 |
| OVL-082   | Establish exact monetary foundations                       |
| OVL-088   | Establish one reviewed hashing boundary                    |
| OVL-093   | Separate generic accumulation from ledger authority        |
| OVL-144   | Supply exact typed comparison primitives                   |
| OVL-145   | Reconcile cryptographic primitives and encodings           |
| OVL-155   | Govern nested Common package classification                |
| OVL-171   | Provide approved shared typed values for access control    |
| OVL-174   | Require resolved dependency graph verification             |
| OVL-184   | Preserve exact monetary scale and wire contracts           |
| OVL-204   | Enforce accepted language and verification policies        |
| OVL-205   | Preserve modular architectural boundaries                  |
| OVL-213   | Isolate historical floating-point commitment compatibility |
| OVL-245   | Provide exact cash arithmetic foundations                  |
| OVL-255   | Eliminate lossy authoritative asset-value comparisons      |
| OVL-265   | Establish exact sequence and version representations       |

These references are carried forward from the earlier reconciliation discussion. Their final mapping must be checked against the canonical master reconciliation file before repository approval.

### 49\. Implementation sequencing

Implementation shall be separately authorised after design reconciliation.

| Phase | Scope                                                      |
| ----- | ---------------------------------------------------------- |
| 1     | Approve root Common master design                          |
| 2     | Reconcile all 16 specialist master designs                 |
| 3     | Resolve specialist module and package boundaries           |
| 4     | Verify existing public interfaces and consumers            |
| 5     | Establish exact numerical and validation contracts         |
| 6     | Strengthen Money and allocation mechanisms                 |
| 7     | Reconcile identifiers, sequences and temporal primitives   |
| 8     | Reconcile hashing and canonical encoding                   |
| 9     | Reconcile accumulation and misplaced responsibilities      |
| 10    | Establish compatibility migration                          |
| 11    | Update consumer components                                 |
| 12    | Execute independent conformance and readiness verification |

No existing valid implementation shall be discarded merely because a new directory structure has been proposed.

### 50\. D4 readiness acceptance

Common shall not be declared D4-ready until the applicable implementation, integration and verification requirements have been satisfied.

### D4 acceptance checklist

0 / 20

Root Common master design approved

All 16 specialist designs reconciled

Accepted ADRs and dependency rules satisfied

One authoritative Money representation

Exact monetary arithmetic and strict parsing

Explicit precision and rounding contexts

Deterministic allocation and accumulation

Validated identifiers, sequences and versions

Exact temporal representations

Reviewed cryptographic implementation

Canonical and compatible encoding

No duplicated Ledger Core responsibilities

No unauthorised upward dependencies

Safe Rust and reviewed dependencies

Offline and cross-platform conformance

Resource-aware scalability

Independent verification completed

Consumer compatibility verified

Workspace and CI verification passed

No placeholder implementations

Design acceptance criteria. Checking an item here does not establish that repository implementation evidence exists.

### 51\. Explicitly prohibited responsibilities

Root Common shall not contain any of the following authoritative systems.

| Prohibited responsibility           | Correct destination        |
| ----------------------------------- | -------------------------- |
| General ledger engine               | Ledger Core                |
| Journal posting workflows           | Accounting and Application |
| Ledger hash-chain policy            | Ledger Core                |
| Ledger verification services        | Ledger Services            |
| Accounting principles               | Accounting                 |
| Financial statement construction    | Accounting and Reporting   |
| Tax recognition and assessment      | Taxation                   |
| Asset lifecycle management          | Assets                     |
| Insurance policy administration     | Insurance                  |
| Pension administration              | Pensions                   |
| Business risk decisions             | Risk                       |
| Budget execution                    | Budgeting                  |
| Authentication                      | Identity                   |
| Authorisation                       | Access Control             |
| Zero-trust policy enforcement       | Security                   |
| Book lifecycle management           | Books                      |
| Organisation membership             | Tenancy                    |
| Database persistence                | Database                   |
| Replication and conflict resolution | Offline Sync               |
| Event delivery                      | Platform Events            |
| Scheduling                          | Runtime                    |
| Network integrations                | Integrations               |
| Cross-domain orchestration          | Application                |

Shared usage alone shall not justify moving a responsibility into Common.

### 52\. Final architectural mandate

The Common crate shall become Vimbai's authoritative, exact, deterministic, secure, extensible and independently verifiable shared foundation.

It shall provide the primitives upon which every financial and operational component can rely, while preserving the independent authority of those components.

It shall establish one coherent foundation for:

* Monetary and numerical correctness.

* Identity and representation consistency.

* Temporal correctness.

* Cryptographic primitives.

* Canonical encoding.

* Generic accumulation.

* Shared financial and economic concepts.

* International interoperability.

* Offline operation.

* Resource-aware scalability.

* Long-term compatibility.

Adding a new financial domain, currency, jurisdiction, standard, financial instrument or specialist capability shall not require rewriting the entire Common architecture.

Common shall remain a foundation upon which Vimbai can expand without accumulating competing implementations of its fundamental concepts.

### Document status and repository verification

| Item                                | Status                    |
| ----------------------------------- | ------------------------- |
| Proposed document                   | COMMON-DESIGN.md          |
| Existing Common directory inventory | Verified at pinned commit |
| Existing specialist designs         | 16 confirmed              |
| New master design                   | Drafted above             |
| Proposed final Common design count  | 17                        |
| Source modifications                | None                      |
| Repository modifications            | None                      |
| Implementation tests executed       | None                      |
| D4 certification                    | Not established           |

Verification limitations: I accessed the repository through the Repository Manager and inspected the manifest, directory inventory and relevant existing source contents. The public GitHub access attempt was unsuccessful. I have not completed a fresh line-by-line reading of every source file or all 16 specialist design documents in this turn.

The expanded directory structure, specialist dependency relationships and proposed responsibility relocations are architectural proposals requiring approval. They are not representations of functionality already implemented.

This master design should be reconciled and approved before rewriting the 16 specialist Common documents or modifying implementation files.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns shared exact quantities and calendar primitives.

# Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

# Invariants

Observed pinned source `rust/crates/common/src/iso_currencies.rs:13` (`pub struct IsoCurrency {`): The existing Common library defines typed currency catalogue metadata separately from business domains.

Revision 46 source observation at 2187ba166dcc (blob 20b75c7e5d886b8e054936f8b787249acbd42aaf): Common holds Money, currencies, FX and calendar modules.
Proposed protected behavior: Use Common semantics without inventing another ledger currency or a fixed two-decimal amount type.

Reconciliation rule: Keep currency identity, metadata edition and scale as reusable primitives distinct from per-domain transactional state; equal names cannot establish exact currency identity.

# Integration

```text
verified scoped authority evidence
   ↓
shared exact quantities and calendar primitives
   ↓
authorized effect and evidence owners
```

# Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

# Determinism

Pin immutable revisions and deterministic decision inputs.

# Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

# Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

# Serialization

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

# Testing

File-specific proposed acceptance (NotRun): Use mock catalogue entries with matching human-readable name but different canonical codes and scale; preserve both identities and exact metadata without creating business records.

Proposed acceptance IDs ML01, ML02, ML03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

## Revision 111: Common primitive coverage and compatibility

Added 140 co-located companions. All 153 paths from the checked Common module trees now have existing source or a companion design. This is not a runtime completion claim. [money.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/money.rs) wraps BigDecimal; the compatibility decoder accepts decimal strings and JSON numbers and maps JSON null to zero. Its legacy division returns zero for a zero divisor and otherwise rounds to scale 34, and its legacy allocation maps negative weights to zero and splits evenly when the effective weight total is zero. Preserve existing behavior at explicit legacy entry points, not as qualified defaults.

Implement shared type and presence distinctions first, then exact encoding and arithmetic, then typed integration and migration. Preserve legacy entry points and prior evidence through [CM111 acceptance](COMMON-PRIMITIVES-ACCEPTANCE-111.md). Keep accounting/business formulas and policy in their owning components.

---

## Reconciled contract: vimbai_common crate architecture

> Merged unchanged from the former design overlay. It describes a design scope rather than one source file. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## vimbai_common crate architecture

D2 candidate. Source root rust/crates/common; pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Authority: shared financial and calculation primitives, not ledger posting, identity issuance, database transactions, fiscal policy approval or deployment key custody. Source directory contract: src/DESIGN.md. Manifest contract: Cargo.toml.md. File contracts remain sole owners of detailed algorithms.

### Public boundary and deployment
Consumers receive validated values, immutable policy snapshots and typed failures. Application composition supplies local clock, entropy, registry and key services; pure calculation never performs hidden I/O. Preserve Safe Rust first-party enforcement; review transitive dependencies separately. Workspace dependency versions and feature flags require actual workspace manifest and lockfile audit. No mandatory central network or country default. Independent deployments maintain their own approved policy snapshots and local unit namespaces. Cross-deployment import validates identity and revision rather than trusting matching strings.

### Implementation sequence
First reconcile Money, dates, hash, IDs and clock contracts with wire schemas and callers. Then catalogue and currency resolution, document valuation, FX and ledger replay. Finally migrate approximate analytics and public exports. Introduce versioned adapters before removing old APIs; never silently change posted values. Record source/target digest, migration result and rollback plan. Test against durable database adapters for financial persistence; this crate does not assert transaction guarantees. No secret logging, no implicit money transfer, no arbitrary business ceilings; explicit bounded execution for untrusted inputs.

### Acceptance
1. Workspace builds on supported targets with approved features.
2. All source modules and manifest mapped to contracts.
3. Every public interface has inventoried consumers and compatibility tests.
4. Historical calculations replay with original revisions after upgrade.
5. Offline operation needs no remote service.
6. Security and resource conformance evidence reviewed before D4/D5.

Outstanding: workspace manifest, nested instructions, actual consumer graph, wire contracts and runtime tests. This consolidation is proposed, not frozen.

---

## Reconciled contract: Common source directory authority

> Merged unchanged from the former design overlay. It describes a design scope rather than one source file. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Common source directory authority

D2 candidate. Pinned repository commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. The inspected lib.rs declares twelve modules: clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers. Each has a corresponding file specification in this directory. lib.rs owns public exports; Cargo.toml.md owns dependency contract. This is a directory integration contract, not a second definition of their APIs.

### Dependency order
Money and dates provide exact values; clock provides observed time evidence; hash and ids provide separate digest and identifier primitives. iso_currencies supplies immutable catalogue data; currencies resolves definitions and quantization; document_money validates document valuation input; fx consumes approved rates and monetary definitions; ledger replays validated scoped events. numbers and normal are approximate analytics only. lib.rs exposes approved interfaces and transitional bridges. No dependency on storage, network or application services; inject snapshots, entropy and clock providers from composition root. Do not introduce reverse dependency from Money to currencies or from dates to fx.

### Integration invariants
All persisted financial values use exact decimal wire contracts, explicit unit and revision. Missing/invalid/zero are distinct. Approximate analytics results cannot directly post. User-provided effective dates are distinct from trusted audit time. IDs are not bearer credentials. Digest is not authentication. Secret resolution moves to deployment key authority; compatibility bridge is restricted and removed only after consumers migrate. Shared error codes are stable and redacted. Pure operations have explicit resource budgets where input size drives work; no global mutable policy. Restore preserves revisions and historical calculations. Offline tests use injected deterministic providers.

### Acceptance
1. All declared modules have source-specific contracts.
2. Dependency graph is acyclic at compile-time and has no storage dependency.
3. Exact/approximate boundary enforced by types and tests.
4. Cross-module currency/date/rate replay is deterministic.
5. Legacy bridges have inventoried consumers and migration gates.
6. Fuzz, property, concurrency and resource tests pass before freeze.

Actual consumer graph, workspace manifest and nested instructions remain unverified. No claim of D4 or freeze.

---

## Reconciled requirements

This design has a second half: [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md). Read both before implementing. This file governs scope, file paths and module layout; the second half adds requirements, interfaces and acceptance cases. A binding ADR outranks both. Where the two halves disagree and no ADR settles it, record the conflict and stop.


---

## How the two halves fit together

Compared on 2026-12-26. This section settles where this design and [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md) differ. Read it
first: where it speaks, it governs both. They agree on one `Money`, exact arithmetic, strict parsing, conserved allocation, ownership of
each responsibility and the six-place journal contract.

### Where files go

**The sixteen specialists are separate crates.** The other half places them inside this crate, at `src/currency/` and so on, because packaging
was not approved. [ADR-019](../../../docs/decisions/ADR-019-specialist-common-crates.md) approved it. So:

| The other half says | Use |
| --- | --- |
| `src/<specialist>/<path>` | `<specialist>/src/<path>` |
| `src/<specialist>/mod.rs` | `<specialist>/src/lib.rs` |
| `tests/<specialist>/contracts.rs` | `<specialist>/tests/contracts.rs` |
| `test_vectors/<specialist>/vectors.json` | `<specialist>/test_vectors/vectors.json` |
| `specifications/<specialist>/<NAME>.md` | `<specialist>/docs/specifications/<NAME>.md` |
| `tests/specialists.rs`, `tests/cross_component.rs` | [rust/tests/conformance](../../tests/conformance/CONFORMANCE-DESIGN.md), because this crate may not depend on specialists |
| `specifications/<NAME>.md`, `conformance/<NAME>.md` | `docs/specifications/<NAME>.md`, `docs/conformance/<NAME>.md` |

Each specialist's own master design decides its file names. Of the 244 specialist file contracts in the other half, 69 name a file that is in
the specialist's design, 54 are for a `mod.rs` that is not, and the other 121 are placed one by one in the last section of the specialist's design. Sections 3.1 and 32.1, the packaging sentence in section 53 of the other half, and Batch 15's
"root-internal" placement are settled by ADR-019.

**Changes to the tree in section 4:**

| File | Change |
| --- | --- |
| `src/numeric/approximation/solvers.rs`, `transcendental.rs`, `interpolation.rs` | Added. [One page](src/numeric/approximation/solvers.rs.md) covers all three |
| `src/compatibility/legacy_decimal_text.rs` | Added ([specification](src/compatibility/legacy_decimal_text.rs.md)) |
| `src/compatibility/legacy_float.rs` | Do not create. `legacy_decimal_text.rs` takes over its job |
| `tests/conformance.rs` and fourteen case files | Added. [One page](tests/conformance.rs.md) covers them |
| `benches/numerical.rs`, `examples/exact_money.rs` | Added, covered by the same page |

Error types live in `src/errors/`, not `foundation/errors`.

**Approved on 2026-12-26 and built:** fifteen files for [rates of change](src/numeric/differentiation/mod.rs.md), [matrices](src/numeric/linear_algebra/mod.rs.md)
and [finding the best answer](src/numeric/optimisation/mod.rs.md). Statistics has files for matrices and optimisation in its design. They use these and do
not make a second `Matrix` or a second search.

**The owner approved all design documents on 2026-12-26.** Where a page still says "proposed", "conditional" or "not approved", read "approved". Where a page
leaves a choice open, or two pages disagree, the choice still has to be made.

### Decisions

| Question | Decision |
| --- | --- |
| Floating point | The owner's rule of 2026-12-09 holds: no `f32` or `f64` in new code, storage, decoding or approximation. Where this design allows legacy float adapters, and where the other half still lists `f64` in the interfaces of FC-019, FC-105, FC-109 and FC-110, those take original text or exact numbers instead |
| Money is always decimal | The owner's rule of 2026-12-26: from the key a person presses to the store and back. A JSON number is read from its own digits with `Money::from_number`. Calculators that still work in floats move in step 6 |
| Showing amounts | The owner's rule of 2026-12-26: every digit, however many. No exponent, no thousands or millions, no "…". A long amount goes on to another line |
| Existing float functions | They stay until each user has moved, and get no new users |
| Old hashes made from floats | They must keep verifying. Rebuild the same digits with exact integers; [ledger-core](../kernel/ledger-core/src/canonicalisation/mod.rs.md) says how |
| Approximate mathematics | Decimal, with proven bounds. Only `numeric/approximation` implements it; specialists call it |
| Currency on an amount | `currency_amount.rs` holds `Money` and an opaque currency id. It does not look the currency up, because this crate may not depend on Currency |
| Consumer lists in the CO and DA tables | They show who uses a meaning. They are not permission to import. The dependencies are those in section 32, which has no cycles |
| Budgets | `src/validation/resource_budget.rs` is the only budget type |
| Calendar dates | A valid date and simple date arithmetic are here. Holidays, business days and day counts are in Calendar |
| SHA-256 | One implementation, chosen and reviewed here, and used by Ledger Core. It is the `sha2` library, which Ledger Core and sign-in already used. `cryptography/hashing` wraps it, `hash.rs` calls that, and the copy written by hand is now only a test that no digest has changed |
| JSON from outside | An object with a field given twice is refused. A number with a point has to come as text, because a JSON number can lose digits while it is read |

### Rules for the sixteen specialists

These apply to every specialist crate. Each specialist's design ends with its own section of the same name as this one, for what only it needs.

| Subject | Rule |
| --- | --- |
| "Not admitted", "root-internal", "package decision pending" | History. ADR-019 settled it: each is its own crate |
| Files | The specialist's master design decides. The table in its last section says where each differently named requirement goes |
| Requirements for a `mod.rs` | Follow them in that folder's own `mod.rs`, or in `lib.rs` for the top one. If the folder is not in the design, nothing needs creating |
| `docs/specifications/`, `test_vectors/`, `tests/contracts.rs` | Placed as in the first table above |
| Who may depend on whom | Section 32, with one addition: Contracts may also use Units. A specialist may depend on this crate. This crate depends on none of them, whatever a specialist's design says |
| Tables of "integrations" in a design | They show who works with whom. They are not permission to import. Where section 32 has no dependency, hold the other part's identifier as plain data |
| Numbers | Decimals, fractions and whole numbers only, no `f32` or `f64`. An approximate result carries proven bounds |
| Files named `numeric`, `precision`, `allocation`, `solvers` or `rounding` in a specialist | They choose policies and call this crate. They do not repeat its arithmetic |
| Files named `integrity`, `digest_reference`, `verifier` | They use this crate's encoding and SHA-256. Security decides which signatures to trust |
| `execution`, budgets and cancellation | The caller supplies the budget, using this crate's one budget type. Specialists start no threads, timers or network calls |
| `registry` and `repository` | Fixed, versioned data handed in by the caller. Downloading, storing and approving it belong to the platform |
| A missing value | An error or "unavailable". Never zero, never a default, never the latest edition instead of the one asked for |
| Two files with one name | One defines, the other uses. `validation/` runs checks that other files define. `diagnostics/` only reports. `mod.rs` holds no logic |
| Existing code in `crates/common/src` that a specialist will take over | It stays, with its results unchanged, until every user has moved. This crate does not re-export the specialist |

### Splitting an amount: fault found and fixed

`Money::allocate` in `src/money.rs` used to round each share to the nearest unit and could then loop for ever. Splitting 200.00 over twelve
months never returned. It was fixed on 2026-12-26: shares are rounded down first, then the units left over go to the largest remainders. The
tests are beside the code. Two of its habits are kept for existing users and must not be copied into the new `monetary/allocation`:

- Negative weights count as zero, and all-zero weights split evenly. New code reports an error unless the caller chose an even split.
- When two shares are tied at exactly half a unit, an odd unit count goes before an even one, then position decides. This keeps the results that
  bankers' rounding gave before. New code decides ties by recipient id.

### Build order

1. Fix `Money::allocate`. Done.
2. `errors`, `foundation`, `validation/resource_budget.rs`. Done.
3. `numeric` except `approximation`, then `monetary`. Done.
4. `primitives`, `temporal`, `encoding`, `cryptography`, `accumulation`. Done.
5. `numeric/approximation`, then `compatibility`. Done.
6. Move users, one existing file at a time. Done on 2026-12-27, except the random source below. As section 43.1 says, the older names stay
   as short forms; a test in `compatibility/deprecated_exports.rs` holds them to their successors. A figure that was not sent is no longer
   read as zero.

This replaces the order of phases 5 to 11 in section 49, which put Money before the errors and budgets it needs. The specialists follow in the
order of phases P16 and P25 of [the roadmap](../../../docs/ROADMAP.md), which keeps every need in section 32.

### Still open

- The random source and library for new identifiers. Section 8.3 sets the rule but no library is approved. Recommended: the operating
  system's own, through `getrandom`, which sessions and codes already use.
- More than six decimal places at the journal boundary, which needs its own approved change.
- The seventeen OVL findings in section 48, which need evidence from code.

Tests have been run only for what a file's "As built" section names.
