> **Second half of the design, not a rival to it.** [COMMON-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](docs/MOVED-FILES.md).

# VIMBAI — Universal Common Foundation

## Comprehensive design specification for `common/`

Status: proposed design, pending reconciliation and approval. Baseline: `ed207525a2c1f32eebb9f021ac54d264f00c1562`. Package: `vimbai_common`. Target: D4, not certified. This is a consolidated archival draft of the preceding Common design discussion, not a verbatim transcript.

| Document property | Specification |
|---|---|
| Repository | Benwellonedge28/Vimbai |
| Inspected commit | `ed207525a2c1f32eebb9f021ac54d264f00c1562` |
| Directory | `rust/crates/common/` |
| Existing package | `vimbai_common` |
| Architecture layer | Common foundation |
| Language | Safe Rust |
| Target readiness | D4 (not certified) |
| Status | Proposed reconciliation; approval pending |

## 1. Repository verification and institutional purpose

[Repository baseline](https://github.com/Benwellonedge28/Vimbai/tree/ed207525a2c1f32eebb9f021ac54d264f00c1562/rust/crates/common). Existing dependencies: serde, serde_json, bigdecimal. Safe Rust (`forbid(unsafe_code)`). Existing root source files: lib.rs, clock.rs, currencies.rs, dates.rs, document_money.rs, fx.rs, hash.rs, ids.rs, iso_currencies.rs, ledger.rs, money.rs, normal.rs, numbers.rs; tests/secret.rs. Sixteen specialist directories contain designs, not independent implemented packages at this baseline.

Common owns reusable exact, deterministic, portable, independently verifiable foundational primitives. It must operate offline, scale from constrained devices to institutional deployments, preserve historical representations, avoid arbitrary business limits, and never silently fabricate valid values from invalid inputs. Resource budgets remain explicit. Accepted ADRs and repository governance take precedence over this proposal.

## 2. Observed source and migration ownership

| Existing file | Observed behaviour | Target disposition |
|---|---|---|
| lib.rs | exports Money, legacy rounding, variance classification, JSON ID stamping, environment secret lookup | stable facade; variance semantics to Calculations; deployment secret resolution to Runtime/Identity |
| money.rs | BigDecimal Money; JSON number through f64, null as zero | one authoritative Money; strict exact parsing and explicit legacy compatibility |
| numbers.rs | float rounding and formatting | consolidate numeric primitives; isolate historical formatting |
| ids.rs | clock/counter UUID-shaped identifier | reviewed offline-capable generation; preserve historical IDs |
| clock.rs | floating epoch seconds, error becomes zero | exact instants and explicit clock failure |
| dates.rs | date arithmetic, visible day validation 1–31 | actual civil-date validation; specialist calendar conventions |
| currencies.rs, iso_currencies.rs | currency functionality and definitions | reconcile Currency ownership |
| document_money.rs | payload currency/rate extraction | strict primitive validation; document semantics outside Common |
| fx.rs | exchange differences and translation | preserve ADR-012 shared functionality; separate arithmetic from recognition policy |
| hash.rs | handwritten SHA-256, copies input | reviewed shared streaming hash, unchanged historical digest semantics |
| ledger.rs | party replay, malformed amount becomes zero, empty ID fallback, vector search | generic typed accumulation; domain movement semantics elsewhere |
| normal.rs | distribution, Black–Scholes and payload helper | Statistics/Valuation/Calculations reconciliation; strict extraction separately |
| tests/secret.rs | existing secret regression coverage | retain until approved migration |

These are observed source characteristics, not a completed production reachability audit.

## 3. Proposed expanded structure

```text
rust/crates/common/
├── COMMON-DESIGN.md
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── types.rs
│   │   ├── invariants.rs
│   │   ├── semantics.rs
│   │   └── capabilities.rs
│   ├── errors/
│   │   ├── mod.rs
│   │   ├── arithmetic.rs
│   │   ├── validation.rs
│   │   ├── conversion.rs
│   │   ├── representation.rs
│   │   ├── temporal.rs
│   │   ├── resource.rs
│   │   └── compatibility.rs
│   ├── primitives/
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
│   ├── numeric/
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
│   ├── monetary/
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
│   ├── accumulation/
│   │   ├── mod.rs
│   │   ├── sum.rs
│   │   ├── signed_movement.rs
│   │   ├── keyed.rs
│   │   ├── ordered.rs
│   │   ├── incremental.rs
│   │   └── merge.rs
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
│   ├── cryptography/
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
│   ├── encoding/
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
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── presence.rs
│   │   ├── text.rs
│   │   ├── numeric.rs
│   │   ├── range.rs
│   │   └── resource_budget.rs
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_decimal.rs
│   │   ├── legacy_decimal_text.rs
│   │   ├── legacy_rounding.rs
│   │   ├── legacy_timestamp.rs
│   │   ├── legacy_identifier.rs
│   │   ├── legacy_payload.rs
│   │   └── deprecated_exports.rs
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
├── benches/
│   ├── monetary.rs
│   ├── allocation.rs
│   ├── accumulation.rs
│   ├── hashing.rs
│   ├── encoding.rs
│   └── identifiers.rs
├── test_vectors/
│   ├── monetary/
│   ├── arithmetic/
│   ├── temporal/
│   ├── cryptographic/
│   └── compatibility/
├── units/
│   └── UNITS-DESIGN.md
├── currency/
│   └── CURRENCY-DESIGN.md
├── calendar/
│   └── CALENDAR-DESIGN.md
├── jurisdiction/
│   └── JURISDICTION-DESIGN.md
├── classification/
│   └── CLASSIFICATION-DESIGN.md
├── internationalisation/
│   └── INTERNATIONALISATION-DESIGN.md
├── standards/
│   └── STANDARDS-DESIGN.md
├── commodities/
│   └── COMMODITIES-DESIGN.md
├── contracts/
│   └── CONTRACTS-DESIGN.md
├── economic_events/
│   └── ECONOMIC-EVENTS-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
├── financial_math/
│   └── FINANCIAL-MATH-DESIGN.md
├── statistics/
│   └── STATISTICS-DESIGN.md
├── market_data/
│   └── MARKET-DATA-DESIGN.md
├── valuation/
│   └── VALUATION-DESIGN.md
└── actuarial/
    └── ACTUARIAL-DESIGN.md
```

The expanded tree denotes proposed Rust modules and test groupings. Test groups require actual Cargo-discoverable harnesses. Existing specialist directories remain design-only at the baseline. No empty modules, duplicated implementations or speculative abstractions. Existing public interfaces remain compatible until approved migration.

## 4. Exact numerical and monetary architecture

One authoritative BigDecimal-backed Money; currency-aware wrappers compose it rather than implement another arithmetic engine. Exact addition, subtraction, multiplication, comparison, sign, absolute value and sum. Division must distinguish exact terminating results from explicitly rounded results, with zero denominator errors. Arbitrary internal precision subject to physical resources; no universal two- or six-decimal internal limit. Six-decimal journal and applicable wire boundary remains governed by MONEY.md; reject excess nonzero fractional digits unless authorised quantization precedes posting. Decimal strings preserve exact transport values; exact integer conversion is lossless. Missing, null, malformed, nonfinite and binary floating inputs cannot silently become zero or authoritative money. Legacy migration must use original decimal text or exact integers; already lost digits cannot be recovered and uncertain records require reconciliation.

Rounding modes include half-even, half-up, half-down, toward/away from zero, toward positive/negative infinity. Accounting and applicable domain policies choose when to round; Currency defines denomination metadata. Allocation conserves total exactly, supports signed, equal, weighted and proportional allocation, with explicit deterministic residual ordering. No entitlement policy in Common. Exact rational, ratio and percentage types have explicit conversion semantics; checked integer conversions reject fractional values and overflow. Approximate mathematical results identify method, tolerance, convergence and error bounds; never silently promote to authoritative Money.

## 5. Identity, versions and typed values

Opaque validated stable identifiers; distinguish entity, operation, correlation, reference and content digest. Reviewed random generation uses appropriate entropy; deterministic generation requires explicit namespace and canonical input. No claim of distributed uniqueness based solely on clock/counter. Database enforces uniqueness. Identifiers do not prove authority. Exact version and sequence types use checked progression, ordering and exhaustion errors; allocation of journal or replication sequences remains with their owners. Typed values distinguish exact numeric, money, string, boolean, date, instant, identifier and absence; incompatible comparisons fail explicitly. ABAC owns policy evaluation.

## 6. Temporal foundation

Distinguish instant, civil date, duration, offset and interval. Exact authoritative timestamps; wall clock is not monotonic ordering. Supplied clock enables deterministic replay; system clock failure is explicit. Validate month lengths and leap years, check date arithmetic. Calendar owns holidays, business days and day-count conventions; Accounting owns periods and recognition dates; Runtime owns scheduling. No implicit current date in financial calculations.

## 7. Hashing and encoding

One reviewed shared digest boundary, published vectors, streaming processing, algorithm and representation identifiers. Preserve historical hashes and canonical bytes. Ledger Core owns commitment schema, field selection, genesis, predecessor chain, reversal and verification invariants; Common supplies primitives only. Identity owns authentication; Security owns protective policy; Runtime/Identity own secret configuration. No token issuance, password policy or key lifecycle in Common. Strict hexadecimal/base64 and canonical decimal/integer/text encoding; distinguish mathematical equality from historical byte identity. Structured extraction distinguishes missing/null/wrong type/malformed. Wire owns transport schemas and versioning.

## 8. Generic accumulation

Validated keys and signed movements, exact sum, deterministic ordering, incremental processing and mathematically valid merging. Efficient keyed aggregation instead of repeated linear search where appropriate. No JSON-specific debtor/creditor field assumptions in authoritative primitives. Receivables and Payables define movement semantics; Ledger Core defines journal invariants; Ledger Services owns projections and verification services. Invalid data is an error, not a fabricated zero.

## 9. Errors, resources and concurrency

Structured error categories: missing, invalid representation, incompatible value, arithmetic, precision, temporal, unsupported capability, resource exhaustion, compatibility. No sensitive payloads in diagnostics. Machine-readable codes separate from localized messages. Immutable values and versioned reference data; no hidden mutable state affecting financial results. Parallel exact aggregation agrees with sequential results where associative; approximate methods declare tolerances. Iterator-based processing, streaming hashing, explicit parsing/allocation/iteration budgets. Runtime owns scheduling, cancellation and admission; Database owns isolation, durability and recovery. No background pools or distributed locks in Common. Offline local execution and reproducible reference versions required. Fixed mathematical and algorithm constants are not business limits.

## 10. Authority boundaries

Ledger Core: universal journal invariants and commitment semantics. Ledger Services: projections and verification. Accounting: recognition, measurement, periods, continuous statements. Calculations: specialised computational workflows. Database: persistence, transactions, constraints and recovery. Identity: authentication. Access Control: permissions. Security: protective decisions. Offline Sync: replication and conflicts. Books/Tenancy: lifecycle and membership. Platform Events: technical event delivery. Application: orchestration. Runtime: execution. Common shall not implement any of these authorities. ADR-009 and ADR-012 exceptions and existing accepted contracts remain intact.

## 11. Specialist designs and conceptual dependencies

| Existing design path | Authority | Potential prerequisites |
|---|---|---|
| units/UNITS-DESIGN.md | dimensions, quantities, units and conversions | root |
| currency/CURRENCY-DESIGN.md | currency definitions, denominations, historical reference data | root |
| calendar/CALENDAR-DESIGN.md | calendar conventions, holidays, day counts | root |
| jurisdiction/JURISDICTION-DESIGN.md | jurisdiction reference definitions | root |
| classification/CLASSIFICATION-DESIGN.md | schemes, hierarchies, crosswalks | root |
| internationalisation/INTERNATIONALISATION-DESIGN.md | locale and formatting metadata | root, currency, calendar |
| standards/STANDARDS-DESIGN.md | standards editions and references, not enforcement | root, jurisdiction |
| commodities/COMMODITIES-DESIGN.md | commodity identity, grades and specifications | units, classification |
| contracts/CONTRACTS-DESIGN.md | shared terms, rights and obligations | calendar, currency, jurisdiction |
| economic_events/ECONOMIC-EVENTS-DESIGN.md | economic event vocabulary, not technical delivery | classification, contracts, currency, units |
| financial_instruments/FINANCIAL-INSTRUMENTS.md | instrument definitions and contractual characteristics | contracts, currency, classification |
| financial_math/FINANCIAL-MATH-DESIGN.md | reusable financial mathematics | root, calendar |
| statistics/STATISTICS-DESIGN.md | statistical methods and distributions | root |
| market_data/MARKET-DATA-DESIGN.md | observations, provenance and quote conventions | currency, units, instruments, calendar |
| valuation/VALUATION-DESIGN.md | reusable valuation methods and result representations | financial math, statistics, market data, instruments |
| actuarial/ACTUARIAL-DESIGN.md | survival, mortality and actuarial mathematical foundations | statistics, financial math, calendar |

Specialist designs retain detailed capabilities; this table is a proposed ownership allocation, not a verified Cargo graph. Currency does not own approved Book rates (Banking); market observations are not accounting rate authority. Preserve ADR-012 exchange differences. Standards does not own recognition or compliance enforcement. Units does not own stock or costing. Contracts does not administer lifecycle. Financial instruments does not administer portfolios. Statistics does not own risk decisions. Valuation does not post adjustments. Actuarial does not administer insurance or pensions. Internationalisation does not alter stored values. No duplicate Money, pricing or statistical algorithms. Resolve ADR-003/R1 before independent Cargo packages; nested directories do not imply packages. Require acyclic dependencies and approved tooling classification. Root Common never imports consumers.

## 12. Compatibility and migration

Preserve public package identity, valid interfaces, historical identifiers, decimal bytes and commitments. Retire binary floating-point helpers; use explicit versioned adapters accepting original decimal text or exact integers. No historical financial rewrite. Review dependencies for security, licensing, maintenance, Safe Rust, portability and reproducibility. No database, HTTP, runtime or domain dependencies. Replace obsolete Python parity requirements with approved Rust-based independent vectors. Verify consumers before relocation and preserve compatibility facades until approved retirement.

## 13. Verification and D4 acceptance

Require arithmetic properties (commutativity, associativity for exact addition, identity, inverse, round trip), exact large integers including 9007199254740993, exact 0.1+0.2, explicit 1/3 context, allocation conservation, invalid null/party/date rejection, leap-year dates, sequence overflow, incompatible currency rejection, six-decimal representability, historical digest and streaming equivalence. Test malformed inputs, resource exhaustion, concurrency, cross-platform and offline conformance, consumer compatibility. Independent mathematical expectations and published vectors, not solely self-derived tests. Benchmark constrained devices and servers for parsing, arithmetic, allocation, accumulation, hashing and memory. No readiness claim without implementation evidence, resolved dependency graph, workspace/CI verification and no placeholders.

## 14. Reconciliation traceability and sequencing

Prior discussion identifies OVL-058,069,082,088,093,144,145,155,171,174,184,204,205,213,245,255,265 for verification against the canonical master register. Do not treat this list as a freshly verified complete mapping. Approve root design; reconcile all sixteen specialist designs; resolve package boundaries; verify consumers; separately authorise implementation; establish exact numerical, identity, temporal, hashing and accumulation contracts; migrate compatibility; verify integration and D4 evidence.

## 15. Review status

Pinned inventory and relevant source excerpts inspected; not a fresh full reading of all source or specialist documents. Directory layout and dependency relationships are proposals. No source changes, tests, repository edits or readiness certification. Final approval requires complete governance and cross-document reconciliation.

## 16. Public contract and file responsibility requirements

| Module family | Contract | Excluded authority |
|---|---|---|
| foundation | Value invariants and semantic equivalence | Business rules |
| errors | Typed failure categories | HTTP error mapping |
| primitives | Checked identity, sequence, version and value representations | Entity lifecycle and permission decisions |
| numeric | Exact arithmetic and explicit approximation contexts | Financial recognition |
| monetary | Money, quantization and conserved allocation | Journal posting |
| accumulation | Validated signed movements and deterministic aggregation | Ledger replay authority |
| temporal | Exact instants and validated civil dates | Scheduling and accounting periods |
| cryptography | Reviewed digest operations and streaming verification | Commitment schema and key management |
| encoding | Canonical primitive representations | Public transport schemas |
| validation | Strict representation and resource checks | Domain eligibility |
| compatibility | Versioned historical adapters | Silent coercion of current inputs |

Each proposed file must document its inputs, outputs, invariants, failure modes, complexity, consumer ownership and compatibility obligations before implementation. Public APIs must be justified by actual consumers; private modules must not become parallel public authorities. Currency-aware wrappers must not require an upward dependency from root Common to a specialist package.

## 17. Governance and outstanding work

The inspected opening of AGENTS.md requires current commit, default branch, applicable governance files, open pull requests, branches, issues and work claims, roadmap, architecture, decisions, documentation index, source, tests, manifests, CI and contracts. The current draft is pinned evidence, not a completed discovery or authorised normative specification. Full applicable governance review, current-head comparison, work-claim verification and specialist document reconciliation remain outstanding. Any conflict with accepted ADRs requires an explicit amendment proposal and approval before implementation.

The archive is a review artifact only. SHA256SUMS is archive metadata, not an approved repository file. No source or Cargo changes are authorised by this draft.

## Mandatory numerical and universal monetary policy — reconciliation amendment

User directive, 2026-12-09. This proposed requirement applies to every subsequent master design reconciliation. It supersedes permissive target-design language about binary floating-point compatibility; historical evidence describing existing floats is retained as evidence only.

### Decimal-only arithmetic

All authoritative numerical calculations SHALL use arbitrary-precision decimal arithmetic or exact integer/rational primitives provided by Common. No f32, f64, binary floating-point intermediates, conversions, storage columns, numerical wire decoding, comparison, accumulation or approximation algorithms are permitted in the target numerical architecture. Legacy data shall be migrated from original decimal text or exact integer evidence; irrecoverably ambiguous values require explicit reconciliation. Existing binary floating-point APIs are migration liabilities, not target interfaces. Decimal mathematical approximations SHALL specify precision, rounding, convergence, error bounds and failure behaviour. No silent conversion to zero, overflow, truncation or implicit rounding. Exact fractions may remain rational until an explicitly authorised decimal quantisation boundary. Resource budgets are explicit and configurable; exhaustion returns an error without partial authoritative mutation.

### Universal monetary representation

Money remains the single authoritative arbitrary-precision decimal amount primitive. A currency-qualified monetary value composes Money with a stable, namespaced currency identity and, where necessary, the applicable immutable definition version. Currency owns identity, denominations, subdivision ratios, validity, aliases, lifecycle and redenomination metadata. Root Common owns exact arithmetic; neither component duplicates the other. No fixed ISO-only enumeration, universal decimal scale, fixed-width amount ceiling, mandatory two-decimal minor unit or assumption of decimal subdivisions. Non-decimal subdivisions use exact rational conversion factors; nonterminating decimal values require explicit quantisation or preservation as rational evidence until representable. Historical, current, future, non-ISO, digital and commodity-denominated monetary units may be registered through validated, versioned definitions. Registration does not imply legal tender status or authorisation for a particular Book. Unknown definitions fail explicitly; historical identities and amounts remain reproducible offline. New currencies do not require changes to the Money arithmetic engine. Cross-currency addition is rejected absent an explicit authorised conversion. FX rate provenance, date and rounding evidence are retained by the responsible consumer.

### Existing contract and acceptance

The existing six-decimal journal/wire boundary in MONEY.md remains in force pending an explicit approved amendment; it is not an internal Money limit. Values that cannot be represented at that boundary must be rejected or quantised under an authorised policy, never silently truncated. Full end-to-end support for arbitrary currency precision therefore requires a separate reconciliation of that contract, ledger, storage, wire and consumers. Tests SHALL cover historical and newly registered currency definitions, zero and high decimal scales, non-decimal subdivisions, large and tiny amounts, exact decimal parsing, incompatible currencies, historical redenomination, deterministic rounding, decimal approximations and rejection of binary floating-point paths. Static and dependency review must establish the absence of floating-point numerical paths before readiness is claimed. No implementation or governance approval is implied by this amendment.


## 53. Collective Common reconciliation — batch 1

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Component ownership register

| Component | Owner | Exclusions | Ledger contract |
|---|---|---|---|
| common | Exact shared primitives | Financial commitment and business policy | XO-01 |
| common/currency | Versioned currency identity, denomination and exact conversion | Banking approves dated rates; Accounting chooses recognition policy | XO-44 |
| common/financial_instruments | Typed instrument terms and reference identity | Investment holdings, Contracts lifecycle, Accounting classification | XO-45 |
| common/units | Exact quantities, dimensions and conversion | Catalogue product and Inventory stock ownership | XO-46 |
| common/commodities | Commodity identity, grades and reference specifications | Catalogue commercial products and Inventory holdings | XO-47 |
| common/jurisdiction | Versioned legal authority and territorial references | Taxation and Compliance determine obligations | XO-48 |
| common/calendar | Civil dates, business calendars and day-count conventions | Runtime clock and scheduling; Accounting periods | XO-49 |
| common/classification | Versioned schemes, codes and mappings | Accounting chart and domain classification decisions | XO-50 |
| common/standards | Standard editions and semantic references | Accounting recognition and Compliance interpretation | XO-51 |
| common/market_data | Sourced observations, timestamps and revisions | Integrations ingestion; Banking approved rates | XO-52 |
| common/valuation | Reusable valuation contracts and approved generic methods | Calculations specialist models; Accounting recognition | XO-53 |
| common/financial_math | Time value, discounting and rate primitives | Calculations specialist application; Finance decisions | XO-54 |
| common/actuarial | Reusable actuarial primitives and assumption contracts | Insurance and Pensions administration; specialist model allocation pending | XO-55 |
| common/economic_events | Occurrence representation and identity | Domain lifecycle, Platform Events delivery, ledger commitment | XO-56 |
| common/contracts | Typed agreement terms and revision references | Domain Contracts lifecycle and persistence | XO-57 |
| common/statistics | Reusable probability and statistical primitives | Risk models and specialist calculations | XO-58 |
| common/internationalisation | Locale presentation and explicit parsing conventions | Currency and Calendar semantic authority | XO-59 |

## Master screening register

All 300 findings screened by exact rewrite key; this is not semantic closure of indirect findings.

| Finding | Explicit Common rewrite destinations |
|---|---|
| OVL-001 | No explicit Common rewrite key; indirect review pending |
| OVL-002 | No explicit Common rewrite key; indirect review pending |
| OVL-003 | No explicit Common rewrite key; indirect review pending |
| OVL-004 | No explicit Common rewrite key; indirect review pending |
| OVL-005 | No explicit Common rewrite key; indirect review pending |
| OVL-006 | No explicit Common rewrite key; indirect review pending |
| OVL-007 | No explicit Common rewrite key; indirect review pending |
| OVL-008 | No explicit Common rewrite key; indirect review pending |
| OVL-009 | No explicit Common rewrite key; indirect review pending |
| OVL-010 | No explicit Common rewrite key; indirect review pending |
| OVL-011 | No explicit Common rewrite key; indirect review pending |
| OVL-012 | No explicit Common rewrite key; indirect review pending |
| OVL-013 | No explicit Common rewrite key; indirect review pending |
| OVL-014 | No explicit Common rewrite key; indirect review pending |
| OVL-015 | No explicit Common rewrite key; indirect review pending |
| OVL-016 | No explicit Common rewrite key; indirect review pending |
| OVL-017 | No explicit Common rewrite key; indirect review pending |
| OVL-018 | common/actuarial |
| OVL-019 | No explicit Common rewrite key; indirect review pending |
| OVL-020 | No explicit Common rewrite key; indirect review pending |
| OVL-021 | No explicit Common rewrite key; indirect review pending |
| OVL-022 | No explicit Common rewrite key; indirect review pending |
| OVL-023 | No explicit Common rewrite key; indirect review pending |
| OVL-024 | No explicit Common rewrite key; indirect review pending |
| OVL-025 | No explicit Common rewrite key; indirect review pending |
| OVL-026 | No explicit Common rewrite key; indirect review pending |
| OVL-027 | No explicit Common rewrite key; indirect review pending |
| OVL-028 | No explicit Common rewrite key; indirect review pending |
| OVL-029 | common/statistics |
| OVL-030 | No explicit Common rewrite key; indirect review pending |
| OVL-031 | No explicit Common rewrite key; indirect review pending |
| OVL-032 | No explicit Common rewrite key; indirect review pending |
| OVL-033 | common/contracts |
| OVL-034 | No explicit Common rewrite key; indirect review pending |
| OVL-035 | No explicit Common rewrite key; indirect review pending |
| OVL-036 | No explicit Common rewrite key; indirect review pending |
| OVL-037 | No explicit Common rewrite key; indirect review pending |
| OVL-038 | common/statistics |
| OVL-039 | No explicit Common rewrite key; indirect review pending |
| OVL-040 | No explicit Common rewrite key; indirect review pending |
| OVL-041 | No explicit Common rewrite key; indirect review pending |
| OVL-042 | No explicit Common rewrite key; indirect review pending |
| OVL-043 | No explicit Common rewrite key; indirect review pending |
| OVL-044 | No explicit Common rewrite key; indirect review pending |
| OVL-045 | No explicit Common rewrite key; indirect review pending |
| OVL-046 | No explicit Common rewrite key; indirect review pending |
| OVL-047 | No explicit Common rewrite key; indirect review pending |
| OVL-048 | common/valuation, common/financial_math |
| OVL-049 | common/financial_math |
| OVL-050 | common/market_data, common/valuation, common/statistics |
| OVL-051 | common/valuation, common/statistics |
| OVL-052 | common/currency, common/market_data |
| OVL-053 | common/calendar |
| OVL-054 | common/jurisdiction, common/classification, common/standards |
| OVL-055 | common/units, common/commodities |
| OVL-056 | common/economic_events |
| OVL-057 | common/currency, common/calendar, common/internationalisation |
| OVL-058 | common |
| OVL-059 | No explicit Common rewrite key; indirect review pending |
| OVL-060 | No explicit Common rewrite key; indirect review pending |
| OVL-061 | No explicit Common rewrite key; indirect review pending |
| OVL-062 | common/statistics |
| OVL-063 | No explicit Common rewrite key; indirect review pending |
| OVL-064 | No explicit Common rewrite key; indirect review pending |
| OVL-065 | No explicit Common rewrite key; indirect review pending |
| OVL-066 | common/currency, common/market_data |
| OVL-067 | common/statistics |
| OVL-068 | common/calendar, common/financial_math, common/statistics |
| OVL-069 | common |
| OVL-070 | common/financial_math |
| OVL-071 | No explicit Common rewrite key; indirect review pending |
| OVL-072 | No explicit Common rewrite key; indirect review pending |
| OVL-073 | No explicit Common rewrite key; indirect review pending |
| OVL-074 | common/standards |
| OVL-075 | No explicit Common rewrite key; indirect review pending |
| OVL-076 | No explicit Common rewrite key; indirect review pending |
| OVL-077 | common/statistics |
| OVL-078 | No explicit Common rewrite key; indirect review pending |
| OVL-079 | common/units |
| OVL-080 | common/valuation |
| OVL-081 | common/classification |
| OVL-082 | common |
| OVL-083 | No explicit Common rewrite key; indirect review pending |
| OVL-084 | No explicit Common rewrite key; indirect review pending |
| OVL-085 | No explicit Common rewrite key; indirect review pending |
| OVL-086 | No explicit Common rewrite key; indirect review pending |
| OVL-087 | No explicit Common rewrite key; indirect review pending |
| OVL-088 | common |
| OVL-089 | No explicit Common rewrite key; indirect review pending |
| OVL-090 | No explicit Common rewrite key; indirect review pending |
| OVL-091 | No explicit Common rewrite key; indirect review pending |
| OVL-092 | No explicit Common rewrite key; indirect review pending |
| OVL-093 | common |
| OVL-094 | No explicit Common rewrite key; indirect review pending |
| OVL-095 | No explicit Common rewrite key; indirect review pending |
| OVL-096 | No explicit Common rewrite key; indirect review pending |
| OVL-097 | No explicit Common rewrite key; indirect review pending |
| OVL-098 | No explicit Common rewrite key; indirect review pending |
| OVL-099 | No explicit Common rewrite key; indirect review pending |
| OVL-100 | No explicit Common rewrite key; indirect review pending |
| OVL-101 | No explicit Common rewrite key; indirect review pending |
| OVL-102 | No explicit Common rewrite key; indirect review pending |
| OVL-103 | No explicit Common rewrite key; indirect review pending |
| OVL-104 | No explicit Common rewrite key; indirect review pending |
| OVL-105 | common/market_data |
| OVL-106 | No explicit Common rewrite key; indirect review pending |
| OVL-107 | common/currency, common/units, common/commodities, common/jurisdiction, common/calendar, common/classification, common/standards, common/market_data, common/internationalisation |
| OVL-108 | No explicit Common rewrite key; indirect review pending |
| OVL-109 | No explicit Common rewrite key; indirect review pending |
| OVL-110 | No explicit Common rewrite key; indirect review pending |
| OVL-111 | No explicit Common rewrite key; indirect review pending |
| OVL-112 | common/calendar |
| OVL-113 | No explicit Common rewrite key; indirect review pending |
| OVL-114 | No explicit Common rewrite key; indirect review pending |
| OVL-115 | No explicit Common rewrite key; indirect review pending |
| OVL-116 | common/valuation, common/financial_math |
| OVL-117 | No explicit Common rewrite key; indirect review pending |
| OVL-118 | No explicit Common rewrite key; indirect review pending |
| OVL-119 | No explicit Common rewrite key; indirect review pending |
| OVL-120 | common/calendar |
| OVL-121 | No explicit Common rewrite key; indirect review pending |
| OVL-122 | common/currency |
| OVL-123 | No explicit Common rewrite key; indirect review pending |
| OVL-124 | No explicit Common rewrite key; indirect review pending |
| OVL-125 | No explicit Common rewrite key; indirect review pending |
| OVL-126 | No explicit Common rewrite key; indirect review pending |
| OVL-127 | No explicit Common rewrite key; indirect review pending |
| OVL-128 | No explicit Common rewrite key; indirect review pending |
| OVL-129 | common/currency |
| OVL-130 | No explicit Common rewrite key; indirect review pending |
| OVL-131 | No explicit Common rewrite key; indirect review pending |
| OVL-132 | No explicit Common rewrite key; indirect review pending |
| OVL-133 | No explicit Common rewrite key; indirect review pending |
| OVL-134 | No explicit Common rewrite key; indirect review pending |
| OVL-135 | No explicit Common rewrite key; indirect review pending |
| OVL-136 | No explicit Common rewrite key; indirect review pending |
| OVL-137 | No explicit Common rewrite key; indirect review pending |
| OVL-138 | No explicit Common rewrite key; indirect review pending |
| OVL-139 | No explicit Common rewrite key; indirect review pending |
| OVL-140 | No explicit Common rewrite key; indirect review pending |
| OVL-141 | No explicit Common rewrite key; indirect review pending |
| OVL-142 | No explicit Common rewrite key; indirect review pending |
| OVL-143 | No explicit Common rewrite key; indirect review pending |
| OVL-144 | common |
| OVL-145 | common |
| OVL-146 | No explicit Common rewrite key; indirect review pending |
| OVL-147 | No explicit Common rewrite key; indirect review pending |
| OVL-148 | common/valuation |
| OVL-149 | common/standards |
| OVL-150 | common/financial_math, common/statistics |
| OVL-151 | common/market_data, common/valuation, common/financial_math |
| OVL-152 | No explicit Common rewrite key; indirect review pending |
| OVL-153 | No explicit Common rewrite key; indirect review pending |
| OVL-154 | common/jurisdiction, common/standards |
| OVL-155 | common |
| OVL-156 | No explicit Common rewrite key; indirect review pending |
| OVL-157 | No explicit Common rewrite key; indirect review pending |
| OVL-158 | No explicit Common rewrite key; indirect review pending |
| OVL-159 | No explicit Common rewrite key; indirect review pending |
| OVL-160 | No explicit Common rewrite key; indirect review pending |
| OVL-161 | No explicit Common rewrite key; indirect review pending |
| OVL-162 | No explicit Common rewrite key; indirect review pending |
| OVL-163 | No explicit Common rewrite key; indirect review pending |
| OVL-164 | No explicit Common rewrite key; indirect review pending |
| OVL-165 | No explicit Common rewrite key; indirect review pending |
| OVL-166 | No explicit Common rewrite key; indirect review pending |
| OVL-167 | No explicit Common rewrite key; indirect review pending |
| OVL-168 | No explicit Common rewrite key; indirect review pending |
| OVL-169 | No explicit Common rewrite key; indirect review pending |
| OVL-170 | No explicit Common rewrite key; indirect review pending |
| OVL-171 | common |
| OVL-172 | No explicit Common rewrite key; indirect review pending |
| OVL-173 | No explicit Common rewrite key; indirect review pending |
| OVL-174 | common |
| OVL-175 | No explicit Common rewrite key; indirect review pending |
| OVL-176 | No explicit Common rewrite key; indirect review pending |
| OVL-177 | No explicit Common rewrite key; indirect review pending |
| OVL-178 | No explicit Common rewrite key; indirect review pending |
| OVL-179 | No explicit Common rewrite key; indirect review pending |
| OVL-180 | No explicit Common rewrite key; indirect review pending |
| OVL-181 | No explicit Common rewrite key; indirect review pending |
| OVL-182 | No explicit Common rewrite key; indirect review pending |
| OVL-183 | No explicit Common rewrite key; indirect review pending |
| OVL-184 | common |
| OVL-185 | No explicit Common rewrite key; indirect review pending |
| OVL-186 | No explicit Common rewrite key; indirect review pending |
| OVL-187 | common/standards, common/valuation, common/financial_math |
| OVL-188 | No explicit Common rewrite key; indirect review pending |
| OVL-189 | No explicit Common rewrite key; indirect review pending |
| OVL-190 | No explicit Common rewrite key; indirect review pending |
| OVL-191 | No explicit Common rewrite key; indirect review pending |
| OVL-192 | No explicit Common rewrite key; indirect review pending |
| OVL-193 | common/classification |
| OVL-194 | No explicit Common rewrite key; indirect review pending |
| OVL-195 | No explicit Common rewrite key; indirect review pending |
| OVL-196 | No explicit Common rewrite key; indirect review pending |
| OVL-197 | common/classification |
| OVL-198 | No explicit Common rewrite key; indirect review pending |
| OVL-199 | No explicit Common rewrite key; indirect review pending |
| OVL-200 | common/currency, common/market_data |
| OVL-201 | No explicit Common rewrite key; indirect review pending |
| OVL-202 | No explicit Common rewrite key; indirect review pending |
| OVL-203 | No explicit Common rewrite key; indirect review pending |
| OVL-204 | common |
| OVL-205 | common |
| OVL-206 | No explicit Common rewrite key; indirect review pending |
| OVL-207 | No explicit Common rewrite key; indirect review pending |
| OVL-208 | No explicit Common rewrite key; indirect review pending |
| OVL-209 | No explicit Common rewrite key; indirect review pending |
| OVL-210 | No explicit Common rewrite key; indirect review pending |
| OVL-211 | No explicit Common rewrite key; indirect review pending |
| OVL-212 | No explicit Common rewrite key; indirect review pending |
| OVL-213 | common |
| OVL-214 | No explicit Common rewrite key; indirect review pending |
| OVL-215 | No explicit Common rewrite key; indirect review pending |
| OVL-216 | No explicit Common rewrite key; indirect review pending |
| OVL-217 | No explicit Common rewrite key; indirect review pending |
| OVL-218 | No explicit Common rewrite key; indirect review pending |
| OVL-219 | No explicit Common rewrite key; indirect review pending |
| OVL-220 | No explicit Common rewrite key; indirect review pending |
| OVL-221 | No explicit Common rewrite key; indirect review pending |
| OVL-222 | No explicit Common rewrite key; indirect review pending |
| OVL-223 | No explicit Common rewrite key; indirect review pending |
| OVL-224 | No explicit Common rewrite key; indirect review pending |
| OVL-225 | No explicit Common rewrite key; indirect review pending |
| OVL-226 | No explicit Common rewrite key; indirect review pending |
| OVL-227 | No explicit Common rewrite key; indirect review pending |
| OVL-228 | common/calendar |
| OVL-229 | No explicit Common rewrite key; indirect review pending |
| OVL-230 | No explicit Common rewrite key; indirect review pending |
| OVL-231 | No explicit Common rewrite key; indirect review pending |
| OVL-232 | No explicit Common rewrite key; indirect review pending |
| OVL-233 | No explicit Common rewrite key; indirect review pending |
| OVL-234 | common/calendar |
| OVL-235 | No explicit Common rewrite key; indirect review pending |
| OVL-236 | No explicit Common rewrite key; indirect review pending |
| OVL-237 | No explicit Common rewrite key; indirect review pending |
| OVL-238 | No explicit Common rewrite key; indirect review pending |
| OVL-239 | No explicit Common rewrite key; indirect review pending |
| OVL-240 | No explicit Common rewrite key; indirect review pending |
| OVL-241 | No explicit Common rewrite key; indirect review pending |
| OVL-242 | No explicit Common rewrite key; indirect review pending |
| OVL-243 | common/calendar |
| OVL-244 | No explicit Common rewrite key; indirect review pending |
| OVL-245 | common |
| OVL-246 | No explicit Common rewrite key; indirect review pending |
| OVL-247 | No explicit Common rewrite key; indirect review pending |
| OVL-248 | No explicit Common rewrite key; indirect review pending |
| OVL-249 | No explicit Common rewrite key; indirect review pending |
| OVL-250 | No explicit Common rewrite key; indirect review pending |
| OVL-251 | No explicit Common rewrite key; indirect review pending |
| OVL-252 | No explicit Common rewrite key; indirect review pending |
| OVL-253 | No explicit Common rewrite key; indirect review pending |
| OVL-254 | No explicit Common rewrite key; indirect review pending |
| OVL-255 | common |
| OVL-256 | No explicit Common rewrite key; indirect review pending |
| OVL-257 | No explicit Common rewrite key; indirect review pending |
| OVL-258 | No explicit Common rewrite key; indirect review pending |
| OVL-259 | No explicit Common rewrite key; indirect review pending |
| OVL-260 | No explicit Common rewrite key; indirect review pending |
| OVL-261 | No explicit Common rewrite key; indirect review pending |
| OVL-262 | No explicit Common rewrite key; indirect review pending |
| OVL-263 | No explicit Common rewrite key; indirect review pending |
| OVL-264 | No explicit Common rewrite key; indirect review pending |
| OVL-265 | common |
| OVL-266 | No explicit Common rewrite key; indirect review pending |
| OVL-267 | No explicit Common rewrite key; indirect review pending |
| OVL-268 | No explicit Common rewrite key; indirect review pending |
| OVL-269 | No explicit Common rewrite key; indirect review pending |
| OVL-270 | No explicit Common rewrite key; indirect review pending |
| OVL-271 | No explicit Common rewrite key; indirect review pending |
| OVL-272 | No explicit Common rewrite key; indirect review pending |
| OVL-273 | No explicit Common rewrite key; indirect review pending |
| OVL-274 | No explicit Common rewrite key; indirect review pending |
| OVL-275 | No explicit Common rewrite key; indirect review pending |
| OVL-276 | No explicit Common rewrite key; indirect review pending |
| OVL-277 | No explicit Common rewrite key; indirect review pending |
| OVL-278 | No explicit Common rewrite key; indirect review pending |
| OVL-279 | No explicit Common rewrite key; indirect review pending |
| OVL-280 | No explicit Common rewrite key; indirect review pending |
| OVL-281 | No explicit Common rewrite key; indirect review pending |
| OVL-282 | No explicit Common rewrite key; indirect review pending |
| OVL-283 | No explicit Common rewrite key; indirect review pending |
| OVL-284 | No explicit Common rewrite key; indirect review pending |
| OVL-285 | No explicit Common rewrite key; indirect review pending |
| OVL-286 | No explicit Common rewrite key; indirect review pending |
| OVL-287 | No explicit Common rewrite key; indirect review pending |
| OVL-288 | No explicit Common rewrite key; indirect review pending |
| OVL-289 | No explicit Common rewrite key; indirect review pending |
| OVL-290 | No explicit Common rewrite key; indirect review pending |
| OVL-291 | No explicit Common rewrite key; indirect review pending |
| OVL-292 | No explicit Common rewrite key; indirect review pending |
| OVL-293 | No explicit Common rewrite key; indirect review pending |
| OVL-294 | No explicit Common rewrite key; indirect review pending |
| OVL-295 | No explicit Common rewrite key; indirect review pending |
| OVL-296 | No explicit Common rewrite key; indirect review pending |
| OVL-297 | No explicit Common rewrite key; indirect review pending |
| OVL-298 | No explicit Common rewrite key; indirect review pending |
| OVL-299 | No explicit Common rewrite key; indirect review pending |
| OVL-300 | No explicit Common rewrite key; indirect review pending |

## Root direct master evidence

### OVL-058 — Common and Calculations

- Priority: P1 (provisional).
- Evidence: Specialist Common directories design-only; financial_instruments absent at baseline.
- Proposed reconciliation and destination: Common reusable primitives; Calculations specialised models; domains operational administration.
- Design rewrite keys: `common`, `calculations/*`.
- Future implementation acceptance: Inventory functions and consumers; migrate with equivalence and correctness tests; no invented existing crate.
- Status: design pending; implementation deferred.


### OVL-069 — Legacy compatibility

- Priority: P1 (provisional).
- Evidence: Multiple calculation ports preserve defective behaviour.
- Proposed reconciliation and destination: Preserve valid contracts, not fabricated data or incorrect math; version corrections.
- Design rewrite keys: `calculations/*`, `common`, `accounting`.
- Future implementation acceptance: Compatibility fixtures and correction evidence; no silent historical rewrite.
- Status: design pending; implementation deferred.


### OVL-082 — Ledger precision

- Priority: P0 (provisional).
- Evidence: kernel/ledger-core/src/double_entry.rs: legacy f64 and ten-place rounding.
- Proposed reconciliation and destination: Exact Money authoritative; legacy conversion only at explicit compatibility boundary.
- Design rewrite keys: `kernel/ledger-core`, `common`.
- Future implementation acceptance: No float or arbitrary precision cap in authoritative validation.
- Status: design pending; implementation deferred.


### OVL-088 — SHA-256 paths

- Priority: P1 (provisional).
- Evidence: common/src/hash.rs handwritten; kernel/ledger-core/src/hash_chain.rs uses sha2.
- Proposed reconciliation and destination: Shared reviewed cryptographic primitive; Ledger Core canonical financial hashing.
- Design rewrite keys: `common`, `kernel/ledger-core`, `security`, `platform/identity`.
- Future implementation acceptance: One production primitive policy; independent verification permitted.
- Status: design pending; implementation deferred.


### OVL-093 — Balance replay

- Priority: P0 (provisional).
- Evidence: common/src/ledger.rs: vector search, invalid amount becomes zero, empty party.
- Proposed reconciliation and destination: Shared typed replay; domain movement semantics.
- Design rewrite keys: `common`, `receivables`, `payables`, `kernel/ledger-services`.
- Future implementation acceptance: Efficient deterministic accumulation; reject malformed movements.
- Status: design pending; implementation deferred.


### OVL-144 — Typed exact ABAC comparisons

- Priority: P0 (provisional).
- Evidence: platform/access-control/abac/src/operator.rs converts JSON numbers and numeric strings to f64; type mismatch is a reported non-match. rule.rs validates operator and list shape.
- Proposed reconciliation and destination: ABAC owns typed predicates; Common Money and Units supply exact comparisons. Security combines outcomes, treating missing or invalid mandatory evidence as indeterminate rather than permission.
- Design rewrite keys: `platform/access-control`, `security`, `common`, `adapters/wire`.
- Future implementation acceptance: Large and fractional monetary thresholds compare exactly with currency and unit checks; missing/type mismatch cannot bypass mandatory restrictions.
- Status: design pending; implementation deferred.


### OVL-145 — Cryptographic primitives and canonical encodings

- Priority: P1 (provisional).
- Evidence: platform/identity/src/crypto.rs delegates SHA-256 to Common but implements base64url manually, accepting alternate alphabet and padding; totp.rs separately implements base32.
- Proposed reconciliation and destination: Identity owns protocol semantics, Common owns shared vetted primitives where appropriate; Infrastructure Security owns deployment key protection. Preserve protocol-specific encodings and independent verification; avoid unnecessary custom crypto.
- Design rewrite keys: `platform/identity`, `common`, `security`, `infrastructure/security`, `kernel/ledger-core`.
- Future implementation acceptance: Strict protocol parsing, known-answer vectors, malformed input rejection, secure entropy failures and versioned compatibility tested; no claim that existing JWT signature verification is broken without inspection.
- Status: design pending; implementation deferred.


### OVL-155 — Runtime and nested Common family classification

- Priority: P1 (provisional).
- Evidence: rust/xtask/src/boundaries.rs: Family enum lacks Runtime; R1 prohibits all internal Common dependencies. rust/Cargo.toml lists only the root Common package.
- Proposed reconciliation and destination: Extend existing classifier and approved dependency rules before introducing Runtime and specialist Common packages. Specify acyclic shared vocabulary dependencies; do not allow arbitrary Common coupling.
- Design rewrite keys: `runtime`, `common`, `xtask`.
- Future implementation acceptance: New families and nested packages are classified; permitted and forbidden edge fixtures pass; existing rules remain enforced.
- Status: design pending; implementation deferred.


### OVL-171 — Access-control exact value dependency

- Priority: P0 (provisional).
- Evidence: Both RBAC and ABAC manifests lack a direct Common dependency. ABAC operator.rs uses f64 conversion as recorded in OVL-144.
- Proposed reconciliation and destination: Common supplies exact typed values and identifiers; ABAC owns comparison semantics, RBAC role grants. Introduce only necessary lower-level dependencies; do not duplicate Money or import Accounting.
- Design rewrite keys: `common`, `platform/access-control`, `xtask`.
- Future implementation acceptance: Test exact threshold comparisons above 2^53, missing attributes, currency mismatches and deny semantics across transports.
- Status: design pending; implementation deferred.


### OVL-174 — Manifest graph versus resolved graph verification

- Priority: P1 (provisional).
- Evidence: All 72 explicitly listed main workspace package manifests retrieved; 71 complete in first pass and API manifest retrieved completely separately. Sixteen calculation manifests have no direct domain dependency. Separate native workspace and unlisted manifests not inventoried in this batch.
- Proposed reconciliation and destination: Extend OVL-157/161: xtask must reconcile actual package inventory, normal/build/dev/target/optional edges and aliases with Cargo metadata and locked resolution. Maintain independent suite dependencies without treating dev-only edges as runtime violations.
- Design rewrite keys: `xtask`, `common`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Future implementation acceptance: Generate machine-readable resolved graph per supported profile; check strongly connected components, forbidden directions, exception scope and missing members. Do not certify cycle freedom from this manual manifest review.
- Status: design pending; implementation deferred.


### OVL-184 — Exact monetary scale and transport contract alignment

- Priority: P0 (provisional).
- Evidence: Complete rust/MONEY.md specifies exact Money, decimal strings, edge rounding, six fractional places for current journal/client contract and rejection of excess nonzero fractional digits; it also documents legacy float parity and numeric ratios.
- Proposed reconciliation and destination: Common owns exact representation; Accounting owns recognition and rounding policy; Ledger Core validates exact invariants; Wire owns serialization contract; Database preserves exact values. Separate internal precision from current journal boundary. No silent coercion or rounding. MONEY.md is governing contract, not an automatically authorised rewrite. Refines OVL-082/122/168.
- Design rewrite keys: `common`, `accounting`, `kernel/ledger-core`, `adapters/database`, `adapters/wire`.
- Future implementation acceptance: Test huge amounts, excess scale refusal, trailing zeros, allocation, exact round trips and authoritative ratio use; reconcile legacy parity without preserving known monetary loss.
- Status: design pending; implementation deferred.


### OVL-204 — Language policy and stale Python parity requirements

- Priority: P0 (provisional).
- Evidence: ADR-001 prohibits Python throughout the repository and requires Safe Rust backend, Go gateway and Flutter client. MONEY.md still describes Python parity migration; this is stale guidance, not permission to restore Python.
- Proposed reconciliation and destination: Preserve exact monetary contracts; replace obsolete Python-oracle requirements with independently specified Rust verification vectors and supported client contract tests. Record dependency unsafe-code review separately from crate-root prohibition.
- Design rewrite keys: `common`, `calculations/*`, `adapters/wire`, `xtask`, `workflows`.
- Future implementation acceptance: No new Python repository artifacts; exact arithmetic verified independently; dependency safety decisions documented.
- Status: design pending; implementation deferred.


### OVL-205 — Modular crate boundaries and Common ownership

- Priority: P1 (provisional).
- Evidence: ADR-003 explicitly retains Money, identifiers and hashing in existing Common and rejects duplicate foundational crates. Proposed specialist Common designs require a boundary review, not automatic package creation.
- Proposed reconciliation and destination: Retain canonical Common types; add modules or independently justified packages only with an approved dependency direction and migration. Preserve one business domain per crate.
- Design rewrite keys: `common`, `application`, `xtask`, `runtime`.
- Future implementation acceptance: No competing Money or identifier types; every proposed split has a documented coupling benefit and approved dependency graph.
- Status: design pending; implementation deferred.


### OVL-213 — Legacy hash reconstruction isolation

- Priority: P1 (provisional).
- Evidence: ledger_book.rs legacy_payload parses debit and credit as f64 with zero fallback. This is a historical verification representation, not evidence that new postings use floats.
- Proposed reconciliation and destination: Isolate versioned historical verifier from exact posting and reporting; classify malformed historical evidence explicitly; no silent repair or new legacy commitments.
- Design rewrite keys: `accounting`, `kernel/ledger-core`, `audit`, `common`.
- Future implementation acceptance: Verify historical fixtures, malformed amounts and precision loss; report legacy assurance limits without changing stored history.
- Status: design pending; implementation deferred.


### OVL-245 — Exact cash projection and account mapping parity

- Priority: P0 (provisional).
- Evidence: adapters/database/src/lib.rs: expense_cash_balance subtracts exact Money delta, checks positive amount equals receipt total and six-place representability; explicit ledger account mapping check is conditional on PREPAYMENT. Expense mapping elsewhere remains unverified. Pinned baseline.
- Proposed reconciliation and destination: Banking owns cash account facts and projection; Accounting owns posting mapping; Database enforces atomic projection update and validated mapping; Ledger Core remains journal authority. Preserve exact arithmetic and distinguish wire boundary from internal precision.
- Design rewrite keys: `banking`, `accounting`, `adapters/database`, `kernel/ledger-core`, `common`.
- Future implementation acceptance: Expense and prepayment mapping parity, exact balances and independent journal reconciliation; invalid amount and stale projection refuse.
- Status: design pending; implementation deferred.


### OVL-255 — Asset lifecycle versus carrying value

- Priority: P0 (provisional).
- Evidence: depreciate marks status disposed when net book value reaches salvage; uses to_f64_lossy comparisons; annual_percent also uses lossy comparison and defaults failed read to zero.
- Proposed reconciliation and destination: Assets separates physical disposal from depreciation exhaustion; Accounting owns recognition policy; Common exact Money comparisons; no silent invalid rate fallback.
- Design rewrite keys: `assets`, `accounting`, `common`.
- Future implementation acceptance: Test fully depreciated active asset, explicit disposal, invalid rate and exact boundary amounts.
- Status: design pending; implementation deferred.


### OVL-265 — Exact version and sequence representation

- Priority: P1 (provisional).
- Evidence: `rust/crates/platform/offline-sync/src/` — conflict.rs::Claim::parse and version_of use number(...) as i64; plan increments current + 1; sync.rs::push_entries increments seq; pull uses numeric conversion.
- Proposed reconciliation and destination: Common supplies strict integer/version primitives as appropriate; Offline Sync owns protocol representation and Database exact storage; checked overflow and malformed input refusal.
- Design rewrite keys: `common`, `platform/offline-sync`, `adapters/database`.
- Future implementation acceptance: Reject fractional, missing, out-of-range and malformed versions; verify boundary and overflow behaviour without silent coercion.
- Status: design pending; implementation deferred.


## Evidence baseline

Master SHA-256: f5490ca8a24eb14ffa7af5bccd0a9bc9a96daeae4817cd0751ffe7182195a6c7

Ledger ZIP SHA-256: f184df4d41ca5432a42cc03488e45c3b745f6aa99f2c2bc14256a9dec3014fe2

Original root design retained byte-for-byte as prefix. Sixteen working supplements are not replacements; original specialist documents are unavailable locally. No ledger design amendment is necessary for this initial ownership screening; conflicts remain subject to review.


## Batch 2 — foundational responsibility contracts

Proposed semantic module families, not approved physical paths or Cargo packages. Existing specialist designs must be recovered before replacement. Each row requires executable positive, negative and boundary tests.

| ID | Candidate module family | Contract | Acceptance counterexample |
|---|---|---|---|
| CF-01 | `numeric/decimal` | Canonical arbitrary-precision decimal; normalize numerical equality independently of presentation scale. Strict decimal parsing, checked exponent expansion and explicit resource refusal. | 1.00 equals 1 numerically; malformed or oversized input never becomes zero. |
| CF-02 | `numeric/fractions` | Reduced exact rational with nonzero positive denominator; conversion to decimal succeeds exactly or requires explicit rounding policy. | 1/3 remains rational until explicitly approximated. |
| CF-03 | `monetary/representation` | Single existing Common Money authority; no specialist Money wrapper with competing arithmetic. Currency identity is bound by the enclosing typed monetary context, subject to existing API migration. | Equal numeric amounts in different currency contexts cannot be summed. |
| CF-04 | `monetary/allocation` | Exact weighted allocation with explicit residual policy and stable tie ordering; preserve sum; reject invalid weights. | Allocate 10 among three equal weights at declared quantum without losing residual. |
| CF-05 | `numeric/precision` | Approximation context carries precision, rounding, error bound and termination outcome; no implicit global precision. | Nonconvergent calculation returns typed failure, not a plausible number. |
| CF-06 | `primitives/versions` | Strict integer sequence/version parsing and checked advancement; never parse through decimal approximation or floats. | Fractional version and overflow refuse. |
| CF-07 | `encoding/canonical` | Generic canonical primitives only; ledger owns historical commitment schema and ordering. | Equivalent decimal spellings follow the selected encoding version; historical bytes remain unchanged. |
| CF-08 | `cryptography/digest` | Reviewed digest primitives and algorithm identifiers; no key custody or ledger proof authority. | Unknown algorithm refuses; no silent downgrade. |
| CF-09 | `monetary/validation` | Separate internal precision from versioned journal interchange six-place representability; reject excess nonzero digits at that boundary. | 0.0000001 remains representable internally but fails current journal interchange. |
| CF-10 | `foundation/errors` | Typed malformed, incompatible, unsupported, resource-exhausted and inexact outcomes; no default-zero coercion. | Missing amount differs from zero. |


## Batch 2 — cross-component integration controls

- B2-01: Common root owns exact numerical operations and typed errors. Currency, Units and Calendar consume these primitives; no reverse specialist dependency in the root primitive layer. Semantic prerequisites do not approve Cargo edges.
- B2-02: Currency identity and settlement quantum are distinct from Money precision; ledger validates declared currency evidence and journal interchange, Banking approves rates and Accounting determines recognition.
- B2-03: Units supplies dimensional compatibility and conversion evidence; Commodities supplies reference identity, Catalogue commercial products and Inventory stock facts. No implicit conversion of quantity to money.
- B2-04: Calendar supplies versioned dates and day-count fractions; Runtime supplies clocks and scheduling; Accounting owns periods; ledger binds temporal evidence. Financial Mathematics and Actuarial consume declared conventions, never duplicate them.
- B2-05: Market Data owns observation semantics, not approved rates; Valuation consumes versioned currency, quantity and date evidence. No network fetch inside pure calculation.
- B2-06: Internationalisation formats values without changing canonical identity or precision. Jurisdiction and Standards supply versioned reference evidence, not executable accounting policy.
- B2-07: Preserve historical bytes, reject malformed new input, distinguish unknown evidence from zero. All migrations require consumer equivalence and independent verification.
- B2-08: No new ledger amendment identified by these proposed contracts. Existing six-decimal interchange and ADR packaging constraints remain controlling. No source execution or physical module approval.

## Batch 2 — collective traceability

| Component | Contract IDs | Direct master findings retained in its document |
|---|---|---|
| Common root | CF-01, CF-02, CF-03, CF-04, CF-05, CF-06, CF-07, CF-08, CF-09, CF-10 | OVL-058, OVL-069, OVL-082, OVL-088, OVL-093, OVL-144, OVL-145, OVL-155, OVL-171, OVL-174, OVL-184, OVL-204, OVL-205, OVL-213, OVL-245, OVL-255, OVL-265 |
| currency | CU-01, CU-02, CU-03, CU-04, CU-05, CU-06 | OVL-052, OVL-057, OVL-066, OVL-107, OVL-122, OVL-129, OVL-200 |
| units | UN-01, UN-02, UN-03, UN-04, UN-05, UN-06 | OVL-055, OVL-079, OVL-107 |
| calendar | CA-01, CA-02, CA-03, CA-04, CA-05, CA-06, CA-07 | OVL-053, OVL-057, OVL-068, OVL-107, OVL-112, OVL-120, OVL-228, OVL-234, OVL-243 |

Direct finding retention is not individual closure. Indirect screening of remaining 240 findings and original specialist recovery remain pending.

## Batch 3 — collective reference controls

- B3-01: All four reference components use stable typed identities and immutable edition references. Common root owns generic identifiers, intervals, exact numbers and digest primitives; no duplicate primitive types.
- B3-02: Reference Data acquires, distributes and caches datasets; Common defines their semantic validation. Authenticity and trust decisions remain with authorized external owners. Offline missing or stale evidence is explicit, never fabricated.
- B3-03: Jurisdiction describes authority and adoption evidence; Standards describes framework editions; Taxation, Compliance and Accounting decide applicability and recognition. No statutory defaults or executable policy engine in Common.
- B3-04: Classification maps reference concepts; Accounting owns account classification and chart decisions. A crosswalk is evidence, not an authorization to reclassify committed entries.
- B3-05: Internationalisation is a presentation and explicit input-parsing boundary; canonical serialization and ledger commitment are locale-independent. Currency and Calendar retain semantic authority.
- B3-06: Reference editions may be superseded, never destructively rewritten. Effective time and recorded time remain distinct. Historical lookup requires the originally bound edition or explicit unavailable evidence.
- B3-07: Semantic prerequisites do not approve Cargo dependencies. Root primitives cannot depend on specialist modules; shared reference contracts must not create mutual imports.
- B3-08: All tests below are proposed acceptance obligations, not executed results. No ledger amendment is proposed; XO-48, XO-50, XO-51, XO-59 boundaries must be checked against the retained ledger register. Original specialist documents remain missing; no replacement approval.

## Batch 3 — collective ownership register

| Component | Contract count | Ledger boundary |
|---|---:|---|
| jurisdiction | 7 | XO-48 |
| classification | 7 | XO-50 |
| standards | 7 | XO-51 |
| internationalisation | 8 | XO-59 |

The root owns generic primitives only; specialist reference semantics remain in their respective components. All four expansions are working supplements.


## Batch 4 — collective economic semantics controls

- B4-01: Commodity identity, instrument identity, agreement revision and occurrence identity are distinct typed references. Common root owns generic identity primitives; no duplicate Money or Quantity representation.
- B4-02: Commodities owns grades and reference specifications; Catalogue owns commercial products, Inventory owns stock, Logistics owns delivery execution and Costing owns cost assignment.
- B4-03: Financial Instruments owns typed instrument terms; Contracts owns generic agreement terms. Instrument-specific terms reference agreement revisions without duplicating generic obligations or introducing reciprocal dependencies.
- B4-04: Domain Contracts owns lifecycle and enforceability workflows; Investment owns holdings; Accounting owns classification, recognition and measurement policy. Common structural validation is not a business approval.
- B4-05: Economic Events represents occurrences, not transport messages or journal entries. Platform Events owns delivery; Application orchestrates; ledger-core owns operation equivalence and commitment evidence.
- B4-06: Market Data observations and Valuation results reference immutable terms, grade, currency, quantity and calendar editions. No network acquisition, pricing engine or implicit currency conversion in these four components.
- B4-07: Preserve exact decimals and rational quantities, distinguish unknown from zero, retain historical evidence and explicit uncertainty. Six-decimal journal interchange remains a separate existing boundary.
- B4-08: Proposed module families and semantic prerequisites are not approved Cargo edges or physical files. No ledger amendment is identified by this batch; original specialist recovery, indirect master screening and executable qualification remain pending.

## Batch 4 — collective ownership register

| Component | Contracts | Ledger boundary |
|---|---|---|
| commodities | 7 | XO-47 |
| financial_instruments | 9 | XO-45 |
| contracts | 7 | XO-57 |
| economic_events | 7 | XO-56 |

Semantic prerequisites: root primitives → specialist reference definitions → commodity and agreement terms → instrument terms → economic occurrence references. This is an illustrative ordering, not a complete dependency graph; occurrence references must not introduce reverse imports.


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

### Batch 5 ownership register


#### financial_math

- B5-FINANCIAL_MATH-01: `rates/conventions/` — Typed nominal, effective, simple and continuous rates; explicit compounding frequency, day-count and sign domain. Acceptance: Convert nominal to effective and back within declared enclosure; reject invalid frequency. Master: OVL-048,151.
- B5-FINANCIAL_MATH-02: `time_value/discounting/` — Discount and accumulation factors with dated cash flows, explicit valuation date and Calendar fractions; negative rates permitted within mathematical domain. Acceptance: Zero rate gives unit factor; reject nonpositive base for unsupported fractional powers. Master: OVL-048,070.
- B5-FINANCIAL_MATH-03: `cash_flows/present_value/` — Pure NPV and future value; preserve currency identity and timing; consume supplied curves, never fetch rates. Acceptance: Mixed currencies rejected without explicit conversion evidence; empty schedule distinguished from absent. Master: OVL-048,068.
- B5-FINANCIAL_MATH-04: `solvers/irr/` — Root isolation over declared admissible domain; return certified roots, ambiguity, no root or unresolved search; never claim global completeness from finite sampling. Acceptance: Cash flows -100,230,-132 at equal intervals yield 10% and 20% roots; do not silently select one. Master: OVL-049.
- B5-FINANCIAL_MATH-05: `schedules/amortisation/` — Pure principal/interest schedule arithmetic with explicit payment timing and residual allocation; no loan lifecycle. Acceptance: Principal reductions sum to original principal less terminal balance; final rounding residual explicit. Master: OVL-070,151.
- B5-FINANCIAL_MATH-06: `curves/interpolation/` — Reusable discount curve interpolation with explicit extrapolation and knot conventions; Market Data owns observations. Acceptance: Exact knot recovery; reject missing extrapolation policy. Master: OVL-151.
- B5-FINANCIAL_MATH-07: `numerical/transcendentals/` — Delegate generic decimal exp/log/power and interval arithmetic to Common root; finance owns financial domains and conventions only. Acceptance: Nonterminating or irrational output has enclosure and algorithm version; budget exhaustion is typed failure. Master: OVL-116,187.
- B5-FINANCIAL_MATH-08: `sensitivity/derivatives/` — Pure duration, convexity and sensitivity primitives with defined perturbation and units; specialist valuation owns model application. Acceptance: Analytic and finite-difference estimates agree within certified tolerance where differentiable. Master: OVL-151.
- B5-FINANCIAL_MATH-09: `results/quantisation/` — Return unquantised result or certified enclosure plus provenance; explicit monetary quantisation only when authorised. Acceptance: If enclosure crosses a rounding boundary, refine or refuse; no invented exact amount. Master: OVL-150,187.

#### statistics

- B5-STATISTICS-01: `probability/weights/` — Exact rational or decimal probability weights; distinguish probability from frequency and missing values. Acceptance: Reject negative weights or sum unequal to one unless explicit normalisation is requested and recorded. Master: OVL-050,150.
- B5-STATISTICS-02: `descriptive/moments/` — Exact weighted sums and rational moments where possible; explicit sample versus population variance. Acceptance: Constant sample variance zero; insufficient degrees of freedom is failure, not zero. Master: OVL-038.
- B5-STATISTICS-03: `ranking/quantiles/` — Versioned rank, tie and quantile conventions with exact ordering and explicit interpolation. Acceptance: Percentiles bounded 0–100; permutation invariant under declared tie policy. Master: OVL-038.
- B5-STATISTICS-04: `distributions/continuous/` — Normal and other reusable distribution primitives with decimal certified approximations, explicit tails and support. Acceptance: CDF monotone, bounded and symmetric for normal; tail error included. Master: OVL-050,051.
- B5-STATISTICS-05: `distributions/discrete/` — Exact finite probability mass and rational combinatorics; bounded tail truncation for infinite support. Acceptance: Mass sums to one or remaining tail bound is reported. Master: OVL-150.
- B5-STATISTICS-06: `estimation/regression/` — Pure estimation with missing-data policy, rank deficiency detection, units and uncertainty; no business forecast decisions. Acceptance: Singular design matrix returns diagnostic; no arbitrary coefficient default. Master: OVL-029,067.
- B5-STATISTICS-07: `forecasting/time_series/` — Reusable versioned methods with ordered observations, horizon, seasonality and training cutoff; no future-data leakage. Acceptance: Holdout evaluation excludes future observations; gaps handled by explicit policy. Master: OVL-029,067,068.
- B5-STATISTICS-08: `sampling/reproducibility/` — Explicit seed, algorithm version and deterministic stream partitioning; no implicit entropy; distinguish simulation from proof. Acceptance: Same seed and indexed stream produce identical samples across supported platforms. Master: OVL-077,150.
- B5-STATISTICS-09: `uncertainty/intervals/` — Distinguish numerical error, sampling uncertainty and model uncertainty; preserve confidence method and assumptions. Acceptance: No confidence interval presented as guaranteed numerical enclosure. Master: OVL-062,077.
- B5-STATISTICS-10: `aggregation/scenarios/` — Pure expected value and scenario aggregation; Risk owns scenarios and impairment models. Acceptance: Zero outcome retained; missing scenario rejected; exact weighted sum conserved. Master: OVL-150.

#### actuarial

- B5-ACTUARIAL-01: `assumptions/editions/` — Versioned mortality, morbidity, lapse, expense and demographic assumptions with population, period and provenance. Acceptance: Missing assumption fails; zero is valid only where supported. Master: OVL-018.
- B5-ACTUARIAL-02: `life_tables/validation/` — Age and duration indexed probability tables, explicit interpolation and terminal age policy; no fixed universal age limit. Acceptance: Reject invalid probabilities and uncovered ages; preserve historical table version. Master: OVL-018.
- B5-ACTUARIAL-03: `survival/transitions/` — Survival and competing decrement primitives with explicit conditional probabilities and transition timing. Acceptance: Survival nonincreasing; mutually exclusive transition mass conserved. Master: OVL-018.
- B5-ACTUARIAL-04: `cash_flows/contingencies/` — Pure probability-weighted contingent cash flows; Financial Math owns discounting and Statistics owns probability algorithms. Acceptance: Certain survival reduces to ordinary dated cash flow; no duplicate discount engine. Master: OVL-018.
- B5-ACTUARIAL-05: `annuities/life_contingent/` — Reusable life-contingent annuity and benefit factors with timing and joint-life dependence explicit. Acceptance: Single-payment case equals discounted survival-weighted benefit; independence never assumed silently. Master: OVL-018.
- B5-ACTUARIAL-06: `models/projection/` — Generic cohort and state projection contracts; Insurance/Pensions own member facts, specialist Calculations own approved measurement models. Acceptance: Population flow reconciles entrants, exits and survivors; no invented member data. Master: OVL-018.
- B5-ACTUARIAL-07: `experience/assumption_changes/` — Pure observed-versus-expected comparisons and versioned assumption change evidence; Statistics owns estimation. Acceptance: Actual return zero remains zero, not absent; old results reproducible under old assumptions. Master: OVL-018.
- B5-ACTUARIAL-08: `results/assurance/` — Return model version, assumptions, numerical bounds and limitations; no reserve approval or accounting recognition. Acceptance: Incomplete assumption set cannot be certified; changed assumptions produce new evidence. Master: OVL-018.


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

### valuation — proposed module responsibilities

- **B6-VALUATION-01**: `methods/registry/` — Versioned method identifiers, applicability, required inputs and model ownership; no dynamic unreviewed formula execution. Acceptance: Unknown method fails rather than defaulting to a preferred method. Master anchors: OVL-187, OVL-151.
- **B6-VALUATION-02**: `inputs/evidence/` — Bind measurement subject, date, currency, unit, observations, assumptions and source editions. Acceptance: Missing price cannot become zero; incompatible units rejected. Master anchors: OVL-080, OVL-151.
- **B6-VALUATION-03**: `approaches/market/` — Generic comparable-price and adjustment contracts; preserve source and adjustment evidence, no universal comparability assumptions. Acceptance: Unadjusted identical quote reproduces price; absent comparability evidence remains unqualified. Master anchors: OVL-050, OVL-151.
- **B6-VALUATION-04**: `approaches/income/` — Delegate discounting and cash-flow arithmetic to Financial Math; specify terminal value, timing and scenario assumptions. Acceptance: Zero terminal value is explicit; missing terminal assumption fails; no duplicate NPV. Master anchors: OVL-048, OVL-116.
- **B6-VALUATION-05**: `approaches/cost/` — Generic replacement-cost and disposal-cost arithmetic with supplied evidence; Costing and Assets own business inputs. Acceptance: Reject missing cost; distinguish gross and net amounts; no invented depreciation. Master anchors: OVL-080, OVL-148.
- **B6-VALUATION-06**: `pricing/options/` — Canonical reusable pricing interface with model assumptions and Greeks units; Statistics owns distributions and Financial Math owns discounting; specialist model relocation requires approval. Acceptance: At expiry use contractual payoff; reject unsupported model domain; benchmark against independent decimal reference. Master anchors: OVL-050, OVL-051.
- **B6-VALUATION-07**: `measurement/hierarchy/` — Represent observable and unobservable input evidence and measurement hierarchy; Accounting owns applicable standards classification and recognition. Acceptance: An unobservable significant input cannot be hidden by an observable quote; no automatic compliance claim. Master anchors: OVL-151, OVL-187.
- **B6-VALUATION-08**: `measurement/recoverable/` — Generic evidenced value-in-use and fair-value-less-disposal-cost results; Accounting owns impairment decisions and Group Accounting allocation. Acceptance: Missing alternative is not zero; no goodwill allocation in Common. Master anchors: OVL-148, OVL-080.
- **B6-VALUATION-09**: `uncertainty/sensitivity/` — Separate numerical enclosure, market uncertainty and model sensitivity; delegate generic statistics and derivative algorithms. Acceptance: Sensitivity has units and perturbation basis; confidence interval is not numerical proof. Master anchors: OVL-050, OVL-151.
- **B6-VALUATION-10**: `results/quantisation/` — Return currency-tagged estimate, numerical bounds, method and evidence references; explicit quantisation only under supplied policy. Acceptance: Refine or refuse when enclosure crosses rounding boundary; no silent six-place rounding. Master anchors: OVL-187, OVL-048.
- **B6-VALUATION-11**: `history/reproduction/` — Pin all inputs, method and algorithm versions, precision and reference editions; preserve old results and issue new revisions. Acceptance: Reproduce pinned result offline; missing historical algorithm or evidence yields unverified status. Master anchors: OVL-151, OVL-187.

All 17 components now have initial detailed expansions; collective qualification remains pending.


## Collective reconciliation batch 7 — Indirect master findings, tranche 1

40 of 240 indirect findings individually assessed. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-001 — Identity duplicate designs

- Common interfaces: common.
- Proposed obligation: Use shared opaque party/operator identifiers with distinct typed contexts; never infer authentication from an economic party ID.
- External ownership and acceptance: Identity owns authentication and party mapping; test that a party ID alone cannot authenticate.
- Original master acceptance: One canonical domain design preserves unique requirements; no domain identity authentication engine.

#### OVL-002 — Payroll and HR

- Common interfaces: units, calendar, common.
- Proposed obligation: Represent leave quantities and dated remuneration inputs without implicit unit conversion.
- External ownership and acceptance: HR owns enrolment and leave; Payroll owns valuation; test hours versus days with explicit conversion evidence.
- Original master acceptance: One enrolment and leave authority; monetary payroll consumes verified facts.

#### OVL-003 — Tax obligations

- Common interfaces: currency, calendar, jurisdiction, common.
- Proposed obligation: Supply dated currency and jurisdiction references and exact amounts for statutory versus posted reconciliation.
- External ownership and acceptance: Taxation owns obligations; Accounting owns recognition; test reversal and effective-date mismatch without netting away differences.
- Original master acceptance: Reconcile statutory and posted balances with effective dates, reversals and provenance.

#### OVL-004 — Procurement and Purchases

- Common interfaces: contracts, economic_events, common.
- Proposed obligation: Supply agreement revision and fulfilment occurrence references with stable identifiers.
- External ownership and acceptance: Procurement/Purchases/Contracts/Payables/Inventory retain lifecycles; test distinct order and receipt identities.
- Original master acceptance: One order lifecycle and explicit fulfilment contracts.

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

#### OVL-008 — Equity and Ownership

- Common interfaces: financial_instruments, contracts, common.
- Proposed obligation: Represent instrument terms and legal-interest references separately.
- External ownership and acceptance: Ownership and Equity own registers; test issuance ID differs from ownership ID.
- Original master acceptance: One ownership register and linked issuance facts.

#### OVL-009 — Partnerships and Ownership

- Common interfaces: contracts, common.
- Proposed obligation: Represent agreement revision and exact capital allocation inputs.
- External ownership and acceptance: Partnerships/Ownership/Accounting own lifecycle and balances; test amendment preserves prior terms.
- Original master acceptance: No competing legal ownership or recognised capital balances.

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

#### OVL-012 — Bank reconciliation

- Common interfaces: common, currency, calendar.
- Proposed obligation: Supply exact comparison and explicit tolerance primitives with dated currency context.
- External ownership and acceptance: Bank reconciliation owns matching; test tolerance does not authorize cross-currency equality.
- Original master acceptance: One matching authority, explicit tolerances, complete scoped data and historical migration.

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

#### OVL-015 — Finance and Treasury

- Common interfaces: financial_math, common.
- Proposed obligation: Provide generic funding mathematics without planning or operational state.
- External ownership and acceptance: Finance and Treasury retain distinct decisions; test scenario result cannot authorize funding.
- Original master acceptance: Distinct planning and operational funding contracts.

#### OVL-016 — Insurance and Pensions

- Common interfaces: actuarial, contracts, common.
- Proposed obligation: Provide versioned contingent assumptions and entitlement references.
- External ownership and acceptance: Insurance/Pensions own entitlement state; test same reference does not duplicate entitlement.
- Original master acceptance: Explicit pension insurance integration without duplicate entitlement records.

#### OVL-017 — Finance insurance claims

- Common interfaces: contracts, common.
- Proposed obligation: Represent settlement terms and evidence without claim state.
- External ownership and acceptance: Insurance owns claims; test missing settlement terms cannot become verified.
- Original master acceptance: No competing claim register or unverified settlement terms.

#### OVL-019 — Compliance risk register

- Common interfaces: statistics, common.
- Proposed obligation: Supply explicit scoring inputs and versioned numerical methodology only.
- External ownership and acceptance: Risk owns register and scoring policy; test missing input is not zero risk.
- Original master acceptance: One risk register and versioned scoring policy.

#### OVL-020 — Audit and Compliance

- Common interfaces: standards, jurisdiction, common.
- Proposed obligation: Provide versioned references and typed evidence identifiers.
- External ownership and acceptance: Audit/Compliance own assessments; test empty evidence cannot establish compliance.
- Original master acceptance: No fabricated compliance from empty assessments; independent evidence retained.

#### OVL-021 — Audit and Security evidence

- Common interfaces: common.
- Proposed obligation: Supply typed digest and provenance reference primitives, not security verification policy.
- External ownership and acceptance: Audit/Security own evidence verification; test digest alone cannot establish authorization.
- Original master acceptance: Typed evidence provenance and independent verification; verify persistence overlap.

#### OVL-022 — Sovereign treasury

- Common interfaces: financial_instruments, jurisdiction, common.
- Proposed obligation: Represent sovereign instrument terms and issuer jurisdiction.
- External ownership and acceptance: Treasury owns debt register; test issuer reference does not establish debt balance.
- Original master acceptance: No competing sovereign debt or fiscal register.

#### OVL-023 — Fund accounting

- Common interfaces: contracts, classification, common.
- Proposed obligation: Represent restrictions and fund classification references.
- External ownership and acceptance: Accounting owns recognized balances; test restriction revision does not rewrite history.
- Original master acceptance: One recognised fund balance; migrate restrictions and historical transactions.

#### OVL-024 — NPO budgets

- Common interfaces: common.
- Proposed obligation: Provide exact amounts and identifiers only; no budget state.
- External ownership and acceptance: Budgeting owns budgets; test Common exposes no budget writer.
- Original master acceptance: One budget authority.

#### OVL-025 — NPO assurance

- Common interfaces: common, standards.
- Proposed obligation: Provide evidence references and standard editions only.
- External ownership and acceptance: Audit owns assurance lifecycle; test reference alone cannot certify a control.
- Original master acceptance: No competing audit or control lifecycle.

#### OVL-026 — NPO projects

- Common interfaces: common.
- Proposed obligation: Provide distinct programme/project identifiers and relationship references.
- External ownership and acceptance: Project owners retain state; test linked IDs do not imply identical entities.
- Original master acceptance: Linked programme/project identities and no duplicate project state.

#### OVL-027 — NPO volunteers

- Common interfaces: common, calendar.
- Proposed obligation: Provide opaque volunteer reference and dated service facts.
- External ownership and acceptance: HR/NPO own identity and service history; test Common stores no volunteer register.
- Original master acceptance: Single volunteer identity and service history.

#### OVL-028 — NPO statements and assets

- Common interfaces: common, valuation.
- Proposed obligation: Provide exact measurement results and provenance, not statements or balances.
- External ownership and acceptance: Accounting/Assets own facts; test absent measurement cannot become zero balance.
- Original master acceptance: Statements derive from recognised facts and reconcile; no fabricated balances.

#### OVL-030 — Automation and Workflow

- Common interfaces: common, economic_events.
- Proposed obligation: Provide operation identifiers and occurrence references, not execution receipts.
- External ownership and acceptance: Automation/Workflow own execution; test occurrence alone cannot certify compensation.
- Original master acceptance: Actual execution evidence; no simulated compensation success.

#### OVL-031 — Budget profit and loss

- Common interfaces: common, financial_math, calendar.
- Proposed obligation: Represent dated scenarios and exact assumptions separately from observed facts.
- External ownership and acceptance: Budgeting owns forecasts; test scenario cannot be presented as actual.
- Original master acceptance: Actuals and forecasts clearly separated; applicable tax assumptions explicit.

#### OVL-032 — Discounts and pricing

- Common interfaces: common, financial_math.
- Proposed obligation: Provide exact percentage and rounding primitives.
- External ownership and acceptance: Pricing/Invoicing own promotion policy; test discount quantisation preserves explicit residual.
- Original master acceptance: One promotion policy with exact invoice application.

#### OVL-034 — Departmental accounting

- Common interfaces: classification, common.
- Proposed obligation: Provide hierarchy reference and exact allocation primitives.
- External ownership and acceptance: Department owner owns hierarchy; test Common does not maintain department state.
- Original master acceptance: One hierarchy and one allocation authority.

#### OVL-035 — Department allocation

- Common interfaces: common, units.
- Proposed obligation: Provide exact weighted allocation with validated drivers and conservation.
- External ownership and acceptance: Costing/Accounting/ledger own application and commitment; test zero total driver fails and residual conserved.
- Original master acceptance: Conserve totals, validate drivers, prevent duplicate allocation and require commitment evidence.

#### OVL-036 — Backup placeholder

- Common interfaces: common.
- Proposed obligation: Provide digest and byte encoding primitives only.
- External ownership and acceptance: Recovery/Database own restoration; test metadata digest alone cannot prove restored bytes.
- Original master acceptance: Restore verified bytes and financial integrity; no metadata-only success.

#### OVL-037 — ETL placeholder

- Common interfaces: common.
- Proposed obligation: Provide typed parse errors and identifiers, not ETL execution.
- External ownership and acceptance: Data owns ETL; test parse success cannot certify job completion.
- Original master acceptance: Completion requires actual processed records and execution evidence.

#### OVL-039 — Environmental financial boundaries

- Common interfaces: units, common.
- Proposed obligation: Provide exact environmental quantities and monetary representation separately.
- External ownership and acceptance: Environmental/Accounting own facts and recognition; test emissions units cannot be added to money.
- Original master acceptance: No competing recognised balances.

#### OVL-040 — Bad debts

- Common interfaces: common, economic_events.
- Proposed obligation: Provide opaque operation identity and occurrence references.
- External ownership and acceptance: Receivables/Accounting/ledger own writeoff and commitment; test distinct same-day operations remain distinct.
- Original master acceptance: Operation identity not debtor/day; verified writeoff and recovery commitment.

#### OVL-041 — Doubtful debts

- Common interfaces: statistics, classification, common.
- Proposed obligation: Provide versioned grade references and explicit estimation assumptions.
- External ownership and acceptance: Receivables/Risk/Accounting own allowance policy; test unknown grade is not zero allowance.
- Original master acceptance: Versioned assumptions, explicit grade transitions and reconciled allowance.

#### OVL-042 — Billing and entitlements

- Common interfaces: contracts, common.
- Proposed obligation: Provide typed agreement terms and exact price primitives.
- External ownership and acceptance: Billing/Monetization own distinct subscriptions; test customer contract cannot confer platform entitlement.
- Original master acceptance: Separate customer subscriptions from platform subscriptions; actual plan terms used.

#### OVL-043 — POS commitment

- Common interfaces: common.
- Proposed obligation: Provide operation identifiers and exact monetary primitives, not settlement success.
- External ownership and acceptance: POS/Accounting/ledger own commitment evidence; test identifier alone cannot prove posting.
- Original master acceptance: No success without verified financial commitment; no custody or direct money transfer.

#### OVL-044 — Multimodal and Documents

- Common interfaces: common.
- Proposed obligation: Provide digest and provenance references without document lifecycle.
- External ownership and acceptance: Documents owns lifecycle; test recognition evidence remains linked to original bytes.
- Original master acceptance: One document lifecycle with traceable recognition evidence.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-045 — Multimodal and Intelligence

- Common interfaces: common, statistics.
- Proposed obligation: Represent extraction provenance and uncertainty separately from observed facts.
- External ownership and acceptance: Multimodal and Intelligence own recognition; reject fabricated confidence and unverified extracted amounts.
- Original master acceptance: Actual recognition and provenance; no fabricated confidence.

#### OVL-046 — Trade boundaries

- Common interfaces: jurisdiction, commodities, contracts.
- Proposed obligation: Supply origin jurisdiction, commodity identity and agreement references.
- External ownership and acceptance: Trade owns customs; test origin differs from dispatch jurisdiction without creating orders.
- Original master acceptance: No duplicate order or shipment authority.

#### OVL-047 — Trade finance

- Common interfaces: financial_instruments, contracts, statistics.
- Proposed obligation: Supply versioned instrument terms and risk inputs.
- External ownership and acceptance: Finance and Risk own decisions; test instrument status cannot prove settlement.
- Original master acceptance: Versioned terms and risk methodology; no status-only settlement.

#### OVL-059 — Consolidation

- Common interfaces: common, currency, standards.
- Proposed obligation: Supply exact aggregation and dated currency and standard references.
- External ownership and acceptance: Group Accounting owns consolidation; test elimination residuals and absent control evidence.
- Original master acceptance: No fabricated parent/subsidiary facts; reconcile elimination and consolidation.

#### OVL-060 — Partnership calculations

- Common interfaces: common, contracts, financial_math.
- Proposed obligation: Supply exact allocation and valuation primitives with agreement revision.
- External ownership and acceptance: Partnerships owns lifecycle; test buyout consideration differs from profit allocation.
- Original master acceptance: Preserve distinct buyout and profit allocation semantics.

#### OVL-061 — Group tax

- Common interfaces: jurisdiction, calendar, standards.
- Proposed obligation: Supply dated jurisdiction and legislation references.
- External ownership and acceptance: Taxation owns determination; test different effective editions without duplicate tax computation.
- Original master acceptance: One tax determination with jurisdiction and effective dates.

#### OVL-063 — Labour variance

- Common interfaces: units, common.
- Proposed obligation: Supply exact labour quantities and signed differences.
- External ownership and acceptance: Variance owns formula; test hours versus output-scaled standards and component reconciliation.
- Original master acceptance: Explicit sign convention and output-scaled standards; reconcile components.

#### OVL-064 — Target costing

- Common interfaces: common, financial_math.
- Proposed obligation: Supply exact subtraction and explicit precision for target-cost inputs.
- External ownership and acceptance: Cost Accounting owns target-cost method; test infeasible target is not silently clamped.
- Original master acceptance: Exact amounts and evidence-based feasibility.

#### OVL-065 — Foreign operation translation

- Common interfaces: currency, calendar, common.
- Proposed obligation: Supply dated rate evidence and exact conversion primitives.
- External ownership and acceptance: Group Accounting owns translation; test rate orientation and preserve translation versus remeasurement distinction.
- Original master acceptance: Distinguish remeasurement from translation; complete CTA reconciliation.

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

#### OVL-073 — Financial ratios

- Common interfaces: financial_math, common.
- Proposed obligation: Supply exact ratio primitives and explicit undefined outcomes.
- External ownership and acceptance: Ratios Statements owns metric definitions; test missing EBIT cannot become zero.
- Original master acceptance: Missing, undefined and estimated values distinguished; no fabricated EBIT or market cap.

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

#### OVL-083 — Accounting record authority

- Common interfaces: common.
- Proposed obligation: Supply single exact Money and opaque operation identity.
- External ownership and acceptance: Accounting and ledger own recognition and validation; test Common has no journal writer.
- Original master acceptance: Balanced statements including period profit; all writers enforce invariants and idempotency.

#### OVL-084 — Misplaced ledger analytics

- Common interfaces: common, statistics.
- Proposed obligation: Supply exact arithmetic and statistical primitives only.
- External ownership and acceptance: Analytics owns metrics; test analytical output cannot substitute for ledger validation.
- Original master acceptance: No defective analytical validator used for commitment; correct metrics.

#### OVL-085 — Ageing duplication

- Common interfaces: calendar, common.
- Proposed obligation: Supply interval boundary and exact amount primitives.
- External ownership and acceptance: Payables and Receivables own ageing; test boundary dates belong to exactly one bucket.
- Original master acceptance: No overlapping buckets; reconcile total overdue amounts.

#### OVL-086 — Integrity checks

- Common interfaces: common.
- Proposed obligation: Supply exact comparison and digest primitives.
- External ownership and acceptance: Ledger Services and Core own integrity; test tolerance cannot certify unequal authoritative balances.
- Original master acceptance: Exact financial integrity; provenance and snapshot evidence.

#### OVL-087 — Financial lifecycle

- Common interfaces: common.
- Proposed obligation: Supply typed actor, operation and evidence references.
- External ownership and acceptance: Application and Security own enforcement; test identifier cannot establish authenticated approval or commitment.
- Original master acceptance: Posted status requires actual commitment; authenticated actor and delegation evidence.

#### OVL-089 — Hash-chain trust

- Common interfaces: common.
- Proposed obligation: Supply versioned encoding and digest primitives.
- External ownership and acceptance: Ledger Core owns chain schema; test hash validity alone cannot establish checkpoint trust.
- Original master acceptance: Authenticated checkpoints, versioned encoding and recovery evidence.

#### OVL-090 — Reversal interfaces

- Common interfaces: common.
- Proposed obligation: Supply exact signed arithmetic and accumulation.
- External ownership and acceptance: Ledger Core owns reversal predicate; test repeated account aggregation without duplicate reversal authority.
- Original master acceptance: Repeated accounts handled; concurrent duplicate reversal rejected.

#### OVL-091 — Account resolution

- Common interfaces: common.
- Proposed obligation: Supply scoped identifier and cursor primitives without chart state.
- External ownership and acceptance: Ledger Services owns resolution; test no fixed Common chart size limit.
- Original master acceptance: No arbitrary chart truncation; consistent posting eligibility.

#### OVL-092 — Control reconciliation

- Common interfaces: common, classification.
- Proposed obligation: Supply exact comparison and extensible control references.
- External ownership and acceptance: Ledger Services owns reconciliation; test mismatched snapshot versions cannot be silently compared.
- Original master acceptance: Extensible control types and authoritative snapshot comparison.

#### OVL-094 — Authorisation semantics

- Common interfaces: common.
- Proposed obligation: Supply typed evidence and attribute references, not decisions.
- External ownership and acceptance: Application owns enforcement; test untrusted attribute cannot become authoritative through parsing.
- Original master acceptance: Deny and unmet mandatory obligations block protected operations; authoritative attributes only.

#### OVL-095 — Tenancy role authority

- Common interfaces: common.
- Proposed obligation: Supply distinct membership, role and book identifiers.
- External ownership and acceptance: Tenancy and Access Control own grants; test sync identity does not confer membership.
- Original master acceptance: Access works independently of synchronisation.

#### OVL-096 — Event and webhook subscriptions

- Common interfaces: common, economic_events.
- Proposed obligation: Supply canonical byte and digest primitives and occurrence references.
- External ownership and acceptance: Events and Webhooks own delivery; test occurrence identity distinct from delivery identity.
- Original master acceptance: One external delivery lifecycle; preserve shared signing.

#### OVL-097 — Durable events

- Common interfaces: common, economic_events.
- Proposed obligation: Supply operation and event identifiers with versioned encoding.
- External ownership and acceptance: Database and Events own outbox; test identifier cannot prove atomic publication.
- Original master acceptance: Commit and event atomicity; recover delivery after outage; durable acknowledgements.

#### OVL-098 — Socket scalability

- Common interfaces: common.
- Proposed obligation: Supply checked sequence and cursor primitives.
- External ownership and acceptance: Runtime owns backpressure; test cursor scope mismatch and sequence overflow fail explicitly.
- Original master acceptance: Backpressure, reconnect cursors, trusted routing and bounded deduplication semantics.

#### OVL-099 — Alert rules

- Common interfaces: common.
- Proposed obligation: Supply typed comparison primitives without rule evaluator.
- External ownership and acceptance: Automation and Alerts own policy; test comparison success cannot authorize override.
- Original master acceptance: Explicit authorised overrides; no competing rule evaluator.

#### OVL-100 — Notification semantics

- Common interfaces: classification, economic_events.
- Proposed obligation: Supply versioned event taxonomy and occurrence references.
- External ownership and acceptance: Notifications owns communication; test classification does not imply threshold breach.
- Original master acceptance: Correct event classification; domain thresholds not transport policy.

#### OVL-101 — Cache consistency

- Common interfaces: common.
- Proposed obligation: Supply version and scope references for cache keys.
- External ownership and acceptance: Cache owns invalidation; test stale version cannot certify current balance.
- Original master acceptance: Version-aware invalidation and resource budgets; never authoritative balances.

#### OVL-102 — Books migration

- Common interfaces: common, classification.
- Proposed obligation: Supply stable book identifiers and versioned taxonomy references.
- External ownership and acceptance: Books and Tenancy own migration; test taxonomy change preserves identity and historical references.
- Original master acceptance: Preserve IDs, encrypted history and memberships; reconcile Book taxonomy.

#### OVL-103 — Encrypted financial operations

- Common interfaces: common.
- Proposed obligation: Supply canonical encoding and cryptographic primitives only.
- External ownership and acceptance: Security and Sync own key handling; test encrypted envelope acceptance is not financial commitment.
- Original master acceptance: Sync acceptance not financial commitment; no untrusted server key disclosure.

#### OVL-104 — Placeholder OCR

- Common interfaces: common, statistics.
- Proposed obligation: Supply typed parse failures and uncertainty representation.
- External ownership and acceptance: Multimodal owns recognition; test missing confidence cannot default to certainty.
- Original master acceptance: Actual recognition evidence and content validation; no fabricated text or confidence.

#### OVL-106 — Feature availability

- Common interfaces: common.
- Proposed obligation: Supply distinct typed capability and entitlement references.
- External ownership and acceptance: Platform owners decide availability and permission; test entitlement ID cannot prove operational health.
- Original master acceptance: Separate availability, entitlement, permission and actual health.

#### OVL-108 — Runtime extraction and composition roots

- Common interfaces: common.
- Proposed obligation: Supply clock value and error primitives, not execution infrastructure.
- External ownership and acceptance: Runtime owns execution; test injected time produces reproducible pure results without app dependency.
- Original master acceptance: Workspace registers shared runtime only during implementation; dependency graph acyclic; local, sync and cluster preserve common financial semantics and supported profiles.

#### OVL-109 — Admission deadline and cancellation semantics

- Common interfaces: common.
- Proposed obligation: Supply checked duration and deadline arithmetic.
- External ownership and acceptance: Runtime owns admission and cancellation; test elapsed budget exhaustion cannot imply rollback.
- Original master acceptance: Queue plus execution respects one deadline; cancellation before commit is distinguishable from committed or uncertain outcomes; test saturation and cancellation at commit boundaries.

#### OVL-110 — Request versus financial idempotency

- Common interfaces: common.
- Proposed obligation: Supply canonical encoding and opaque operation identity.
- External ownership and acceptance: Application and Database own replay and atomic uniqueness; test semantic input changes are distinguishable across transports.
- Original master acceptance: Retries through different transports do not duplicate financial commitments; crash after commit before response recovers receipt; changed semantic input conflicts; verify all financial writer paths and claim atomicity.

#### OVL-111 — Worker scheduling and distributed run ownership

- Common interfaces: common.
- Proposed obligation: Supply checked fencing sequence and run identifiers.
- External ownership and acceptance: Runtime owns leases and recovery; test run identity alone cannot establish exclusive execution.
- Original master acceptance: Concurrent workers and crash recovery cannot duplicate effects; stale owners fenced; committed actions recovered by operation identity; fault-injection tests cover claim, execution and completion.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-113 — Deployment configuration and resource governance

- Common interfaces: common.
- Proposed obligation: Provide typed configuration values and checked resource quantities.
- External ownership and acceptance: Runtime owns profiles; reject invalid units and missing required values.
- Original master acceptance: Consistent configuration validation, resource-aware profiles, safe startup/shutdown, no accidental store or credential divergence; invalid configuration diagnosed.

#### OVL-114 — Book capability profiles and runtime routing

- Common interfaces: common, classification.
- Proposed obligation: Provide stable capability and book type references.
- External ownership and acceptance: Books and Application own routing; unknown capability cannot grant access.
- Original master acceptance: New capability or Book type does not require duplicating routing policy; unavailable operations explicitly refused; no profile bypasses security; compatibility tests across deployments.

#### OVL-115 — Application composition and calculation surface

- Common interfaces: common, financial_math.
- Proposed obligation: Provide exact typed calculation inputs and results.
- External ownership and acceptance: Application owns composition; verify no reverse dependency from primitives.
- Original master acceptance: Existing calculator routes remain compatible; cross-domain commands use explicit authoritative contracts without domain-to-domain imports.

#### OVL-117 — Automation action binding and enforcement

- Common interfaces: common, economic_events.
- Proposed obligation: Provide distinct operation, actor and occurrence identifiers.
- External ownership and acceptance: Automation owns execution; identifier alone cannot prove authorization.
- Original master acceptance: Every action has typed input, authenticated execution identity, scoped permission, durable operation identity and structured outcome; unsupported actions fail explicitly. Actual enforcement path remains to verify.

#### OVL-118 — Depreciation and period-close ordering

- Common interfaces: calendar, common.
- Proposed obligation: Provide effective dates, intervals and exact amounts.
- External ownership and acceptance: Accounting and Automation own depreciation ordering; test late facts without changing historical dates.
- Original master acceptance: Concurrent and restarted execution cannot close prematurely or duplicate depreciation; late entries follow authorised reopening or adjustment policy; reporting remains continuously available. Actual scheduler ordering unverified.

#### OVL-119 — Standard rule installation identity and concurrency

- Common interfaces: common.
- Proposed obligation: Provide stable template identity distinct from display name and revision.
- External ownership and acceptance: Automation owns installation; rename preserves identity and does not imply installation success.
- Original master acceptance: Concurrent initialisation creates one rule per template identity; renaming does not recreate defaults; user changes preserved; template upgrades explicit. Underlying uniqueness not yet verified.

#### OVL-121 — Application design authority and historical baseline

- Common interfaces: common.
- Proposed obligation: Maintain versioned primitive contracts and distinguish proposed interfaces from implemented ones.
- External ownership and acceptance: Application owns composition; compare baseline and reject unsupported compatibility claims.
- Original master acceptance: Both designs agree on package boundaries, commitment evidence and migration sequence; proposed modules distinguished from implemented modules.

#### OVL-123 — Book ownership and storage scope

- Common interfaces: common.
- Proposed obligation: Provide distinct book and actor identifiers with explicit scope.
- External ownership and acceptance: Tenancy and Database own access and storage; identifier equality cannot confer membership.
- Original master acceptance: Two authorised members see the same authoritative Book facts where policy permits; revoked and cross-Book callers cannot access them; user-private records remain private. Verify all shared-record callers.

#### OVL-124 — Journal persistence versus financial validation

- Common interfaces: common.
- Proposed obligation: Provide exact Money and canonical byte and digest primitives.
- External ownership and acceptance: Ledger Core and Database own validation and commitment; reject rounded balance equivalence.
- Original master acceptance: Prove every reachable financial writer validates exact balanced lines, authorised accounts and canonical hash before commit; concurrent append and failure injection demonstrate no partial writes or forks.

#### OVL-125 — Backend selection and legacy file safety

- Common interfaces: common.
- Proposed obligation: Provide typed backend reference and explicit configuration errors where shared.
- External ownership and acceptance: Runtime and Database own selection; missing configuration cannot silently select another store.
- Original master acceptance: All cooperating processes open the same intended backend; test separate processes, crash durability, failed writes, migration and recovery. Confirm actual local engine selection before removing legacy support.

#### OVL-126 — Schema migration and recovery authority

- Common interfaces: common.
- Proposed obligation: Provide checked schema version and digest primitives.
- External ownership and acceptance: Database owns migration; unknown versions must not be interpreted as current.
- Original master acceptance: Test upgrade, interruption, unsupported schema, backup restoration and data-preserving recovery; rollback must not silently destroy financial history.

#### OVL-127 — Portable dump and record registry

- Common interfaces: common, currency.
- Proposed obligation: Provide lossless decimal encoding and versioned currency identity.
- External ownership and acceptance: Database owns restoration; round trip historical amounts without precision loss.
- Original master acceptance: Round-trip all supported kinds and edges, including unknown-version handling, exact money, protected journal history and encrypted content; prove completeness and atomic restoration.

#### OVL-128 — Gateway authentication parity and route exemptions

- Common interfaces: common.
- Proposed obligation: Provide strict identifier parsing without authentication decisions.
- External ownership and acceptance: Gateway and Application own enforcement; malformed identifiers fail without granting access.
- Original master acceptance: Test protected routes with lookalike prefixes, malformed manifests, forged headers, revoked membership and equivalent local/cluster decisions. No bypass is asserted without route reachability evidence.

#### OVL-130 — Stored response evidence versus request echo

- Common interfaces: common.
- Proposed obligation: Provide distinct request and evidence reference types.
- External ownership and acceptance: Database owns persisted outcomes; request echo cannot construct durable evidence.
- Original master acceptance: Simulate omitted persisted fields and failed/partial writes; response cannot claim a field was stored or a financial operation committed without authoritative evidence.

#### OVL-131 — Compose deployment store drift

- Common interfaces: common.
- Proposed obligation: Provide typed deployment and store references only if shared.
- External ownership and acceptance: Infrastructure owns configuration; matching labels cannot prove shared storage.
- Original master acceptance: All supported deployment profiles share the intended store; no silent fallback or split Books; integration startup and posting/recovery tests pass.

#### OVL-132 — Network policy flow completeness

- Common interfaces: common.
- Proposed obligation: No network policy engine or connectivity inference belongs in Common.
- External ownership and acceptance: Infrastructure owns flows; verify Common remains independent of network policy.
- Original master acceptance: Rendered policies permit required flows and deny unrelated flows in a policy-enforcing cluster; external policies and CNI behaviour must be verified before declaring an outage.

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

#### OVL-136 — Immutable release and supply-chain authority

- Common interfaces: common.
- Proposed obligation: Provide algorithm-tagged digest and version primitives.
- External ownership and acceptance: Release tooling owns provenance verification; digest alone cannot prove trusted origin.
- Original master acceptance: Release manifests identify immutable digests and provenance; rollback restores verified release; no mutable production tags; dependency and image verification evidence retained.

#### OVL-137 — Worker liveness and distributed execution

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked durations and occurrence identity.
- External ownership and acceptance: Runtime owns leases and recovery; elapsed time cannot prove exclusive execution.
- Original master acceptance: Stalled worker detected; restart and overlapping workers cannot duplicate financial effects; missed occurrences recover under explicit policy.

#### OVL-138 — Health and readiness contract

- Common interfaces: common.
- Proposed obligation: Provide typed missing and unavailable outcomes without health policy.
- External ownership and acceptance: Runtime owns readiness; unavailable store cannot be represented as healthy by default.
- Original master acceptance: Rendered probes match listening ports; missing required store prevents readiness but not necessarily liveness; worker has appropriate non-HTTP health evidence.

#### OVL-139 — Secret and infrastructure security contract

- Common interfaces: common.
- Proposed obligation: Provide redacted error and algorithm reference primitives.
- External ownership and acceptance: Security owns secrets and encryption; key identifier alone cannot prove encryption.
- Original master acceptance: Production fails closed on missing or development credentials; rotation and least privilege verified; documentation matches actual secret consumers; no claim of encryption merely from named key.

#### OVL-140 — Canonical MFA verification

- Common interfaces: common.
- Proposed obligation: Provide checked timestamps and opaque challenge references.
- External ownership and acceptance: Identity owns MFA and atomic consumption; valid syntax cannot establish proof validity.
- Original master acceptance: Every protected operation requiring MFA rejects invalid, expired or replayed proofs; atomic challenge consumption across concurrent requests; recovery and offline enrolment tested.

#### OVL-141 — Permission vocabulary and token freshness

- Common interfaces: common.
- Proposed obligation: Provide distinct role, capability and version references.
- External ownership and acceptance: Access Control owns grants and freshness; token version alone cannot grant permission.
- Original master acceptance: Role removal and account suspension invalidate or constrain previously issued authorisation within documented bounds; no token grants an unassigned capability.

#### OVL-142 — Session lifecycle and concurrency

- Common interfaces: common.
- Proposed obligation: Provide checked expiry arithmetic and distinct session references.
- External ownership and acceptance: Identity owns rotation and revocation; expiry parsing cannot resurrect a session.
- Original master acceptance: Concurrent validation and rotation cannot resurrect revoked sessions or cause uncontrolled lockouts; expiry and response disclosure match documented policy.

#### OVL-143 — Role assignment identity and audit history

- Common interfaces: common.
- Proposed obligation: Provide typed grant identifiers and checked validity intervals.
- External ownership and acceptance: Access Control owns uniqueness and history; equal display names cannot identify grants.
- Original master acceptance: Identifier collision cannot overwrite another grant; concurrent grants are deterministic; revocation preserves evidence and expiry is validated.

#### OVL-146 — Credential policy and algorithm migration

- Common interfaces: common, internationalisation.
- Proposed obligation: Provide explicit text encoding and algorithm identifiers without credential policy.
- External ownership and acceptance: Identity owns hashing and migration; normalization must not silently change legacy credential bytes.
- Original master acceptance: Legacy hashes migrate safely on verified authentication; Unicode and length behaviour explicit; resource exhaustion controlled; recovery cannot bypass required assurance.

#### OVL-147 — Unified policy evaluation and evidence

- Common interfaces: common, classification.
- Proposed obligation: Provide typed evidence references and versioned classification identifiers.
- External ownership and acceptance: Security owns evaluation; unknown classification cannot imply permission.
- Original master acceptance: Conflicting deny wins; unknown clearance and missing mandatory evidence cannot grant access; approval and step-up are bound to operation and checked before commitment; decision evidence independently verifiable.

#### OVL-152 — Provision recognition evidence

- Common interfaces: contracts, economic_events, financial_math, statistics, common.
- Proposed obligation: Provide obligation references, dated facts, discounting and uncertainty inputs.
- External ownership and acceptance: Accounting owns provision recognition; missing probability or obligation evidence remains indeterminate.
- Original master acceptance: Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts.

#### OVL-153 — Revenue recognition evidence and allocation

- Common interfaces: contracts, common, calendar.
- Proposed obligation: Provide agreement revisions, exact allocation and independent date values.
- External ownership and acceptance: Accounting owns revenue recognition; test residual conservation and zero denominator refusal.
- Original master acceptance: Preserve exact allocation; validate progress and denominators; reconcile residual allocation and cumulative versus incremental recognition; verify contract modifications, satisfaction evidence and independent billing dates before posting.

#### OVL-156 — Ledger Services dependency exception

- Common interfaces: common.
- Proposed obligation: Keep foundational primitives free of storage dependencies.
- External ownership and acceptance: Architecture tooling owns exception enforcement; verify no reverse edge from Common.
- Original master acceptance: Exact exception is documented and tested; stale exceptions fail; Core has no storage dependency.

#### OVL-157 — Dependency graph completeness

- Common interfaces: common.
- Proposed obligation: Distinguish semantic prerequisites from actual package dependencies.
- External ownership and acceptance: Tooling owns resolved graph checks; incomplete manifest evidence cannot pass.
- Original master acceptance: Every manifest and resolved edge is accounted for; cycles and forbidden edges rejected; incomplete scans cannot pass. Full graph not yet computed.

#### OVL-158 — Adapter direction and financial authority

- Common interfaces: common.
- Proposed obligation: Expose pure primitives without financial writer capabilities.
- External ownership and acceptance: Application and adapters own integration; reject storage or posting authority in Common.
- Original master acceptance: Negative fixtures reject bypass writers and prohibited package edges; authorised Application paths remain functional.

#### OVL-159 — Endpoint ownership versus normative authority

- Common interfaces: common.
- Proposed obligation: Provide stable operation identifiers without endpoint ownership registry.
- External ownership and acceptance: Application and tooling own endpoint authority; identifier does not establish ownership.
- Original master acceptance: Every operation has explicit owner; discrepancies and unattributed operations fail the appropriate gate.

#### OVL-160 — Reachability versus executable correctness

- Common interfaces: common.
- Proposed obligation: Document primitive contracts and proposed executable acceptance separately.
- External ownership and acceptance: Application owns reachability; imports cannot establish successful financial execution.
- Original master acceptance: Route-to-handler-to-authority evidence and executable positive/negative tests; no success claim from imports alone.

#### OVL-161 — Workspace membership and design maturity

- Common interfaces: common.
- Proposed obligation: Distinguish specialist design components from compiled packages.
- External ownership and acceptance: Workspace tooling owns membership; no design-only component reported implemented.
- Original master acceptance: Design-only components cannot be reported implemented; every actual package built or explicitly excluded with independent verification.

#### OVL-162 — CI and reproducible verification

- Common interfaces: common.
- Proposed obligation: Require deterministic primitive vectors and explicit numerical precision policies.
- External ownership and acceptance: CI owns execution; no locked build or test pass claimed from design alone.
- Original master acceptance: Locked builds, no silent mandatory test skips, recorded backend results and negative architectural fixtures; no CI pass claimed without execution.

#### OVL-163 — Universal financial operation identity

- Common interfaces: common, economic_events.
- Proposed obligation: Provide canonical encoding and distinct operation and occurrence identities.
- External ownership and acceptance: Application and Database own durable idempotency; changed payload must not be equivalent retry.
- Original master acceptance: Exercise every financial source, concurrent duplicates, changed payloads and restart after commit; no duplicate economic effect.

#### OVL-164 — Journal writer capability boundary

- Common interfaces: common.
- Proposed obligation: Provide exact monetary primitives without minting validated posting or receipt evidence.
- External ownership and acceptance: Ledger Core and Database own writer capability; reject Common as alternate commitment path.
- Original master acceptance: Enumerate all mutation call sites; negative tests reject unvalidated append, update, delete and import paths across backends.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-165 — Concurrent chain commitment and retry

- Common interfaces: common.
- Proposed obligation: Provide checked sequence and digest primitives without allocating authoritative chain positions.
- External ownership and acceptance: Database and ledger-core own concurrency; reject overflow and preserve distinct scoped heads.
- Original master acceptance: Run on SQLite and PostgreSQL with separate connections, many writers, process restart and independent Books; prove no forks or lost acknowledged writes.

#### OVL-166 — Period state and commit isolation

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact interval and revision comparisons.
- External ownership and acceptance: Accounting and Database own period eligibility and isolation; date comparison alone cannot authorize posting.
- Original master acceptance: Race closing, reopening and posting, including backdated entries; every outcome corresponds to an authorised serial order.

#### OVL-167 — Atomic business operation and durable receipt

- Common interfaces: common, economic_events.
- Proposed obligation: Distinguish operation identity, occurrence identity and evidence references.
- External ownership and acceptance: Database owns atomic outcomes; no identifier proves durable success.
- Original master acceptance: Inject failures before and after each durable boundary; recover without partial recognised transactions or duplicate events; reconcile unknown commit outcomes.

#### OVL-168 — Precision and independent verification coverage

- Common interfaces: common, currency.
- Proposed obligation: Provide exact decimal round trips and explicit currency identity.
- External ownership and acceptance: Ledger-core owns financial verification; test excess precision rejection at existing wire boundary without internal rounding.
- Original master acceptance: Execute exact arithmetic, wire round-trip, tamper, reversal and backend parity tests with recorded evidence; no silent skips.

#### OVL-169 — Durability and recovery evidence

- Common interfaces: common.
- Proposed obligation: Provide lossless encoding and algorithm-tagged digests.
- External ownership and acceptance: Database owns recovery; digest equality alone cannot prove acknowledged history completeness.
- Original master acceptance: Crash injection, restart, backup restoration and recovery on supported backends; distinguish acknowledged commits from uncertain outcomes; verify no acknowledged loss.

#### OVL-170 — Runtime composition dependency extraction

- Common interfaces: common.
- Proposed obligation: Keep primitive interfaces independent of application profiles.
- External ownership and acceptance: Runtime owns composition; reject app imports in Common.
- Original master acceptance: Build each profile independently; verify no runtime library depends on an app package and shared routes retain identical enforcement.

#### OVL-172 — Book membership dependency migration

- Common interfaces: common.
- Proposed obligation: Provide scoped membership reference types only.
- External ownership and acceptance: Tenancy owns membership; offline identifiers cannot grant access.
- Original master acceptance: Inventory imported symbols before migration; preserve offline membership and revocation semantics; reject new membership ownership in sync.

#### OVL-173 — Wire and API calculation delegation

- Common interfaces: common, financial_math.
- Proposed obligation: Provide deterministic typed numerical results and errors.
- External ownership and acceptance: Application owns delegation; compare native and HTTP exact results without duplicate formulas.
- Original master acceptance: Compare native and HTTP results, errors, policy versions and authorisation; no competing financial recognition path.

#### OVL-175 — Canonical Domain Identity specification

- Common interfaces: common.
- Proposed obligation: Keep identity references distinct from authentication evidence.
- External ownership and acceptance: Domain Identity owns canonical specification; preserve both historical requirements before replacement.
- Original master acceptance: Compare both complete documents, preserve requirement traceability, and ensure one normative owner.

#### OVL-176 — Platform Identity document target mismatch

- Common interfaces: common.
- Proposed obligation: Use stable typed references without a second identity registry.
- External ownership and acceptance: Platform Identity owns its specification; canonical path review remains external.
- Original master acceptance: Validate canonical paths and references without creating a second specification.

#### OVL-177 — Authentication versus financial security ownership

- Common interfaces: common.
- Proposed obligation: Separate actor references from verified evidence.
- External ownership and acceptance: Identity and Security own authentication and protective decisions; reject identity syntax as proof.
- Original master acceptance: Cross-document ownership matrix and operation evidence contracts agree; no second authentication engine.

#### OVL-178 — Ledger lifecycle versus workflow authority

- Common interfaces: common, economic_events.
- Proposed obligation: Represent occurrence and transition references without executing lifecycle transitions.
- External ownership and acceptance: Workflow and ledger-core retain distinct authority; generic transition cannot post.
- Original master acceptance: Each transition has one authority and durable evidence; no generic state transition can bypass posting invariants.

#### OVL-179 — Design provenance and readiness consistency

- Common interfaces: common.
- Proposed obligation: Record provenance and qualification status for every primitive contract.
- External ownership and acceptance: Design governance owns approval; do not claim source verification from retained documents.
- Original master acceptance: Every rewritten design has canonical path, baseline commit, evidence scope, requirement traceability and explicit unverified dependencies.

#### OVL-180 — Security decision composition and evidence completeness

- Common interfaces: common, classification.
- Proposed obligation: Provide versioned classification and evidence references.
- External ownership and acceptance: Security owns decision composition; missing evidence cannot imply permission.
- Original master acceptance: Test deny precedence, missing evidence, policy pagination and revision changes at commitment across all transports.

#### OVL-181 — Local security contract evidence boundary

- Common interfaces: common.
- Proposed obligation: Version shared evidence interfaces explicitly.
- External ownership and acceptance: Security owns local enforcement; source baseline verification remains pending.
- Original master acceptance: Reconcile contract version, source paths, public interfaces and tests against the approved baseline before design approval.

#### OVL-182 — Book association and membership migration

- Common interfaces: common.
- Proposed obligation: Provide distinct book, organisation and membership identifiers.
- External ownership and acceptance: Tenancy owns atomic association; identifier equality cannot establish access.
- Original master acceptance: Verify one authoritative membership revision, revoked access, atomic owner creation, no detachment, migration and offline conflict tests.

#### OVL-183 — Book container versus physical backup and key custody

- Common interfaces: common.
- Proposed obligation: Provide canonical manifest encoding and digest primitives.
- External ownership and acceptance: Books, Database and Security own container, backup and keys; digest alone cannot prove restoration.
- Original master acceptance: Verify authenticated manifests, scoped key access, consistent revision, restoration integrity and independent ledger verification.

#### OVL-185 — Book design baseline and capability activation

- Common interfaces: common, classification.
- Proposed obligation: Provide extensible book-type references without hardcoded industry lists.
- External ownership and acceptance: Books and Capabilities own activation; unknown type cannot imply entitlement.
- Original master acceptance: Test new Book type registration without global entitlement rewrite; distinguish design-only from implemented and verified capability.

#### OVL-186 — Accepted posting authority and enforcement contract

- Common interfaces: common.
- Proposed obligation: Provide exact Money without posting or receipt constructors.
- External ownership and acceptance: Ledger-core and Database own writer authority; reject approximate balance equivalence.
- Original master acceptance: Prove all writer paths invoke canonical validation; reject unchained, unbalanced or duplicate reversal commits across supported backends.

#### OVL-188 — Account authority and ledger-facing resolution

- Common interfaces: common, classification.
- Proposed obligation: Provide scoped account references and versioned classification identifiers.
- External ownership and acceptance: Accounting and account authority own chart mutation; stale reference cannot prove eligibility.
- Original master acceptance: No competing chart mutation; resolve account identity and classification at the committed revision.

#### OVL-189 — Accepted tenancy association and access rule

- Common interfaces: common.
- Proposed obligation: Provide distinct association and membership revisions.
- External ownership and acceptance: Tenancy owns access rules; no generic identifier operation may widen access.
- Original master acceptance: Test last-owner protection, both-rights association, no detachment, direct/gateway parity and no stale membership widening.

#### OVL-190 — Logical isolation versus physical deployment isolation

- Common interfaces: common.
- Proposed obligation: Provide scope-aware identifiers without storage routing.
- External ownership and acceptance: Database and Infrastructure own isolation; matching names cannot prove tenant equivalence.
- Original master acceptance: Cross-tenant negative tests for all storage doors, direct and gateway calls; verify separate deployment credentials and restore isolation.

#### OVL-191 — Canonical accounting specification and continuous report contract

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact aggregation and arbitrary as-of intervals.
- External ownership and acceptance: Accounting owns reports; distinguish pending facts from committed revision.
- Original master acceptance: Report arbitrary as-of dates from one committed revision; pending operations excluded or explicitly labelled; no duplicate normative design.

#### OVL-192 — Ledger Services exception and persisted findings

- Common interfaces: common.
- Proposed obligation: Provide exact arithmetic without independent ledger balance predicates.
- External ownership and acceptance: Ledger-services retains read and finding persistence exception; no posting authority.
- Original master acceptance: Gate permits only the documented exception; no posting authority or independent balance comparison in Ledger Services.

#### OVL-194 — Prohibited industry profiles and measure threshold nudges

- Common interfaces: common, statistics.
- Proposed obligation: Provide descriptive mathematics without industry thresholds or nudges.
- External ownership and acceptance: Books owns measures; operational alerts remain separate from financial advice.
- Original master acceptance: No industry-selected measure dashboard or financial measure threshold notification; operational alerts separately justified.

#### OVL-195 — Atomic provisional account creation

- Common interfaces: common.
- Proposed obligation: Provide stable scoped identifiers and exact transfer amounts.
- External ownership and acceptance: Accounting and Database own provisional creation and atomic posting; no invented successful account.
- Original master acceptance: Concurrent account creation avoids duplicates; failed posting leaves no provisional account; reclassification is a transfer entry.

#### OVL-196 — Control account creation prohibition

- Common interfaces: common.
- Proposed obligation: Represent missing account references as typed failures.
- External ownership and acceptance: Accounting owns setup; never fabricate a control account.
- Original master acceptance: Missing control account never produces an invented account or partial journal; setup and posting remain distinct.

#### OVL-198 — Supported storage profiles and capability refusal

- Common interfaces: common, currency.
- Proposed obligation: Provide lossless monetary and reference encoding across supported stores.
- External ownership and acceptance: Database owns capability refusal; no precision degradation.
- Original master acceptance: Unsupported capabilities refuse without silent degradation; backend conformance and migration preserve exact records and edges.

#### OVL-199 — Schema evolution versus financial recovery

- Common interfaces: common.
- Proposed obligation: Provide checked schema versions and canonical digests.
- External ownership and acceptance: Database owns migration; reject unknown version interpretation and preserve historical bytes.
- Original master acceptance: Both backends share step order; interrupted migration preserves version consistency; newer schema refuses; restoration preserves committed history.

#### OVL-201 — Autonomous reporting and pending financial effects

- Common interfaces: common, calendar, economic_events.
- Proposed obligation: Provide effective dates, exact amounts and occurrence references.
- External ownership and acceptance: Accounting owns continuous reporting; provisional effects must remain distinguishable.
- Original master acceptance: Reports before close are correct at a stated revision; missing policy refuses posting; provisional figures disclose pending effects.

#### OVL-202 — Executable automation and default rule ownership

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked due dates and operation identifiers.
- External ownership and acceptance: Automation owns scheduling and execution; identity alone cannot prove completion.
- Original master acceptance: Initialisation is idempotent; due actions are authorised and traceable; no duplicate posting; closing cannot precede required work.

#### OVL-203 — Book-owned measure definitions and source vocabulary

- Common interfaces: common, statistics, calendar.
- Proposed obligation: Provide exact ratios, aggregation and explicit intervals.
- External ownership and acceptance: Books owns measure definitions; undefined denominator must not become zero.
- Original master acceptance: Editable measures use canonical sources, explicit windows and visible errors; no hidden hardcoded industry branch or silent zero.

#### OVL-206 — Deployment and service catalogue authority

- Common interfaces: common.
- Proposed obligation: Provide stable service references only if genuinely shared.
- External ownership and acceptance: Tooling owns catalogue generation; no duplicate service registry in Common.
- Original master acceptance: Catalogue regeneration matches published routes; deployment manifests contain only justified independently deployed processes.

#### OVL-207 — Published API contract and versioned compatibility

- Common interfaces: common, currency.
- Proposed obligation: Provide strict decimal encoding and explicit versioned compatibility.
- External ownership and acceptance: Wire and Application own API contracts; preserve exact round trips and existing boundary restrictions.
- Original master acceptance: Bidirectional route/schema tests, exact money round trips, complete pagination and retry tests; approved migration for incompatible changes.

#### OVL-208 — External payment records and POS scope

- Common interfaces: common, economic_events.
- Proposed obligation: Provide external payment occurrence references and exact amounts.
- External ownership and acceptance: Payments and Accounting own records; Common must not execute settlement or custody.
- Original master acceptance: No custody or settlement execution introduced; external payment evidence and accounting receipts remain traceable.

#### OVL-209 — Deferred developer platform and existing integration boundaries

- Common interfaces: common.
- Proposed obligation: Do not introduce developer platform primitives without demonstrated shared need.
- External ownership and acceptance: Product governance owns deferred scope; require approval before expansion.
- Original master acceptance: No deferred product scope enters implementation without documented trigger and approval.

#### OVL-210 — Canonical calculation paths and reconciliation index aliases

- Common interfaces: common.
- Proposed obligation: Keep shared primitive paths canonical and avoid competing calculation aliases.
- External ownership and acceptance: Architecture tooling owns package index; no implicit rename of existing packages.
- Original master acceptance: One canonical index key per calculation package; existing package names and paths preserved.

#### OVL-211 — Posting status derived from operation

- Common interfaces: common.
- Proposed obligation: Distinguish operation identity from durable outcome evidence.
- External ownership and acceptance: Ledger-core and Database own posted status; arbitrary status strings cannot prove commitment.
- Original master acceptance: Test arbitrary status, receipt path, draft promotion and reversal; only valid posted commitments enter journal.

#### OVL-212 — Canonical commitment payload ownership

- Common interfaces: common.
- Proposed obligation: Provide versioned canonical encoding and digest primitives.
- External ownership and acceptance: Ledger-core owns commitment payload schema; preserve legacy bytes and reject silent normalization.
- Original master acceptance: Golden vectors across backends; mutation tests for committed fields; explicit annotation integrity policy; old hashes remain verifiable.

#### OVL-214 — Account and period precondition commitment

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked revision and date comparisons.
- External ownership and acceptance: Accounting, ledger-core and Database own preconditions; stale context must be revalidated before retry.
- Original master acceptance: Race account changes and period close against posting; no stale-policy commitment; retry revalidates.


Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-215 — Receipt-bearing posting path equivalence

- Common interfaces: common.
- Proposed obligation: Canonical operation identity and exact payload encoding must be shared across receipt doors.
- External ownership and acceptance: Application and Database bind outcome; compare equivalent payloads without minting receipts in Common.
- Original master acceptance: Trace all callers; compare draft, direct, reversal and receipt paths; verify atomic receipt, replay and changed-payload refusal.

#### OVL-216 — Draft lookup completeness

- Common interfaces: common.
- Proposed obligation: Use immutable scoped draft identifiers and checked cursor primitives.
- External ownership and acceptance: Database owns complete lookup; test identifiers beyond first page and distinguish absence.
- Original master acceptance: Exercise more than 4000 drafts and direct lookup, including tenant isolation.

#### OVL-217 — Draft snapshot concurrency and replay

- Common interfaces: common.
- Proposed obligation: Provide checked revisions and canonical snapshot comparison primitives.
- External ownership and acceptance: Database owns atomic consumption; stale revision cannot authorize promotion.
- Original master acceptance: Race edit/delete/promotion and duplicate promotion; only one committed effect and deterministic receipt.

#### OVL-218 — Storage error classification

- Common interfaces: common.
- Proposed obligation: Define shared typed absence versus failure categories where reusable.
- External ownership and acceptance: Database owns storage errors; unavailable or corrupt must not map to absence.
- Original master acceptance: Inject backend failures and verify no misleading not-found or alternate mutation.

#### OVL-219 — Reversal authority and immutable lifecycle

- Common interfaces: common.
- Proposed obligation: Provide exact signed arithmetic and scoped original references.
- External ownership and acceptance: Ledger-core owns mirror multiplicity; Common cannot delete or reverse commitments.
- Original master acceptance: Verify exact mirror, duplicate-line multiplicity, concurrent reversal, invalid status and generic deletion refusal.

#### OVL-220 — Receipt dispatch parity

- Common interfaces: common.
- Proposed obligation: Provide lossless canonical encoding of shared effect inputs.
- External ownership and acceptance: Database owns receipt parity; no variant-specific rounding or identity substitution.
- Original master acceptance: Compare all receipt doors for chain, period, account, reversal and uniqueness enforcement; inject crash and retry.

#### OVL-221 — Transactional predecessor and period enforcement

- Common interfaces: common, calendar.
- Proposed obligation: Provide checked predecessor references and interval comparisons.
- External ownership and acceptance: Database owns coordination; stale date or head evidence cannot authorize append.
- Original master acceptance: Concurrent close versus append, separate connections, independent Books and stale predecessor tests; verify all period mutations share coordination.

#### OVL-222 — Reversal validation at durable boundary

- Common interfaces: common.
- Proposed obligation: Preserve exact amount and account identity equality.
- External ownership and acceptance: Ledger-core owns reversal predicate; test repeated lines without aggregation loss.
- Original master acceptance: Inspect shared helper; test mismatched mirrors, duplicate reversals across connections and rollback.

#### OVL-223 — Semantic journal family versus generic family writes

- Common interfaces: common.
- Proposed obligation: Keep typed identifiers distinct from validated commitment authority.
- External ownership and acceptance: Database protects generic writes; primitive construction cannot authorize posting.
- Original master acceptance: Trace all public and trait doors, verify missing predecessor and generic journal mutation refusal; preserve legitimate draft and migration operations.

#### OVL-224 — Draft snapshot and receipt transaction parity

- Common interfaces: common.
- Proposed obligation: Provide revision and canonical snapshot primitives.
- External ownership and acceptance: Database owns draft consumption and receipt atomicity; compare changed snapshot explicitly.
- Original master acceptance: Verify all seven receipt variants, rollback after draft consumption, simultaneous edits and replay after uncertain commit.

#### OVL-225 — Generic update scope and immutability guards

- Common interfaces: common.
- Proposed obligation: Use distinct immutable scope identifiers and typed mismatch errors.
- External ownership and acceptance: Tenancy and Database own scope enforcement; generic patch cannot change ownership.
- Original master acceptance: Attempt forbidden scope changes and journal mutations through all public doors; verify typed refusal and unchanged records.

#### OVL-226 — Mandatory typed journal commitment guards

- Common interfaces: common.
- Proposed obligation: Reject malformed digest encoding and distinguish absent predecessor from explicit genesis.
- External ownership and acceptance: Ledger-core owns genesis semantics; Database refuses unsupported protected writes.
- Original master acceptance: Missing or malformed predecessor, generic creation and unsupported status must refuse without mutation; preserve genesis and migration semantics.

#### OVL-227 — Exact reversal delegation preservation

- Common interfaces: common.
- Proposed obligation: Support arbitrary precision exact amount equality and scoped identifiers.
- External ownership and acceptance: Ledger-core owns reversal delegation; test large amounts and repeated accounts.
- Original master acceptance: Concurrent reversals, repeated accounts, large exact amounts, wrong Book and mismatched lines; exactly one committed correction.

#### OVL-229 — Immutable scope and protected generic mutations

- Common interfaces: common.
- Proposed obligation: Provide checked scope and revision comparisons.
- External ownership and acceptance: Database owns protected mutations; stale or foreign scope cannot imply permission.
- Original master acceptance: Direct and wrapped mutation tests reject ownership changes, journal edits/deletes and stale updates; verify cross-Book isolation.

#### OVL-230 — Receipt transaction parity and authoritative evidence

- Common interfaces: common.
- Proposed obligation: Provide canonical operation payload encoding and typed outcome references.
- External ownership and acceptance: Database owns receipt durability; no Common constructor proves commit.
- Original master acceptance: All seven variants tested for rollback, duplicate operations, uncertain outcomes, and receipt equality across backends.

#### OVL-231 — Typed retryable commitment conflicts

- Common interfaces: common.
- Proposed obligation: Keep stable typed error categories independent of display text.
- External ownership and acceptance: Runtime and Application own retries; uncertain outcome cannot be treated as rejection.
- Original master acceptance: Stable error categories across wording changes; retry only safe conflicts, reread and revalidate, distinguish uncertain commit from rejection.

#### OVL-232 — Atomic account relationship integrity

- Common interfaces: common.
- Proposed obligation: Provide scoped account identifiers and checked reference versions.
- External ownership and acceptance: Database owns atomic relationship integrity; syntax cannot prove account existence.
- Original master acceptance: Concurrent account deletion or change cannot produce an orphan posting; exact line/account relationship parity.

#### OVL-233 — Period reopening semantic transition

- Common interfaces: common, calendar.
- Proposed obligation: Represent dated intervals and revision references without lifecycle policy.
- External ownership and acceptance: Accounting owns reopening and Database coordination; actor reference alone is not authorization.
- Original master acceptance: Concurrent close/reopen/append tests, stale reopen refusal and durable actor/reason evidence.

#### OVL-235 — Cash projection versus journal authority

- Common interfaces: common, currency.
- Proposed obligation: Provide exact monetary aggregation with explicit currency identity.
- External ownership and acceptance: Ledger-core owns authoritative history; cash projections cannot replace journal truth.
- Original master acceptance: Exact cash-to-journal reconciliation, concurrent updates, rollback and rebuild from authoritative history.

#### OVL-236 — Semantic wrapper protection and direct mutation boundary

- Common interfaces: common.
- Proposed obligation: Keep generic encoding distinct from protected commitment evidence.
- External ownership and acceptance: Database owns mutation protection; no alternate writer through primitive interfaces.
- Original master acceptance: Negative tests for generic journal writes/deletes and direct scope changes; all seven receipts rollback and replay consistently.

#### OVL-237 — Opening balance lifecycle and durable uniqueness

- Common interfaces: common, economic_events.
- Proposed obligation: Provide scoped opening occurrence and operation identities.
- External ownership and acceptance: Accounting and Database own uniqueness; retry identity alone cannot prove completion.
- Original master acceptance: Concurrent opening attempts yield one effect; retry returns original receipt; corrections use authorised journal entries.

#### OVL-238 — Depreciation register transition and replay

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact amounts, period references and checked revisions.
- External ownership and acceptance: Assets and Database own depreciation transition; changed snapshot must not be equivalent.
- Original master acceptance: Concurrent and repeated depreciation requests produce one effect per authorised recognition identity; changed snapshot refuses.

#### OVL-239 — Accrual reversal register linkage

- Common interfaces: common.
- Proposed obligation: Provide immutable original and correction references.
- External ownership and acceptance: Ledger-core and Database own reversal linkage; generic reference replacement cannot rewrite history.
- Original master acceptance: Repeated reversal and competing changes cannot replace the original reversal linkage; original entry remains immutable.

#### OVL-240 — Prepayment release policy versus persistence

- Common interfaces: common, calendar, financial_math.
- Proposed obligation: Provide exact schedule fractions and explicit quantisation.
- External ownership and acceptance: Accounting owns release policy; Database owns atomic uniqueness and stale policy refusal.
- Original master acceptance: Exact scheduled release, duplicate refusal, changed policy and concurrent release parity across both backends.

#### OVL-241 — Evidence-based prepayment register restoration

- Common interfaces: common.
- Proposed obligation: Provide lossless historical evidence encoding and digest comparison.
- External ownership and acceptance: Database owns restoration; matching digest alone cannot authorize new journal effects.
- Original master acceptance: Restoration never adds or rewrites journal entries; conflicting evidence refuses; repeated request returns durable outcome; both backends prove equivalent behaviour.

#### OVL-242 — Accounting-specific receipt validation ownership

- Common interfaces: common, currency.
- Proposed obligation: Provide exact amounts and scoped reference comparisons.
- External ownership and acceptance: Accounting owns receipt-specific business validation; ledger-core owns invariants.
- Original master acceptance: Reject inconsistent accounts, amounts, references and source evidence on both backends; demonstrate no weaker alternative writer.

#### OVL-244 — Restoration evidence identity and legacy recognition

- Common interfaces: common.
- Proposed obligation: Preserve historical evidence identity and versioned encoding.
- External ownership and acceptance: Database and Audit own restoration and independent verification; no new cash movement.
- Original master acceptance: Restore without new journal or cash movement; refuse conflicting or changed evidence; durable replay receipt; explicit historical linkage and independent verification.

#### OVL-246 — Fail-closed financial backend capability contract

- Common interfaces: common.
- Proposed obligation: Expose typed unsupported capability errors without backend fallback.
- External ownership and acceptance: Database owns capability qualification; test doubles cannot claim production assurance.
- Original master acceptance: Unsupported backend refuses before mutation; test doubles cannot masquerade as production; conformance proves atomic draft consumption, uniqueness and receipt parity.

#### OVL-247 — Journal tip integrity versus full chain verification

- Common interfaces: common.
- Proposed obligation: Provide algorithm-tagged digest primitives without chain verification duplication.
- External ownership and acceptance: Ledger-core owns history verification; one tip is not proof of completeness.
- Original master acceptance: Detect disconnected or damaged history independently of tip count; no silent repair or genesis reset; preserve valid chain extension.

#### OVL-248 — HTTP financial operation composition

- Common interfaces: common.
- Proposed obligation: Provide identical canonical primitive encoding for local and HTTP inputs.
- External ownership and acceptance: Application owns authorized envelope; compare exact payloads across transports.
- Original master acceptance: HTTP and local execution produce equivalent receipts and refuse unauthorised operations; verify middleware and route coverage.

#### OVL-249 — Encrypted replication is not journal commitment

- Common interfaces: common, economic_events.
- Proposed obligation: Distinguish occurrence, transport envelope and financial operation references.
- External ownership and acceptance: Offline Sync and Database own distinct receipts; transport acknowledgement is not posting.
- Original master acceptance: Test replay, changed payload under same identity, revoked device, conflicting financial operations and distinct sync versus posting receipts.

#### OVL-250 — Automation depreciation completion evidence

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact charge amounts and asset-period references.
- External ownership and acceptance: Application requires durable financial evidence; successful calculation is not commitment.
- Original master acceptance: Trace downstream calls; demonstrate each completed asset-period has exactly one committed journal effect, including interruption and resume.

#### OVL-251 — Typed automation replay and partial progress

- Common interfaces: common.
- Proposed obligation: Provide typed outcome categories and stable per-item operation identifiers.
- External ownership and acceptance: Automation and Runtime own resume; uncertain outcome must be resolved before retry.
- Original master acceptance: Crash after each asset; resume without duplicate effects; distinguish already committed, register-only, refused and uncertain outcomes.

#### OVL-252 — Automation register enumeration completeness

- Common interfaces: common.
- Proposed obligation: Provide typed malformed-data and incomplete-coverage distinctions.
- External ownership and acceptance: Assets and Application own enumeration; invalid collection cannot become empty success.
- Original master acceptance: Large registers, malformed responses and concurrent changes cannot silently produce a successful incomplete run.

#### OVL-253 — Atomic depreciation lifecycle

- Common interfaces: common, calendar.
- Proposed obligation: Provide exact depreciation amounts and dated occurrence references.
- External ownership and acceptance: Accounting and Database own atomic effects or explicit pending state; no false completion.
- Original master acceptance: Inject failure between writes; no double charge or false completion; receipt links journal and register.

#### OVL-254 — Depreciation uniqueness and complete enumeration

- Common interfaces: common, calendar.
- Proposed obligation: Provide scoped asset-period identity and checked cursor primitives.
- External ownership and acceptance: Database owns uniqueness and Assets complete enumeration; no fixed record cap.
- Original master acceptance: Test more than 1000 assets and charges, concurrent duplicate attempts and restart.

#### OVL-256 — Offline replay payload identity

- Common interfaces: common.
- Proposed obligation: Provide canonical envelope digest and scoped identity primitives.
- External ownership and acceptance: Offline Sync owns replay comparison; changed payload under same identity conflicts.
- Original master acceptance: Same ID same content returns original receipt; changed content conflicts, including concurrent submissions.

#### OVL-257 — Empty sync request authorisation

- Common interfaces: common.
- Proposed obligation: Provide scoped Book references without access semantics.
- External ownership and acceptance: Tenancy owns membership; empty input cannot bypass authorization.
- Original master acceptance: Unauthorised empty and nonempty pushes disclose no Book sequence; verify every transport.

#### OVL-258 — Metadata ordering and protected namespaces

- Common interfaces: common, calendar.
- Proposed obligation: Provide deterministic version and timestamp comparison primitives.
- External ownership and acceptance: Offline Sync owns nonfinancial merge; never apply last-write-wins to financial history.
- Original master acceptance: Out-of-order and equal-time concurrent writes converge; protected namespaces cannot be changed by generic metadata operations.

#### OVL-259 — Book deletion lifecycle and audit retention

- Common interfaces: common.
- Proposed obligation: Provide scoped lifecycle references and digest primitives.
- External ownership and acceptance: Books, Database and Audit own deletion and retention; no identifier proves eligibility.
- Original master acceptance: Race deletion against posting and membership changes; interruption cannot leave partially deleted Book; retain required evidence.


Remaining indirect findings: 40. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 12 — Indirect master findings, tranche 6

240 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-260 — Atomic offline batch commitment

- Common interfaces: common.
- Proposed obligation: Canonical batch identity and lossless effect encoding.
- External ownership and acceptance: Database owns atomic batch outcome; inject failure at every write.
- Original master acceptance: Inject failure at every write boundary; retry yields original durable outcome and no stranded versions, entries or audit evidence.

#### OVL-261 — Concurrent sequence allocation

- Common interfaces: common.
- Proposed obligation: Checked sequence successor and comparison without wraparound.
- External ownership and acceptance: Database allocates sequences; concurrent replay must preserve accepted entries.
- Original master acceptance: Concurrent devices produce unique ordered sequences and monotonic acknowledged cursors; crash and replay cannot lose accepted entries.

#### OVL-262 — Conflict plan compare-and-commit

- Common interfaces: common.
- Proposed obligation: Immutable revision and digest comparison primitives.
- External ownership and acceptance: Database owns compare-and-commit; stale plan must fail without effects.
- Original master acceptance: Two competing protected claims cannot both commit from the same version; stale plans fail without side effects.

#### OVL-263 — Latest version within a batch

- Common interfaces: common.
- Proposed obligation: Checked revision advancement for successive changes.
- External ownership and acceptance: Database owns batch-local state; test interleaved keys and replay.
- Original master acceptance: Test three or more consecutive changes to one key, interleaved keys, stale claims and replay; versions strictly advance.

#### OVL-264 — Authoritative conflict classification

- Common interfaces: common, economic_events.
- Proposed obligation: Distinguish occurrence identity from declared effect category and transport receipt.
- External ownership and acceptance: Offline Sync and ledger-core classify protected effects; missing declarations cannot authorize posting.
- Original master acceptance: Mismatched or missing declarations cannot authorise financial mutation; encrypted replication acknowledgement never substitutes for financial commitment.

#### OVL-266 — Governed lossy conflict policy

- Common interfaces: common.
- Proposed obligation: Versioned policy references and explicit unsupported-version errors.
- External ownership and acceptance: Offline Sync owns merge policy; protected updates cannot be silently discarded.
- Original master acceptance: Reject future versions; verify protected settings and financial drafts cannot silently lose updates; record policy version and conflict outcome.

#### OVL-267 — Shared persistence verified scope

- Common interfaces: common.
- Proposed obligation: Scoped identifiers with explicit scope mismatch.
- External ownership and acceptance: Tenancy and Database verify membership; identifiers alone confer no access.
- Original master acceptance: Cross-Book denial, revoked membership and direct writer tests; preserve legitimate shared access.

#### OVL-268 — Cross-Book discovery capability

- Common interfaces: common.
- Proposed obligation: Distinct subject and scope references.
- External ownership and acceptance: Tenancy owns discovery capability; no unrestricted enumeration.
- Original master acceptance: Reject unrelated subject/property access; demonstrate authorised membership discovery without unrestricted cross-Book enumeration.

#### OVL-269 — Shared record immutable identity

- Common interfaces: common.
- Proposed obligation: Immutable identity and ownership reference comparisons.
- External ownership and acceptance: Database enforces record transitions across backends.
- Original master acceptance: Test id mutation, ownership mutation and protected record transitions across both backends.

#### OVL-270 — Explicit tenancy route exemptions

- Common interfaces: common.
- Proposed obligation: Canonical typed scope references, not route exemptions.
- External ownership and acceptance: Gateway and Application own route policy; test aliases and prefix collisions.
- Original master acceptance: Inventory every mounted route including version aliases; test prefix collisions and protected WebSocket/Book operations.

#### OVL-271 — Mandatory scope and trusted actor context

- Common interfaces: common.
- Proposed obligation: Distinguish absent, blank and valid typed actor references.
- External ownership and acceptance: Identity and Application verify provenance; no primitive grants Book-less access.
- Original master acceptance: Test missing/blank/forged context in gateway, direct engine and local runtime profiles; explicitly authorise Book-less operations.

#### OVL-272 — Missing Book versus authorised bootstrap

- Common interfaces: common.
- Proposed obligation: Typed absence versus unavailable outcomes.
- External ownership and acceptance: Books and Database own bootstrap; missing Book cannot imply creation permission.
- Original master acceptance: Missing Book cannot acquire financial rows through ordinary mutation; authorised creation remains functional; distinguish unavailable store from absence.

#### OVL-273 — Shared backend immutable identity and scope

- Common interfaces: common.
- Proposed obligation: Lossless canonical identity encoding and scope equality.
- External ownership and acceptance: Database checks indexed and payload identities and affected rows.
- Original master acceptance: Reject ownership or identity changes even through direct backend calls; assert JSON and indexed identity parity and Book-scoped affected-row checks.

#### OVL-274 — Shared optimistic concurrency and lost updates

- Common interfaces: common.
- Proposed obligation: Checked revision comparisons and explicit conflict outcomes.
- External ownership and acceptance: Database owns optimistic concurrency; independent writers cannot lose updates.
- Original master acceptance: Concurrent writers using independent connections cannot silently overwrite each other; test stale revisions and retries.

#### OVL-275 — Scoped edge identity and deletion

- Common interfaces: common.
- Proposed obligation: Composite kind, scope and record identity primitives.
- External ownership and acceptance: Database owns edge deletion and traversal; same local ID must not collide.
- Original master acceptance: Test same-ID records across kinds and Books; deletion and traversal must never affect unrelated edges. Preserve transactional deletion for eligible records only.

#### OVL-276 — Bounded shared query execution

- Common interfaces: common.
- Proposed obligation: Checked resource budgets and opaque continuation primitives.
- External ownership and acceptance: Database owns bounded complete traversal; no silent truncation.
- Original master acceptance: Large Book and cross-Book discovery tests demonstrate bounded memory, complete traversal and stable continuation; no silent truncation.

#### OVL-277 — Canonical record identity in cursor traversal

- Common interfaces: common.
- Proposed obligation: Canonical identity and stable ordered key comparison.
- External ownership and acceptance: Database owns snapshot cursor semantics; reject mismatched IDs.
- Original master acceptance: Reject mismatched IDs, test migration detection and cursor completeness with concurrent writes under a documented snapshot contract.

#### OVL-278 — Account lookup ambiguity at commitment

- Common interfaces: common.
- Proposed obligation: Scoped account reference equality without account resolution.
- External ownership and acceptance: Accounting and Database resolve unique account mapping; ledger-core refuses unverified evidence.
- Original master acceptance: Prove unique account number per Book or explicit versioned mapping; ambiguous or absent account must refuse posting atomically.

#### OVL-279 — Journal durable uniqueness

- Common interfaces: common.
- Proposed obligation: Exact operation identity and checked sequence primitives.
- External ownership and acceptance: Database enforces durable uniqueness and ledger-core reversal rules; no primitive allocates chain positions.
- Original master acceptance: Concurrent and alternative writer tests prove one successor and one permitted reversal; operation identity uniqueness is scoped and policy-aware.

#### OVL-280 — Account number uniqueness

- Common interfaces: common.
- Proposed obligation: Lossless account number representation, including leading zeros.
- External ownership and acceptance: Accounting and Database own uniqueness and quarantine; preserve historical references.
- Original master acceptance: Duplicate account numbers are refused or quarantined; historical postings remain intact.

#### OVL-281 — Edge referential integrity

- Common interfaces: common.
- Proposed obligation: Typed composite endpoint references.
- External ownership and acceptance: Database enforces referential integrity; no cross-scope orphan acceptance.
- Original master acceptance: Orphan and cross-scope edges refused; deletion cannot remove unrelated edges; migration detects ambiguity.

#### OVL-282 — Canonical stored identity consistency

- Common interfaces: common.
- Proposed obligation: Canonical identity comparison across representations.
- External ownership and acceptance: Database validates global versus Book-owned records; no implicit scope conversion.
- Original master acceptance: Mismatch between stored ID, scope and JSON refused; global and Book-owned kinds retain distinct rules.

#### OVL-283 — Atomic SQLite rollback version

- Common interfaces: common.
- Proposed obligation: Checked schema version and unsupported-version errors.
- External ownership and acceptance: Database owns atomic rollback; crash must preserve matching schema/version pair.
- Original master acceptance: Crash injection at every rollback boundary leaves old or new schema/version pair, never mixed; refuse unsupported versions.

#### OVL-284 — PostgreSQL active connection admission

- Common interfaces: common, calendar.
- Proposed obligation: Checked durations and resource counts.
- External ownership and acceptance: Database and Runtime own admission and cancellation; no unbounded thread growth.
- Original master acceptance: Concurrent load respects configured active limit, deadlines and cancellation; no unbounded thread growth.

#### OVL-285 — Monotonic database ordering

- Common interfaces: common, calendar.
- Proposed obligation: Separate wall-clock observations from monotonic ordering keys.
- External ownership and acceptance: Database owns cursor order and sync sequence; equal or regressed clocks cannot lose rows.
- Original master acceptance: Equal timestamps and clock regression do not skip or duplicate cursor results; sync sequence independently verified.

#### OVL-286 — Protected PostgreSQL transport

- Common interfaces: common.
- Proposed obligation: Algorithm-tagged digest and certificate reference primitives only.
- External ownership and acceptance: Infrastructure and Database own transport verification; digest alone does not establish peer trust.
- Original master acceptance: Remote deployment rejects unprotected or unverified transport; certificate rotation and failure tested; local exception documented.

#### OVL-287 — Sequence retrieval must preserve failure

- Common interfaces: common.
- Proposed obligation: Distinguish explicit initial sequence from absent or failed retrieval.
- External ownership and acceptance: Database owns initialization; failure must never become zero.
- Original master acceptance: Only explicitly initialised Books return zero; inject missing, forbidden, malformed and unavailable states and refuse advancement.

#### OVL-288 — Atomic Book bootstrap

- Common interfaces: common.
- Proposed obligation: Canonical bootstrap operation identity and key evidence references.
- External ownership and acceptance: Books and Database own atomic creation; references alone do not prove key validity.
- Original master acceptance: Failure at each step leaves no usable partial Book; retry returns original outcome; encrypted profile requires valid key evidence.

#### OVL-289 — Owner promotion and membership transition authority

- Common interfaces: common.
- Proposed obligation: Scoped principal and revision references.
- External ownership and acceptance: Tenancy owns promotion and transfer policy; no implicit escalation.
- Original master acceptance: Test admin promotion, concurrent revocation, owner transfer and duplicate memberships against approved policy; no implicit privilege escalation.

#### OVL-290 — Invitation acceptance and key availability

- Common interfaces: common.
- Proposed obligation: Distinct invitation, key and outcome references.
- External ownership and acceptance: Tenancy and Security verify keys and atomic membership; missing key cannot activate access.
- Original master acceptance: Missing or invalid key does not activate an encrypted membership; retries recover receipt; concurrent acceptance/revocation has defined outcome.

#### OVL-291 — Device enrolment and revocation evidence

- Common interfaces: common.
- Proposed obligation: Scoped device and principal identifiers plus canonical operation identity.
- External ownership and acceptance: Identity owns credential verification and revocation; Database owns durable receipt.
- Original master acceptance: Bind device to authenticated principal and Book, prove credential and revocation checks, atomic enrolment receipt; no duplicate enrolment on retry.

#### OVL-292 — Membership departure and audit atomicity

- Common interfaces: common, calendar.
- Proposed obligation: Versioned revocation evidence references and temporal comparison.
- External ownership and acceptance: Tenancy and Offline Sync own authority policy; Database commits audit evidence atomically.
- Original master acceptance: Crash between transition and evidence cannot lose audit; stale device cannot commit after revocation under defined offline policy.

#### OVL-293 — Strict sync pagination contract

- Common interfaces: common.
- Proposed obligation: Strict integer parsing and checked continuation bounds.
- External ownership and acceptance: Offline Sync owns pagination; reject fractional limits and ensure complete traversal.
- Original master acceptance: Reject malformed/fractional limits under versioned contract; stable cursor and no skipped or repeated entries during concurrent writes; bounded memory.

#### OVL-294 — Verified request actor context

- Common interfaces: common.
- Proposed obligation: Typed actor references distinct from verified authentication evidence.
- External ownership and acceptance: Identity and Application verify ingress; spoofed identifiers confer no authority.
- Original master acceptance: Test direct, gateway and local ingress with spoofed, absent, expired and valid identity evidence.

#### OVL-295 — Path-target Book authorisation

- Common interfaces: common.
- Proposed obligation: Explicit equality of header and target scope references.
- External ownership and acceptance: Application and Tenancy authorize target Book; no automatic scope substitution.
- Original master acceptance: Test conflicting header/path Books, invited and revoked actors, and legitimate invitation acceptance.

#### OVL-296 — Internal pagination cursor provenance

- Common interfaces: common.
- Proposed obligation: Versioned opaque cursor encoding and scope references.
- External ownership and acceptance: Database verifies cursor provenance and snapshot compatibility; encoding alone is not trust.
- Original master acceptance: Reject forged, cross-Book and incompatible cursors; verify stable complete traversal.

#### OVL-297 — Public errors and protected diagnostics

- Common interfaces: common.
- Proposed obligation: Typed public error categories separate from protected diagnostic detail.
- External ownership and acceptance: Application and Infrastructure redact secrets; inject backend failures.
- Original master acceptance: Inject backend faults; verify no credentials, private records or internal connection details in public responses.

#### OVL-298 — Explicit backend capability selection

- Common interfaces: common.
- Proposed obligation: Explicit unsupported capability errors.
- External ownership and acceptance: Database owns backend selection; no implicit downgrade or fallback.
- Original master acceptance: Test wrong extension, unavailable backend, legacy file and required atomic-write capability; no silent downgrade.

#### OVL-299 — Complete legacy migration enumeration

- Common interfaces: common.
- Proposed obligation: Lossless streaming encoding and checked counts without fixed record cap.
- External ownership and acceptance: Database owns complete migration enumeration; verify records, edges and commitments.
- Original master acceptance: Migrate datasets exceeding 100000 records; verify all records, edges and financial commitments or explicitly refuse incomplete export.

#### OVL-300 — Migration readiness and source retention

- Common interfaces: common.
- Proposed obligation: Versioned manifest encoding and algorithm-tagged digests.
- External ownership and acceptance: Database owns migration activation and source retention; matching digest alone is insufficient.
- Original master acceptance: Inject failures at export, restore, verification and rename; retry safely, preserve source, prevent partial destination writes.


Remaining indirect findings: 0. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Batch 13 — Collective ownership and duplication elimination

Proposed controlling allocation for the retained working designs, not a source-level duplication audit. Consumer names denote semantic use, not Cargo dependencies. Root must not import specialist packages under R1; opaque references or caller-supplied evidence avoid reverse dependencies. Existing APIs and historical requirements remain until migration is verified. No original specialist design is replaced.

| Contract | Authority | Consumers | Responsibility | Nonduplication boundary | Required counterexample |
|---|---|---|---|---|---|
| CO-01 | root | currency units financial_math statistics actuarial valuation | Decimal representation and checked arithmetic | All consume the same decimal/integer/rational primitives; no local decimal wrapper with independent rounding. | Compare exact 0.1 + 0.2 across consumers; reject implicit float conversion. |
| CO-02 | root | currency valuation financial_math | Money representation and allocation | Currency supplies identity and denomination evidence; valuation supplies measurements; neither defines a second Money. | Allocate 1 across three recipients with explicit residual; sum equals 1. |
| CO-03 | currency | root market_data valuation internationalisation | Currency identity and denomination | Root holds opaque identity references without importing specialist registry; display symbols are not identity. | Reused code across two historical editions must not compare equal by code alone. |
| CO-04 | units | commodities financial_instruments valuation | Dimensional algebra and conversion | Commodity quality supplies context; Units owns conversion mathematics; no currency conversion via generic unit factor. | Reject addition of mass and volume without explicit contextual conversion. |
| CO-05 | root | units currency financial_math statistics actuarial valuation | Generic numerical approximation | One numerical algorithm family with precision and error evidence; specialist conventions remain local. | Nonterminating division without precision policy fails. |
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-07 | jurisdiction | standards classification contracts | Legal authority and territorial identity | Standards owns adoption evidence; domain policy decides applicability. | Overlapping authorities cannot be resolved by arbitrary first match. |
| CO-08 | classification | commodities financial_instruments economic_events standards | Generic scheme and mapping semantics | Specialists own their vocabulary and evidence, not independent crosswalk engines. | Broader mapping cannot be treated as exact equivalence. |
| CO-09 | standards | jurisdiction valuation financial_instruments | Standards editions and provision references | No recognition policy or legal applicability engine; preserve edition and adoption references. | Withdrawn edition remains resolvable for historical evidence. |
| CO-10 | internationalisation | currency calendar classification | Locale presentation and parsing | Canonical encoding stays in root; labels never replace identity. | Changing locale cannot change canonical amount bytes. |
| CO-11 | commodities | units market_data valuation | Commodity identity and quality specifications | Units owns conversions; Market Data owns observed prices; inventory owns holdings. | Grade mismatch prevents treating two quotes as interchangeable. |
| CO-12 | contracts | financial_instruments economic_events actuarial | Generic contractual rights, obligations and revisions | Instrument-specific terms extend shared references; domain Contracts owns lifecycle. | Amendment retains original revision and evidence. |
| CO-13 | financial_instruments | contracts market_data valuation actuarial | Instrument-specific terms and identity | Contract primitives reused; no holdings, SPPI decision or pricing engine. | Two instruments with same label but distinct terms remain distinct. |
| CO-14 | economic_events | contracts financial_instruments commodities | Economic occurrence semantics | No delivery queue, recognition decision or commitment receipt; reference effects only. | Duplicate delivery cannot create a second authoritative occurrence by itself. |
| CO-15 | financial_math | actuarial valuation | Financial discounting, compounding and solvers | Generic numerical algorithms delegated to root; specialist model decisions remain outside Common. | Multiple IRR roots returned explicitly, not arbitrary first root. |
| CO-16 | statistics | actuarial valuation financial_math | Probability, estimation and uncertainty | Financial conventions remain in Financial Math; model-specific assumptions remain with their owner. | Missing observations cannot become zero; invalid probability rejected. |
| CO-17 | actuarial | valuation financial_instruments | Life-contingent mathematical semantics | Use Statistics for probabilities and Financial Math for discounting; no insurance administration. | Survival probabilities and contingent cash flows reproduce under pinned assumptions. |
| CO-18 | market_data | currency valuation financial_instruments commodities | Observed quotes and market provenance | Currency owns identity; Banking approves rates; Valuation computes estimates. | Missing rate cannot become one; conflicting quotes retain provenance. |
| CO-19 | valuation | market_data financial_math statistics actuarial | Reusable valuation methods and result evidence | Consume observations and math; Accounting selects recognition policy; no authoritative posting. | Same pinned inputs and method reproduce result and error evidence. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-01 | root | currency valuation financial_math | Money wrappers | monetary/representation | Preserve currency binding and exact amount; adapters cannot round. | Round-trip historical large and fractional amounts. |
| DA-02 | root | units statistics actuarial | Decimal wrappers | numeric/decimal | Preserve scale-sensitive encodings separately from numeric equality. | Compare 1.00 and 1 numerically without rewriting historical bytes. |
| DA-03 | root | units calendar financial_math | Fraction implementations | numeric/fractions | Preserve exact numerator and denominator; reject zero denominator. | One third multiplied by three equals one exactly. |
| DA-04 | root | currency valuation financial_math | Rounding engines | numeric/rounding | Specialists select policy; root executes it. | Test positive and negative ties under each declared mode. |
| DA-05 | root | currency units valuation | Residual allocation algorithms | monetary/allocation | Money allocation uses exact totals; Units retains quantity-specific semantics using generic arithmetic. | Allocate negative and positive totals with stable tie ordering. |
| DA-06 | root | financial_math statistics actuarial valuation | Generic root solvers | numeric/approximation | Financial root selection and statistical estimation remain specialist policy. | Nonconvergence returns typed failure and bounds. |
| DA-07 | root | financial_math statistics actuarial valuation | Transcendental algorithms | numeric/approximation | No float fallback; retain precision and algorithm edition. | Check logarithm domain failure and bounded exp approximation. |
| DA-08 | root | statistics financial_math valuation | Generic exact sums | accumulation | Statistics owns estimators, not competing exact sum. | Permutation preserves exact sum. |
| DA-09 | currency | market_data internationalisation valuation | Currency code registries | identity/registry | Codes and symbols are aliases, not stable identity. | Reused historical code resolves only with edition/context. |
| DA-10 | currency | market_data valuation | Exchange pair orientation | conversion/rates | Market Data retains observation provenance; Banking approval remains external. | Reciprocal rate requires explicit precision and direction. |
| DA-11 | currency | units internationalisation | Denomination rules | denomination/subdivision | Units cannot treat currency as freely convertible dimension. | Nondecimal subdivision preserves exact fraction. |
| DA-12 | units | commodities valuation | Unit conversion tables | conversion/linear | Contextual density and quality evidence remain separate. | Reject mass-to-volume without contextual evidence. |
| DA-13 | units | commodities financial_instruments | Dimensional algebra | dimensions/algebra | Instrument contract multiplier remains instrument term. | Reject incompatible dimensions even with equal numeric value. |
| DA-14 | calendar | financial_math actuarial | Day-count algorithms | day_count/conventions | Financial Math supplies convention selection, not calendar implementation. | Compare leap-year Actual/Actual and 30/360 fixtures. |
| DA-15 | calendar | jurisdiction standards contracts market_data | Date interval predicates | intervals/boundaries | Each specialist owns meaning of effective interval. | Adjacent half-open intervals never overlap. |
| DA-16 | calendar | internationalisation market_data | Timezone resolution | temporal/zones | Presentation remains Internationalisation; observed instant stays immutable. | Ambiguous local time requires explicit resolution. |
| DA-17 | jurisdiction | standards contracts classification | Territorial identity | identity/authority | Adoption and contractual governing law remain distinct evidence. | Historical successor does not overwrite predecessor identity. |
| DA-18 | classification | commodities financial_instruments economic_events | Generic crosswalk logic | mappings/crosswalk | Specialists own vocabulary; mapping is not business classification decision. | Partial mapping cannot become exact. |
| DA-19 | standards | jurisdiction valuation financial_instruments | Standards edition lookup | editions/validity | Jurisdiction supplies legal context; Accounting selects applicable policy. | Withdrawn edition remains available historically. |
| DA-20 | internationalisation | currency calendar classification | Locale formatting | locale/identity | Canonical root encoding never uses locale. | Locale change leaves digest input unchanged. |
| DA-21 | commodities | market_data valuation units | Commodity grade definitions | grades/specifications | Market observations retain grade reference; Units handles conversion. | Different purity grades cannot be substituted silently. |
| DA-22 | contracts | financial_instruments economic_events actuarial | Generic rights and obligations | terms/rights | Instrument-specific payoffs remain Financial Instruments. | Amendment preserves prior revision. |
| DA-23 | contracts | financial_instruments economic_events | Agreement revision lineage | amendments/lineage | No lifecycle approval or persistence in Common. | Novation links but does not overwrite original. |
| DA-24 | financial_instruments | market_data valuation actuarial | Instrument terms and payoff descriptors | terms/cash_flows | Valuation evaluates payoff; Accounting classifies; no competing instrument identity. | Same ticker with distinct terms remains distinct. |
| DA-25 | economic_events | contracts financial_instruments commodities | Occurrence identity and causal links | relationships/causality | Root supplies IDs; Platform Events owns delivery; ledger owns commitments. | Redelivery cannot establish new occurrence or receipt. |
| DA-26 | financial_math | actuarial valuation | Discounting and compounding | time_value/discounting | Actuarial adds contingencies; Valuation selects method. | Same curve and convention yield same discount factor. |
| DA-27 | financial_math | valuation market_data | Curve interpolation | curves/interpolation | Market Data owns observed nodes, not interpolation authority. | Extrapolation without declared policy fails. |
| DA-28 | financial_math | actuarial valuation | Cash-flow present value | cash_flows/present_value | Cash-flow facts remain with source owner. | Irregular dated flows preserve date basis. |
| DA-29 | statistics | actuarial valuation | Probability distributions | distributions | Actuarial owns life-contingent interpretation. | Reject invalid probability and preserve tail error bound. |
| DA-30 | statistics | valuation actuarial | Sampling and simulation primitives | sampling/reproducibility | Specialists own model and scenario assumptions. | Pinned seed and algorithm reproduce sample sequence. |
| DA-31 | statistics | valuation financial_math | Statistical uncertainty | uncertainty/intervals | Numerical error remains root; valuation model uncertainty remains valuation. | Confidence interval cannot be presented as rounding error. |
| DA-32 | actuarial | valuation financial_instruments | Survival and mortality models | survival/transitions | Insurance and Pensions own business assumptions and decisions. | Survival remains monotone under valid single-decrement assumptions. |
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
| `COMMON-DESIGN.md` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `Cargo.toml` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `benches/accumulation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `benches/allocation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `benches/encoding.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `benches/hashing.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `benches/identifiers.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `benches/monetary.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/accumulation/incremental.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/accumulation/keyed.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/accumulation/merge.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/accumulation/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/accumulation/ordered.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/accumulation/signed_movement.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/accumulation/sum.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/clock.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/compatibility/deprecated_exports.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/compatibility/legacy_decimal.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/compatibility/legacy_decimal_text.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/compatibility/legacy_identifier.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/compatibility/legacy_payload.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/compatibility/legacy_rounding.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/compatibility/legacy_timestamp.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/compatibility/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/digest/algorithm.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/digest/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/digest/representation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/digest/validation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/hashing/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/hashing/sha256.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/hashing/streaming.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/hashing/verification.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/cryptography/mod.rs` | Private module declaration and qualified exports only. |
| `src/currencies.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/dates.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/document_money.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/binary/base64.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/binary/hexadecimal.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/binary/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/canonical/decimal.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/canonical/integer.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/canonical/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/canonical/ordering.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/canonical/text.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/mod.rs` | Private module declaration and qualified exports only. |
| `src/encoding/structured/extraction.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/structured/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/structured/presence.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/encoding/structured/validation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/errors/arithmetic.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/errors/compatibility.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/errors/conversion.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/errors/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/errors/representation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/errors/resource.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/errors/temporal.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/errors/validation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/foundation/capabilities.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/foundation/invariants.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/foundation/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/foundation/semantics.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/foundation/types.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/fx.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/hash.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/ids.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/iso_currencies.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/ledger.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/lib.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/allocation/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/allocation/proportional.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/allocation/reconciliation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/allocation/remainder.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/allocation/weighted.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/arithmetic/addition.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/arithmetic/comparison.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/arithmetic/division.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/arithmetic/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/arithmetic/multiplication.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/arithmetic/subtraction.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/conversion/exact.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/conversion/loss_detection.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/conversion/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/conversion/quantized.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/mod.rs` | Private module declaration and qualified exports only. |
| `src/monetary/representation/amount.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/representation/currency_amount.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/representation/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/representation/signed_amount.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/validation/amount.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/validation/currency_compatibility.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/validation/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/monetary/validation/scale.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/money.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/normal.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numbers.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/approximation/error_bounds.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/approximation/finite.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/approximation/interpolation.rs` | New candidate: generic interpolation, not financial curve conventions |
| `src/numeric/approximation/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/approximation/solvers.rs` | New candidate: generic root finding with explicit convergence |
| `src/numeric/approximation/tolerance.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/approximation/transcendental.rs` | New candidate: decimal approximation with error bounds |
| `src/numeric/decimal/arithmetic.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/decimal/canonical.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/decimal/comparison.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/decimal/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/decimal/parsing.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/decimal/representation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/fractions/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/fractions/percentage.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/fractions/ratio.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/fractions/rational.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/integer/checked.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/integer/conversion.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/integer/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/mod.rs` | Private module declaration and qualified exports only. |
| `src/numeric/precision/context.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/precision/exactness.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/precision/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/precision/representability.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/precision/scale.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/rounding/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/rounding/modes.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/rounding/quantization.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/numeric/rounding/residual.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/identifiers/generation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/identifiers/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/identifiers/namespace.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/identifiers/parsing.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/identifiers/representation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/identifiers/validation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/mod.rs` | Private module declaration and qualified exports only. |
| `src/primitives/ranges/bounds.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/ranges/intervals.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/ranges/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/sequences/exhaustion.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/sequences/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/sequences/progression.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/sequences/representation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/values/comparison.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/values/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/values/presence.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/values/typed_value.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/versions/comparison.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/versions/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/versions/progression.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/primitives/versions/representation.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/civil_date.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/clocks/contract.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/clocks/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/clocks/supplied.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/clocks/system.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/duration.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/instant.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/interval.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/offset.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/temporal/parsing.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/validation/mod.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/validation/numeric.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/validation/presence.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/validation/range.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/validation/resource_budget.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `src/validation/text.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `test_vectors/arithmeticvectors.json` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `test_vectors/compatibilityvectors.json` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `test_vectors/cryptographicvectors.json` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `test_vectors/manifest.json` | New candidate: versioned vector identity and digest manifest |
| `test_vectors/monetaryvectors.json` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `test_vectors/temporalvectors.json` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/allocationcases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/arithmeticcases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/compatibilitycases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/concurrencycases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/conformance.rs` | New candidate: Cargo-discoverable integration harness for nested test groups |
| `tests/conformancecases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/cryptographycases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/determinismcases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/encodingcases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/identifierscases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/monetarycases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/precisioncases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/propertiescases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/resource_limitscases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |
| `tests/secret.rs` | Retained baseline or proposed root tree entry; qualify responsibility against sections 2–3. |
| `tests/temporalcases.rs` | Proposed grouped conformance data or harness module; tests require explicit Cargo discovery. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 15 — Common physical inventory tranche 1

Candidate paths are derived from the retained root tree and specialist semantic contracts. Root-internal placement is provisional; no repository rescan, source creation, Cargo change or physical deletion. Original specialist recovery remains blocked.

| Component | Candidate paths |
|---|---:|
| actuarial | 19 |
| calendar | 16 |
| classification | 17 |
| commodities | 17 |
| contracts | 14 |
| currency | 13 |
| economic_events | 17 |
| financial_instruments | 16 |
| financial_math | 21 |
| internationalisation | 17 |
| jurisdiction | 17 |
| market_data | 20 |
| root | 186 |
| standards | 17 |
| statistics | 22 |
| units | 13 |
| valuation | 22 |
| Total | 464 |

Next: reconcile physical aliases, expand missing DA module families, qualify supporting specifications, test harnesses, per-file responsibilities and dependency graph.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|
| `test_vectors/arithmeticvectors.json` | `test_vectors/arithmetic/vectors.json` | Correct concatenated vector path; manifest binds canonical path and schema. |
| `test_vectors/compatibilityvectors.json` | `test_vectors/compatibility/vectors.json` | Correct concatenated vector path; manifest binds canonical path and schema. |
| `test_vectors/cryptographicvectors.json` | `test_vectors/cryptographic/vectors.json` | Correct concatenated vector path; manifest binds canonical path and schema. |
| `test_vectors/monetaryvectors.json` | `test_vectors/monetary/vectors.json` | Correct concatenated vector path; manifest binds canonical path and schema. |
| `test_vectors/temporalvectors.json` | `test_vectors/temporal/vectors.json` | Correct concatenated vector path; manifest binds canonical path and schema. |
| `tests/allocationcases.rs` | `tests/allocation/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/arithmeticcases.rs` | `tests/arithmetic/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/compatibilitycases.rs` | `tests/compatibility/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/concurrencycases.rs` | `tests/concurrency/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/conformancecases.rs` | `tests/conformance/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/cryptographycases.rs` | `tests/cryptography/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/determinismcases.rs` | `tests/determinism/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/encodingcases.rs` | `tests/encoding/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/identifierscases.rs` | `tests/identifiers/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/monetarycases.rs` | `tests/monetary/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/precisioncases.rs` | `tests/precision/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/propertiescases.rs` | `tests/properties/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/resource_limitscases.rs` | `tests/resource_limits/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |
| `tests/temporalcases.rs` | `tests/temporal/cases.rs` | Correct concatenated inventory path; nested cases wired by explicit harness path, not independent test binaries. |

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/EXACT-NUMERIC-SEMANTICS.md` | Define decimal equality, rational conversion, rounding and approximation error; distinguish exact and inexact outcomes. |
| `specifications/MONETARY-SEMANTICS.md` | Specify currency identity, conservation, signed values and explicit quantisation; no ledger posting rules. |
| `specifications/CANONICAL-ENCODING.md` | Define versioned canonical primitive bytes and malformed input rejection; exclude ledger commitment schemas. |
| `specifications/RESOURCE-AND-FAILURE-MODEL.md` | Specify caller budgets, cancellation and typed exhaustion without business caps or partial success. |
| `conformance/PORTABLE-CONFORMANCE.md` | Specify independent decimal and encoding vectors, platform reproducibility and historical compatibility. |
| `tests/cross_component.rs` | Exercise shared money, currency, units, calendar and numerical composition without independent implementations. |
| `tests/specialists.rs` | Explicitly include each of sixteen nested specialist contracts as uniquely named modules; fail if a specialist is omitted. |
| `benches/numerical.rs` | Measure precision and magnitude scaling with configurable inputs; verify outputs before measuring. |
| `examples/exact_money.rs` | Demonstrate explicit currency identity, exact addition and rejected incompatible currencies. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `COMMON-DESIGN.md`
- `Cargo.toml`
- `benches/accumulation.rs`
- `benches/allocation.rs`
- `benches/encoding.rs`
- `benches/hashing.rs`
- `benches/identifiers.rs`
- `benches/monetary.rs`
- `benches/numerical.rs`
- `conformance/PORTABLE-CONFORMANCE.md`
- `examples/exact_money.rs`
- `specifications/CANONICAL-ENCODING.md`
- `specifications/EXACT-NUMERIC-SEMANTICS.md`
- `specifications/MONETARY-SEMANTICS.md`
- `specifications/RESOURCE-AND-FAILURE-MODEL.md`
- `src/accumulation/incremental.rs`
- `src/accumulation/keyed.rs`
- `src/accumulation/merge.rs`
- `src/accumulation/mod.rs`
- `src/accumulation/ordered.rs`
- `src/accumulation/signed_movement.rs`
- `src/accumulation/sum.rs`
- `src/clock.rs`
- `src/compatibility/deprecated_exports.rs`
- `src/compatibility/legacy_decimal.rs`
- `src/compatibility/legacy_decimal_text.rs`
- `src/compatibility/legacy_identifier.rs`
- `src/compatibility/legacy_payload.rs`
- `src/compatibility/legacy_rounding.rs`
- `src/compatibility/legacy_timestamp.rs`
- `src/compatibility/mod.rs`
- `src/cryptography/digest/algorithm.rs`
- `src/cryptography/digest/mod.rs`
- `src/cryptography/digest/representation.rs`
- `src/cryptography/digest/validation.rs`
- `src/cryptography/hashing/mod.rs`
- `src/cryptography/hashing/sha256.rs`
- `src/cryptography/hashing/streaming.rs`
- `src/cryptography/hashing/verification.rs`
- `src/cryptography/mod.rs`
- `src/currencies.rs`
- `src/dates.rs`
- `src/document_money.rs`
- `src/encoding/binary/base64.rs`
- `src/encoding/binary/hexadecimal.rs`
- `src/encoding/binary/mod.rs`
- `src/encoding/canonical/decimal.rs`
- `src/encoding/canonical/integer.rs`
- `src/encoding/canonical/mod.rs`
- `src/encoding/canonical/ordering.rs`
- `src/encoding/canonical/text.rs`
- `src/encoding/mod.rs`
- `src/encoding/structured/extraction.rs`
- `src/encoding/structured/mod.rs`
- `src/encoding/structured/presence.rs`
- `src/encoding/structured/validation.rs`
- `src/errors/arithmetic.rs`
- `src/errors/compatibility.rs`
- `src/errors/conversion.rs`
- `src/errors/mod.rs`
- `src/errors/representation.rs`
- `src/errors/resource.rs`
- `src/errors/temporal.rs`
- `src/errors/validation.rs`
- `src/foundation/capabilities.rs`
- `src/foundation/invariants.rs`
- `src/foundation/mod.rs`
- `src/foundation/semantics.rs`
- `src/foundation/types.rs`
- `src/fx.rs`
- `src/hash.rs`
- `src/ids.rs`
- `src/iso_currencies.rs`
- `src/ledger.rs`
- `src/lib.rs`
- `src/monetary/allocation/mod.rs`
- `src/monetary/allocation/proportional.rs`
- `src/monetary/allocation/reconciliation.rs`
- `src/monetary/allocation/remainder.rs`
- `src/monetary/allocation/weighted.rs`
- `src/monetary/arithmetic/addition.rs`
- `src/monetary/arithmetic/comparison.rs`
- `src/monetary/arithmetic/division.rs`
- `src/monetary/arithmetic/mod.rs`
- `src/monetary/arithmetic/multiplication.rs`
- `src/monetary/arithmetic/subtraction.rs`
- `src/monetary/conversion/exact.rs`
- `src/monetary/conversion/loss_detection.rs`
- `src/monetary/conversion/mod.rs`
- `src/monetary/conversion/quantized.rs`
- `src/monetary/mod.rs`
- `src/monetary/representation/amount.rs`
- `src/monetary/representation/currency_amount.rs`
- `src/monetary/representation/mod.rs`
- `src/monetary/representation/signed_amount.rs`
- `src/monetary/validation/amount.rs`
- `src/monetary/validation/currency_compatibility.rs`
- `src/monetary/validation/mod.rs`
- `src/monetary/validation/scale.rs`
- `src/money.rs`
- `src/normal.rs`
- `src/numbers.rs`
- `src/numeric/approximation/error_bounds.rs`
- `src/numeric/approximation/finite.rs`
- `src/numeric/approximation/interpolation.rs`
- `src/numeric/approximation/mod.rs`
- `src/numeric/approximation/solvers.rs`
- `src/numeric/approximation/tolerance.rs`
- `src/numeric/approximation/transcendental.rs`
- `src/numeric/decimal/arithmetic.rs`
- `src/numeric/decimal/canonical.rs`
- `src/numeric/decimal/comparison.rs`
- `src/numeric/decimal/mod.rs`
- `src/numeric/decimal/parsing.rs`
- `src/numeric/decimal/representation.rs`
- `src/numeric/fractions/mod.rs`
- `src/numeric/fractions/percentage.rs`
- `src/numeric/fractions/ratio.rs`
- `src/numeric/fractions/rational.rs`
- `src/numeric/integer/checked.rs`
- `src/numeric/integer/conversion.rs`
- `src/numeric/integer/mod.rs`
- `src/numeric/mod.rs`
- `src/numeric/precision/context.rs`
- `src/numeric/precision/exactness.rs`
- `src/numeric/precision/mod.rs`
- `src/numeric/precision/representability.rs`
- `src/numeric/precision/scale.rs`
- `src/numeric/rounding/mod.rs`
- `src/numeric/rounding/modes.rs`
- `src/numeric/rounding/quantization.rs`
- `src/numeric/rounding/residual.rs`
- `src/primitives/identifiers/generation.rs`
- `src/primitives/identifiers/mod.rs`
- `src/primitives/identifiers/namespace.rs`
- `src/primitives/identifiers/parsing.rs`
- `src/primitives/identifiers/representation.rs`
- `src/primitives/identifiers/validation.rs`
- `src/primitives/mod.rs`
- `src/primitives/ranges/bounds.rs`
- `src/primitives/ranges/intervals.rs`
- `src/primitives/ranges/mod.rs`
- `src/primitives/sequences/exhaustion.rs`
- `src/primitives/sequences/mod.rs`
- `src/primitives/sequences/progression.rs`
- `src/primitives/sequences/representation.rs`
- `src/primitives/values/comparison.rs`
- `src/primitives/values/mod.rs`
- `src/primitives/values/presence.rs`
- `src/primitives/values/typed_value.rs`
- `src/primitives/versions/comparison.rs`
- `src/primitives/versions/mod.rs`
- `src/primitives/versions/progression.rs`
- `src/primitives/versions/representation.rs`
- `src/temporal/civil_date.rs`
- `src/temporal/clocks/contract.rs`
- `src/temporal/clocks/mod.rs`
- `src/temporal/clocks/supplied.rs`
- `src/temporal/clocks/system.rs`
- `src/temporal/duration.rs`
- `src/temporal/instant.rs`
- `src/temporal/interval.rs`
- `src/temporal/mod.rs`
- `src/temporal/offset.rs`
- `src/temporal/parsing.rs`
- `src/validation/mod.rs`
- `src/validation/numeric.rs`
- `src/validation/presence.rs`
- `src/validation/range.rs`
- `src/validation/resource_budget.rs`
- `src/validation/text.rs`
- `test_vectors/arithmetic/vectors.json`
- `test_vectors/compatibility/vectors.json`
- `test_vectors/cryptographic/vectors.json`
- `test_vectors/manifest.json`
- `test_vectors/monetary/vectors.json`
- `test_vectors/temporal/vectors.json`
- `tests/allocation/cases.rs`
- `tests/arithmetic/cases.rs`
- `tests/compatibility/cases.rs`
- `tests/concurrency/cases.rs`
- `tests/conformance.rs`
- `tests/conformance/cases.rs`
- `tests/cross_component.rs`
- `tests/cryptography/cases.rs`
- `tests/determinism/cases.rs`
- `tests/encoding/cases.rs`
- `tests/identifiers/cases.rs`
- `tests/monetary/cases.rs`
- `tests/precision/cases.rs`
- `tests/properties/cases.rs`
- `tests/resource_limits/cases.rs`
- `tests/secret.rs`
- `tests/specialists.rs`
- `tests/temporal/cases.rs`


## Batch 16 — Common physical inventory correction

464 prior candidates; 20 path dispositions (including one semantic alias into an existing candidate), one empty module candidate retired, 25 new supporting candidates. Current unique candidate count: 487. No source-level deletion or implementation approval.

| Component | Candidates |
|---|---:|
| root | 195 |
| currency | 14 |
| financial_instruments | 17 |
| units | 14 |
| commodities | 18 |
| jurisdiction | 18 |
| calendar | 17 |
| classification | 18 |
| standards | 18 |
| market_data | 21 |
| valuation | 23 |
| financial_math | 20 |
| actuarial | 20 |
| economic_events | 18 |
| contracts | 15 |
| statistics | 23 |
| internationalisation | 18 |

Original specialist designs remain unavailable. Next: individual file contracts and semantic prerequisite qualification.


## Batch 17 — Individual numerical and monetary file contracts

Proposed semantic contracts; prerequisites below are selected semantic anchors, not exhaustive Rust imports. All paths relative to Common src unless explicitly prefixed. No source implementation or physical deletion authorized. Every contract must use typed failures and caller resource budgets; no floats, silent rounding or ledger authority.

### FC-001 — `src/numeric/decimal/representation.rs`

- **Responsibility:** Exact coefficient and signed scale
- **Inputs:** Integer coefficient and scale
- **Outputs:** Validated decimal
- **Invariant:** No float conversion or fixed monetary scale
- **Failure:** Unrepresentable scale or budget exhaustion
- **Prerequisite anchor:** numeric/integer/checked
- **Acceptance counterexample:** Equal values with different scales compare equal; huge coefficient survives.

### FC-002 — `src/numeric/decimal/parsing.rs`

- **Responsibility:** Strict decimal text parser
- **Inputs:** Text and explicit grammar version
- **Outputs:** Exact decimal
- **Invariant:** No implicit locale or rounding
- **Failure:** Malformed text or exhausted budget
- **Prerequisite anchor:** numeric/decimal/representation
- **Acceptance counterexample:** Reject NaN, infinity and ambiguous separators.

### FC-003 — `src/numeric/decimal/comparison.rs`

- **Responsibility:** Exact total numerical ordering
- **Inputs:** Two decimals
- **Outputs:** Ordering
- **Invariant:** Scale alignment must preserve value
- **Failure:** Resource exhaustion
- **Prerequisite anchor:** numeric/decimal/representation
- **Acceptance counterexample:** Compare negative values and unequal scales without rounding.

### FC-004 — `src/numeric/decimal/arithmetic.rs`

- **Responsibility:** Exact addition subtraction multiplication and division classification
- **Inputs:** Decimals and operation
- **Outputs:** Exact decimal or rational result
- **Invariant:** Nonterminating quotient not silently rounded
- **Failure:** Zero divisor or budget exhaustion
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** 1/3 remains rational; 0.1+0.2 equals 0.3.

### FC-005 — `src/numeric/decimal/canonical.rs`

- **Responsibility:** Canonical decimal semantic normalization
- **Inputs:** Exact decimal and version
- **Outputs:** Normalized decimal
- **Invariant:** Equivalent values normalize identically; historical bytes remain separate
- **Failure:** Unsupported version
- **Prerequisite anchor:** numeric/decimal/representation
- **Acceptance counterexample:** Negative zero and trailing zeros normalize under same version.

### FC-006 — `src/numeric/integer/checked.rs`

- **Responsibility:** Checked integer operations
- **Inputs:** Integers and operation
- **Outputs:** Exact integer or typed failure
- **Invariant:** No wraparound
- **Failure:** Overflow of bounded representation or budget exhaustion
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Maximum bounded integer plus one never wraps.

### FC-007 — `src/numeric/integer/conversion.rs`

- **Responsibility:** Lossless integer conversion
- **Inputs:** Integer and target representation
- **Outputs:** Converted integer
- **Invariant:** No truncation or saturation
- **Failure:** Out of range
- **Prerequisite anchor:** numeric/integer/checked
- **Acceptance counterexample:** Negative to unsigned fails.

### FC-008 — `src/numeric/fractions/rational.rs`

- **Responsibility:** Reduced exact rational representation
- **Inputs:** Numerator and denominator
- **Outputs:** Normalized rational
- **Invariant:** Positive denominator; zero represented uniquely
- **Failure:** Zero denominator
- **Prerequisite anchor:** numeric/integer/checked
- **Acceptance counterexample:** 2/6 equals 1/3; zero denominator rejected.

### FC-009 — `src/numeric/fractions/ratio.rs`

- **Responsibility:** Dimensionless exact ratio
- **Inputs:** Comparable quantities
- **Outputs:** Rational ratio
- **Invariant:** Denominator nonzero; units compatible
- **Failure:** Undefined ratio or incompatible units
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** 0/0 is not zero.

### FC-010 — `src/numeric/fractions/percentage.rs`

- **Responsibility:** Explicit percentage convention
- **Inputs:** Exact ratio or percentage
- **Outputs:** Exact converted value
- **Invariant:** Factor 100 explicit; no rounding
- **Failure:** Invalid representation
- **Prerequisite anchor:** numeric/fractions/ratio
- **Acceptance counterexample:** 1/8 converts to 12.5 percent exactly.

### FC-011 — `src/numeric/precision/context.rs`

- **Responsibility:** Explicit approximation and resource policy
- **Inputs:** Requested precision, rounding and budget
- **Outputs:** Validated context
- **Invariant:** No implicit global precision
- **Failure:** Unsupported policy or invalid budget
- **Prerequisite anchor:** numeric/rounding/modes
- **Acceptance counterexample:** Concurrent contexts cannot change each other.

### FC-012 — `src/numeric/precision/exactness.rs`

- **Responsibility:** Classify exact versus approximate results
- **Inputs:** Result and evidence
- **Outputs:** Exactness classification
- **Invariant:** Approximation cannot masquerade as exact
- **Failure:** Missing error evidence
- **Prerequisite anchor:** numeric/precision/context
- **Acceptance counterexample:** Rounded 1/3 never marked exact.

### FC-013 — `src/numeric/precision/representability.rs`

- **Responsibility:** Determine exact decimal representability
- **Inputs:** Reduced rational and target scale policy
- **Outputs:** Representability result
- **Invariant:** Denominator factors determine termination
- **Failure:** Budget exhaustion
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** 1/8 terminates; 1/3 does not.

### FC-014 — `src/numeric/precision/scale.rs`

- **Responsibility:** Checked scale manipulation
- **Inputs:** Scale and requested change
- **Outputs:** Validated scale
- **Invariant:** No implicit quantization
- **Failure:** Scale overflow
- **Prerequisite anchor:** numeric/integer/checked
- **Acceptance counterexample:** Extreme scale difference fails explicitly.

### FC-015 — `src/numeric/rounding/modes.rs`

- **Responsibility:** Define explicit rounding conventions
- **Inputs:** Versioned mode identifier
- **Outputs:** Validated mode
- **Invariant:** Unknown mode never defaults
- **Failure:** Unsupported mode
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Half-even and half-away distinguish 2.5.

### FC-016 — `src/numeric/rounding/quantization.rs`

- **Responsibility:** Round to explicit quantum
- **Inputs:** Exact rational, quantum and mode
- **Outputs:** Rounded decimal plus residual
- **Invariant:** Original equals rounded plus residual
- **Failure:** Invalid quantum or mode
- **Prerequisite anchor:** numeric/rounding/modes
- **Acceptance counterexample:** Negative ties obey selected mode.

### FC-017 — `src/numeric/rounding/residual.rs`

- **Responsibility:** Represent exact quantization difference
- **Inputs:** Original and rounded value
- **Outputs:** Exact residual
- **Invariant:** Conservation identity
- **Failure:** Incompatible representation
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** Residual reconstructs original 1/3 exactly.

### FC-018 — `src/numeric/approximation/error_bounds.rs`

- **Responsibility:** Represent certified error enclosure
- **Inputs:** Approximate value and bounds
- **Outputs:** Validated enclosure
- **Invariant:** Lower bound <= true value <= upper bound requires evidence
- **Failure:** Invalid or uncertified enclosure
- **Prerequisite anchor:** numeric/decimal/comparison
- **Acceptance counterexample:** Reject inverted interval.

### FC-019 — `src/numeric/approximation/finite.rs`

- **Responsibility:** Validate finite decimal approximation outcomes
- **Inputs:** Candidate result and evidence
- **Outputs:** Finite typed outcome
- **Invariant:** No NaN or infinity sentinel
- **Failure:** Nonconvergence or undefined domain
- **Prerequisite anchor:** numeric/approximation/error_bounds
- **Acceptance counterexample:** Overflow cannot become infinity.

### FC-020 — `src/numeric/approximation/tolerance.rs`

- **Responsibility:** Evaluate explicit stopping tolerance
- **Inputs:** Residual bound and tolerance
- **Outputs:** Satisfied or unsatisfied
- **Invariant:** Nonnegative tolerance; no hidden threshold
- **Failure:** Invalid tolerance
- **Prerequisite anchor:** numeric/approximation/error_bounds
- **Acceptance counterexample:** Zero tolerance cannot accept nonzero residual.

### FC-021 — `src/numeric/approximation/interpolation.rs`

- **Responsibility:** Generic numerical interpolation
- **Inputs:** Ordered knots, query and method
- **Outputs:** Exact or bounded result
- **Invariant:** Duplicate knots and extrapolation policy explicit
- **Failure:** Invalid knots or unsupported extrapolation
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** Linear midpoint exact; duplicate abscissa rejected.

### FC-022 — `src/numeric/approximation/solvers.rs`

- **Responsibility:** Bounded deterministic root solving
- **Inputs:** Function contract, bracket, tolerance and budget
- **Outputs:** Root enclosure or failure
- **Invariant:** No convergence claim without evidence
- **Failure:** No bracket, cancellation or exhaustion
- **Prerequisite anchor:** numeric/approximation/tolerance
- **Acceptance counterexample:** Nonconvergent function returns failure.

### FC-023 — `src/numeric/approximation/transcendental.rs`

- **Responsibility:** Decimal exp log and related approximations
- **Inputs:** Exact argument, function and precision context
- **Outputs:** Certified approximation
- **Invariant:** Domain and error bounds explicit; no float fallback
- **Failure:** Domain error or nonconvergence
- **Prerequisite anchor:** numeric/approximation/error_bounds
- **Acceptance counterexample:** log(1)=0; log(0) rejected.

### FC-024 — `src/monetary/representation/amount.rs`

- **Responsibility:** Canonical Money amount representation
- **Inputs:** Exact decimal
- **Outputs:** Money value
- **Invariant:** Single authoritative representation
- **Failure:** Invalid decimal or budget exhaustion
- **Prerequisite anchor:** numeric/decimal/representation
- **Acceptance counterexample:** More than six fractional places retained internally.

### FC-025 — `src/monetary/representation/currency_amount.rs`

- **Responsibility:** Bind amount to stable currency identity
- **Inputs:** Money and currency reference
- **Outputs:** Currency-tagged amount
- **Invariant:** Identity not inferred from display code
- **Failure:** Missing or ambiguous identity
- **Prerequisite anchor:** monetary/representation/amount
- **Acceptance counterexample:** Same code reused historically does not imply same currency.

### FC-026 — `src/monetary/representation/signed_amount.rs`

- **Responsibility:** Signed monetary view
- **Inputs:** Money and sign semantics
- **Outputs:** Signed amount
- **Invariant:** No independent numeric storage engine
- **Failure:** Invalid sign encoding
- **Prerequisite anchor:** monetary/representation/amount
- **Acceptance counterexample:** Negative values retained without imposing ledger side rules.

### FC-027 — `src/monetary/arithmetic/addition.rs`

- **Responsibility:** Exact monetary addition
- **Inputs:** Compatible amounts
- **Outputs:** Exact sum
- **Invariant:** No mixed currency addition
- **Failure:** Currency mismatch
- **Prerequisite anchor:** monetary/validation/currency_compatibility
- **Acceptance counterexample:** USD plus EUR rejected.

### FC-028 — `src/monetary/arithmetic/subtraction.rs`

- **Responsibility:** Exact monetary difference
- **Inputs:** Compatible amounts
- **Outputs:** Exact difference
- **Invariant:** No implicit nonnegative restriction
- **Failure:** Currency mismatch
- **Prerequisite anchor:** monetary/validation/currency_compatibility
- **Acceptance counterexample:** Smaller minus larger yields negative amount.

### FC-029 — `src/monetary/arithmetic/comparison.rs`

- **Responsibility:** Compare compatible monetary amounts
- **Inputs:** Two amounts
- **Outputs:** Ordering
- **Invariant:** No comparison by currency code alone
- **Failure:** Currency mismatch
- **Prerequisite anchor:** monetary/validation/currency_compatibility
- **Acceptance counterexample:** Different historical identities rejected.

### FC-030 — `src/monetary/arithmetic/multiplication.rs`

- **Responsibility:** Scale amount by exact scalar
- **Inputs:** Money and rational factor
- **Outputs:** Exact amount or rational intermediate
- **Invariant:** No currency change or implicit rounding
- **Failure:** Budget exhaustion
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** Multiply 0.01 by 1/3 retains exact intermediate.

### FC-031 — `src/monetary/arithmetic/division.rs`

- **Responsibility:** Divide amount by scalar or compatible amount
- **Inputs:** Money and divisor
- **Outputs:** Exact amount intermediate or ratio
- **Invariant:** Result dimension explicit
- **Failure:** Zero divisor or currency mismatch
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** Division by zero typed failure.

### FC-032 — `src/monetary/conversion/exact.rs`

- **Responsibility:** Lossless representation conversion
- **Inputs:** Money and target representation
- **Outputs:** Equivalent value
- **Invariant:** No exchange rate selection
- **Failure:** Nonrepresentable target
- **Prerequisite anchor:** numeric/precision/representability
- **Acceptance counterexample:** Reject lossy fixed-scale conversion.

### FC-033 — `src/monetary/conversion/loss_detection.rs`

- **Responsibility:** Detect conversion loss
- **Inputs:** Original and candidate value
- **Outputs:** Exact loss evidence
- **Invariant:** No tolerance-based equality
- **Failure:** Incompatible currency
- **Prerequisite anchor:** monetary/arithmetic/subtraction
- **Acceptance counterexample:** One smallest nonzero residual detected.

### FC-034 — `src/monetary/conversion/quantized.rs`

- **Responsibility:** Explicit monetary quantization
- **Inputs:** Money, quantum and mode
- **Outputs:** Amount plus residual
- **Invariant:** Conservation; policy supplied externally
- **Failure:** Invalid quantum
- **Prerequisite anchor:** numeric/rounding/quantization
- **Acceptance counterexample:** Six-place boundary rejects or explicitly quantizes per version.

### FC-035 — `src/monetary/allocation/proportional.rs`

- **Responsibility:** Allocate by exact proportions
- **Inputs:** Amount, shares and policy
- **Outputs:** Allocation with residual evidence
- **Invariant:** Sum equals original
- **Failure:** Invalid shares or infeasible quantum
- **Prerequisite anchor:** monetary/allocation/remainder
- **Acceptance counterexample:** Split 0.01 across three recipients conserves total.

### FC-036 — `src/monetary/allocation/weighted.rs`

- **Responsibility:** Allocate using normalized weights
- **Inputs:** Amount and weights
- **Outputs:** Conserved allocation
- **Invariant:** Nonnegative weights and nonzero total
- **Failure:** All-zero weights
- **Prerequisite anchor:** monetary/allocation/proportional
- **Acceptance counterexample:** Zero weight receives no allocation.

### FC-037 — `src/monetary/allocation/remainder.rs`

- **Responsibility:** Distribute quantization residual deterministically
- **Inputs:** Exact shares, quantum and stable tie keys
- **Outputs:** Adjusted shares
- **Invariant:** No iteration-order dependence
- **Failure:** Infeasible quantum or duplicate tie keys
- **Prerequisite anchor:** numeric/rounding/residual
- **Acceptance counterexample:** Permutation preserves recipient results.

### FC-038 — `src/monetary/allocation/reconciliation.rs`

- **Responsibility:** Verify allocation conservation
- **Inputs:** Original and allocated amounts
- **Outputs:** Conservation evidence
- **Invariant:** Exact equality in same currency
- **Failure:** Mismatch or missing share
- **Prerequisite anchor:** monetary/arithmetic/addition
- **Acceptance counterexample:** One-unit shortfall rejected.

### FC-039 — `src/monetary/validation/amount.rs`

- **Responsibility:** Validate monetary representation
- **Inputs:** Candidate amount
- **Outputs:** Validated amount
- **Invariant:** No business-specific magnitude cap
- **Failure:** Invalid representation or budget exhaustion
- **Prerequisite anchor:** monetary/representation/amount
- **Acceptance counterexample:** Negative amount valid as generic Money.

### FC-040 — `src/monetary/validation/currency_compatibility.rs`

- **Responsibility:** Validate identity equivalence
- **Inputs:** Two currency references
- **Outputs:** Compatibility evidence
- **Invariant:** No implicit FX or redenomination
- **Failure:** Different or unresolved identities
- **Prerequisite anchor:** monetary/representation/currency_amount
- **Acceptance counterexample:** Reused code does not imply compatibility.

### FC-041 — `src/monetary/validation/scale.rs`

- **Responsibility:** Validate explicit boundary scale
- **Inputs:** Amount and versioned boundary rule
- **Outputs:** Validated boundary result
- **Invariant:** Internal scale unrestricted by wire rule
- **Failure:** Nonzero excess fractional digits
- **Prerequisite anchor:** numeric/precision/scale
- **Acceptance counterexample:** Trailing zero accepted if lossless; nonzero excess rejected.

Coverage: 41/487 candidates individually contracted in this stage; 446 remain. Module entry points, legacy facades and specialist files remain pending.


## Batch 18 — Foundational, identifier, accumulation and temporal file contracts

Proposed semantic contracts; prerequisites are anchors, not approved imports. Calendar owns calendar conventions and timezone resolution; root owns primitive representations and generic intervals. No source inspection or implementation.

### FC-042 — `src/foundation/types.rs`

- **Responsibility:** Shared opaque scalar and marker types
- **Inputs:** Validated scalar and type marker
- **Outputs:** Typed value
- **Invariant:** No competing Money or domain identity
- **Failure:** Invalid representation
- **Prerequisite anchor:** numeric representation
- **Acceptance counterexample:** Reject constructing a monetary value through a generic unchecked scalar.

### FC-043 — `src/foundation/semantics.rs`

- **Responsibility:** Declare exactness and interpretation metadata
- **Inputs:** Semantic version and declared interpretation
- **Outputs:** Validated semantic descriptor
- **Invariant:** Interpretation is explicit and versioned
- **Failure:** Unknown interpretation
- **Prerequisite anchor:** version representation
- **Acceptance counterexample:** Reject interpreting an unknown precision convention as exact.

### FC-044 — `src/foundation/invariants.rs`

- **Responsibility:** Compose generic invariant predicates
- **Inputs:** Value and named predicates
- **Outputs:** Validated result or violations
- **Invariant:** All required predicates must pass
- **Failure:** Failed or unavailable predicate
- **Prerequisite anchor:** errors/validation
- **Acceptance counterexample:** One failed predicate cannot yield success.

### FC-045 — `src/foundation/capabilities.rs`

- **Responsibility:** Describe supported primitive operations
- **Inputs:** Operation and implementation descriptor
- **Outputs:** Capability evidence
- **Invariant:** Support is explicit, not inferred from availability
- **Failure:** Unsupported operation
- **Prerequisite anchor:** foundation/semantics
- **Acceptance counterexample:** Reject unsupported exact conversion instead of rounding.

### FC-046 — `src/errors/arithmetic.rs`

- **Responsibility:** Classify arithmetic failures
- **Inputs:** Operation failure category
- **Outputs:** Typed arithmetic error
- **Invariant:** Undefined and overflow distinct
- **Failure:** Unrecognized category at decode
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Division by zero distinct from nonconvergence.

### FC-047 — `src/errors/compatibility.rs`

- **Responsibility:** Classify unsupported versions and migration failures
- **Inputs:** Version and compatibility outcome
- **Outputs:** Typed compatibility error
- **Invariant:** No unknown version defaults
- **Failure:** Malformed error encoding
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Unknown format remains unsupported.

### FC-048 — `src/errors/conversion.rs`

- **Responsibility:** Classify conversion failures
- **Inputs:** Source and target representation categories
- **Outputs:** Typed conversion error
- **Invariant:** Loss and incompatibility distinct
- **Failure:** Malformed category
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Precision loss distinct from currency mismatch.

### FC-049 — `src/errors/representation.rs`

- **Responsibility:** Classify malformed primitive values
- **Inputs:** Representation category and safe location
- **Outputs:** Typed representation error
- **Invariant:** No raw secret payload
- **Failure:** Invalid diagnostic metadata
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Malformed decimal does not leak original sensitive text.

### FC-050 — `src/errors/resource.rs`

- **Responsibility:** Represent exhausted computation budgets
- **Inputs:** Resource kind and budget outcome
- **Outputs:** Typed resource error
- **Invariant:** Exhaustion never means invalid financial value
- **Failure:** Invalid budget metadata
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Memory budget failure is not zero result.

### FC-051 — `src/errors/temporal.rs`

- **Responsibility:** Classify temporal failures
- **Inputs:** Temporal operation and failure category
- **Outputs:** Typed temporal error
- **Invariant:** Ambiguity distinct from invalid date
- **Failure:** Invalid category
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Ambiguous local time not silently resolved.

### FC-052 — `src/errors/validation.rs`

- **Responsibility:** Represent failed generic predicates
- **Inputs:** Predicate identifier and safe evidence
- **Outputs:** Typed validation error
- **Invariant:** Unknown evidence never implies success
- **Failure:** Malformed predicate identifier
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Missing evidence differs from false predicate.

### FC-053 — `src/primitives/identifiers/representation.rs`

- **Responsibility:** Opaque typed identifier representation
- **Inputs:** Validated identifier bytes and namespace
- **Outputs:** Typed identifier
- **Invariant:** No implicit cross-namespace equality
- **Failure:** Invalid representation
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Same bytes in two namespaces remain distinct.

### FC-054 — `src/primitives/identifiers/namespace.rs`

- **Responsibility:** Define identifier scope descriptors
- **Inputs:** Namespace and scope labels
- **Outputs:** Validated namespace
- **Invariant:** Scope does not grant authorization
- **Failure:** Malformed scope
- **Prerequisite anchor:** errors/validation
- **Acceptance counterexample:** Book identifier cannot authorize access.

### FC-055 — `src/primitives/identifiers/parsing.rs`

- **Responsibility:** Decode identifier formats losslessly
- **Inputs:** Encoded identifier and format version
- **Outputs:** Typed identifier
- **Invariant:** No silent trimming or normalization
- **Failure:** Malformed or unsupported encoding
- **Prerequisite anchor:** identifiers/representation
- **Acceptance counterexample:** Reject trailing unexpected bytes.

### FC-056 — `src/primitives/identifiers/validation.rs`

- **Responsibility:** Check identifier structural constraints
- **Inputs:** Identifier and declared format
- **Outputs:** Validated identifier
- **Invariant:** No database existence or authority claims
- **Failure:** Invalid format
- **Prerequisite anchor:** identifiers/namespace
- **Acceptance counterexample:** Structurally valid unknown account is not verified existent.

### FC-057 — `src/primitives/identifiers/generation.rs`

- **Responsibility:** Construct identifiers using supplied generation evidence
- **Inputs:** Generator input and namespace
- **Outputs:** Candidate identifier
- **Invariant:** No uniqueness claim without external enforcement
- **Failure:** Entropy or generation failure
- **Prerequisite anchor:** identifiers/representation
- **Acceptance counterexample:** Repeated supplied entropy cannot guarantee uniqueness.

### FC-058 — `src/primitives/versions/representation.rs`

- **Responsibility:** Represent version identity
- **Inputs:** Validated version components
- **Outputs:** Typed version
- **Invariant:** Version is not a timestamp
- **Failure:** Malformed version
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Reject negative version component where unsigned required.

### FC-059 — `src/primitives/versions/comparison.rs`

- **Responsibility:** Compare versions under declared scheme
- **Inputs:** Two versions and comparison scheme
- **Outputs:** Ordering or incomparable
- **Invariant:** Different schemes not silently ordered
- **Failure:** Incompatible scheme
- **Prerequisite anchor:** versions/representation
- **Acceptance counterexample:** Opaque revision cannot be compared numerically.

### FC-060 — `src/primitives/versions/progression.rs`

- **Responsibility:** Advance monotonic version where scheme permits
- **Inputs:** Version and explicit increment
- **Outputs:** Next version
- **Invariant:** No wraparound or reuse
- **Failure:** Exhaustion or unsupported scheme
- **Prerequisite anchor:** versions/representation
- **Acceptance counterexample:** Maximum bounded version fails on increment.

### FC-061 — `src/primitives/sequences/representation.rs`

- **Responsibility:** Represent scoped sequence values
- **Inputs:** Scope and validated ordinal
- **Outputs:** Typed sequence
- **Invariant:** No assignment of ledger position
- **Failure:** Invalid ordinal
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Different scopes remain distinct.

### FC-062 — `src/primitives/sequences/progression.rs`

- **Responsibility:** Compute checked successor or offset
- **Inputs:** Sequence and offset
- **Outputs:** Candidate sequence
- **Invariant:** No durable reservation implied
- **Failure:** Overflow or invalid offset
- **Prerequisite anchor:** sequences/representation
- **Acceptance counterexample:** Concurrent callers may propose same successor; DB resolves.

### FC-063 — `src/primitives/sequences/exhaustion.rs`

- **Responsibility:** Detect representability and capacity exhaustion
- **Inputs:** Sequence and declared representation bounds
- **Outputs:** Capacity outcome
- **Invariant:** No arbitrary business ceiling
- **Failure:** Invalid bounds
- **Prerequisite anchor:** sequences/representation
- **Acceptance counterexample:** Maximum bounded sequence never wraps to genesis.

### FC-064 — `src/primitives/ranges/bounds.rs`

- **Responsibility:** Represent open closed and unbounded endpoints
- **Inputs:** Endpoint and inclusion kind
- **Outputs:** Typed bound
- **Invariant:** Unbounded is not zero
- **Failure:** Invalid endpoint
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Unbounded lower endpoint differs from zero.

### FC-065 — `src/primitives/ranges/intervals.rs`

- **Responsibility:** Compare and intersect generic ordered ranges
- **Inputs:** Compatible bounds
- **Outputs:** Interval or empty result
- **Invariant:** Endpoint inclusion preserved
- **Failure:** Incomparable endpoints
- **Prerequisite anchor:** ranges/bounds
- **Acceptance counterexample:** Adjacent half-open intervals do not overlap.

### FC-066 — `src/primitives/values/comparison.rs`

- **Responsibility:** Compare compatible typed values
- **Inputs:** Two values and comparison semantics
- **Outputs:** Ordering or incomparable
- **Invariant:** No implicit unit or currency conversion
- **Failure:** Incompatible types
- **Prerequisite anchor:** values/typed_value
- **Acceptance counterexample:** USD and EUR cannot be ordered as amounts.

### FC-067 — `src/primitives/values/presence.rs`

- **Responsibility:** Distinguish absent unknown and present values
- **Inputs:** Declared presence state
- **Outputs:** Typed presence
- **Invariant:** Absent never equals zero
- **Failure:** Invalid state encoding
- **Prerequisite anchor:** errors/representation
- **Acceptance counterexample:** Unknown amount not replaced with zero.

### FC-068 — `src/primitives/values/typed_value.rs`

- **Responsibility:** Associate value with semantic type
- **Inputs:** Value and validated type descriptor
- **Outputs:** Typed value
- **Invariant:** No bypass of specialized validation
- **Failure:** Invalid type binding
- **Prerequisite anchor:** foundation/types
- **Acceptance counterexample:** Generic wrapper cannot manufacture validated Money.

### FC-069 — `src/accumulation/sum.rs`

- **Responsibility:** Accumulate compatible exact values
- **Inputs:** Stream of values and context
- **Outputs:** Exact total
- **Invariant:** No silent rounding or incompatible mixing
- **Failure:** Arithmetic or resource failure
- **Prerequisite anchor:** numeric/decimal arithmetic
- **Acceptance counterexample:** Cancellation of large opposite amounts retains small residual.

### FC-070 — `src/accumulation/incremental.rs`

- **Responsibility:** Update exact accumulator incrementally
- **Inputs:** Prior accumulator and new value
- **Outputs:** Updated accumulator
- **Invariant:** Failed update leaves prior state intact
- **Failure:** Incompatible input or budget exhaustion
- **Prerequisite anchor:** accumulation/sum
- **Acceptance counterexample:** Rejected currency input leaves total unchanged.

### FC-071 — `src/accumulation/keyed.rs`

- **Responsibility:** Group exact totals by explicit keys
- **Inputs:** Keyed values and key semantics
- **Outputs:** Keyed totals
- **Invariant:** No accidental cross-scope merge
- **Failure:** Invalid key or incompatible value
- **Prerequisite anchor:** accumulation/incremental
- **Acceptance counterexample:** Identical account labels in different scopes remain separate.

### FC-072 — `src/accumulation/merge.rs`

- **Responsibility:** Combine compatible partial accumulators
- **Inputs:** Partial states and context
- **Outputs:** Merged state
- **Invariant:** Exact result independent of partition
- **Failure:** Incompatible context
- **Prerequisite anchor:** accumulation/sum
- **Acceptance counterexample:** Different partitionings yield identical exact total.

### FC-073 — `src/accumulation/ordered.rs`

- **Responsibility:** Fold order-sensitive values deterministically
- **Inputs:** Ordered stream and explicit ordering evidence
- **Outputs:** Fold result
- **Invariant:** No implicit arrival-order authority
- **Failure:** Missing or conflicting ordering
- **Prerequisite anchor:** primitives/sequences
- **Acceptance counterexample:** Reordered transport cannot establish ledger order.

### FC-074 — `src/accumulation/signed_movement.rs`

- **Responsibility:** Aggregate generic signed exact movements
- **Inputs:** Signed values with compatible tags
- **Outputs:** Net and directional totals
- **Invariant:** No journal validation or posting authority
- **Failure:** Incompatible tags
- **Prerequisite anchor:** accumulation/sum
- **Acceptance counterexample:** Net zero does not prove valid double entry.

### FC-075 — `src/temporal/civil_date.rs`

- **Responsibility:** Represent validated civil date
- **Inputs:** Calendar-tagged date components
- **Outputs:** Civil date
- **Invariant:** No fiscal policy or timezone inference
- **Failure:** Invalid date or unsupported calendar
- **Prerequisite anchor:** errors/temporal
- **Acceptance counterexample:** Reject February 30 in Gregorian calendar.

### FC-076 — `src/temporal/instant.rs`

- **Responsibility:** Represent absolute time with explicit scale
- **Inputs:** Timestamp and time scale
- **Outputs:** Instant
- **Invariant:** No proof of causal ordering
- **Failure:** Unsupported scale or invalid value
- **Prerequisite anchor:** errors/temporal
- **Acceptance counterexample:** Equal instants do not establish transaction identity.

### FC-077 — `src/temporal/duration.rs`

- **Responsibility:** Represent exact elapsed duration
- **Inputs:** Integer or exact decimal magnitude and unit
- **Outputs:** Duration
- **Invariant:** No implicit calendar-month conversion
- **Failure:** Unrepresentable duration
- **Prerequisite anchor:** numeric representation
- **Acceptance counterexample:** One month cannot silently become 30 days.

### FC-078 — `src/temporal/offset.rs`

- **Responsibility:** Represent explicit UTC offset
- **Inputs:** Signed offset and format
- **Outputs:** Offset
- **Invariant:** Offset is not timezone identity
- **Failure:** Invalid offset
- **Prerequisite anchor:** errors/temporal
- **Acceptance counterexample:** Same offset does not imply same zone.

### FC-079 — `src/temporal/interval.rs`

- **Responsibility:** Represent temporal interval with explicit boundaries
- **Inputs:** Compatible instants or civil dates and bounds
- **Outputs:** Temporal interval
- **Invariant:** No period closing policy
- **Failure:** Incompatible scales or inverted bounds
- **Prerequisite anchor:** primitives/ranges/intervals
- **Acceptance counterexample:** Adjacent half-open reporting windows avoid double counting.

### FC-080 — `src/temporal/parsing.rs`

- **Responsibility:** Decode versioned temporal formats
- **Inputs:** Text and format specification
- **Outputs:** Validated temporal value
- **Invariant:** No inferred timezone or locale
- **Failure:** Ambiguous or malformed input
- **Prerequisite anchor:** temporal/instant and civil_date
- **Acceptance counterexample:** Reject ambiguous local timestamp when instant required.

### FC-081 — `src/temporal/clocks/contract.rs`

- **Responsibility:** Define clock evidence interface
- **Inputs:** Clock request and declared semantics
- **Outputs:** Time observation or failure
- **Invariant:** Wall clock and monotonic clock distinct
- **Failure:** Unavailable clock
- **Prerequisite anchor:** temporal/instant and duration
- **Acceptance counterexample:** Wall clock cannot supply monotonic elapsed guarantee.

### FC-082 — `src/temporal/clocks/supplied.rs`

- **Responsibility:** Provide explicit deterministic clock observations
- **Inputs:** Caller-supplied observation sequence
- **Outputs:** Observation or exhaustion
- **Invariant:** No hidden system time fallback
- **Failure:** Exhausted supplied observations
- **Prerequisite anchor:** clocks/contract
- **Acceptance counterexample:** Replay produces identical observations.

### FC-083 — `src/temporal/clocks/system.rs`

- **Responsibility:** Adapt platform clock to clock contract
- **Inputs:** Platform observation and declared scale
- **Outputs:** Observation or typed failure
- **Invariant:** No hidden use in pure validation
- **Failure:** Platform clock unavailable
- **Prerequisite anchor:** clocks/contract
- **Acceptance counterexample:** Clock rollback does not establish reversed ledger sequence.

Coverage: 83/487 candidates individually contracted; 404 remain. Module entry points and legacy facades remain pending.


## Batch 19 — Cryptography, encoding, validation and compatibility file contracts

### FC-084 — `src/cryptography/digest/algorithm.rs`

**Responsibility:** Resolve versioned algorithm identifiers. **Inputs:** Identifier and approved algorithm catalogue. **Outputs:** Algorithm descriptor. **Invariant:** Unknown algorithms remain unsupported. **Failure:** Unknown identifier. **Semantic prerequisite:** errors/compatibility. **Acceptance:** Unknown algorithm cannot fall back to SHA-256.

### FC-085 — `src/cryptography/digest/representation.rs`

**Responsibility:** Bind digest bytes to algorithm identity. **Inputs:** Algorithm descriptor and bytes. **Outputs:** Typed digest. **Invariant:** Length and algorithm binding preserved. **Failure:** Wrong length. **Semantic prerequisite:** digest/algorithm. **Acceptance:** Equal bytes under distinct algorithms are not equal digests.

### FC-086 — `src/cryptography/digest/validation.rs`

**Responsibility:** Validate digest structure. **Inputs:** Encoded digest and algorithm descriptor. **Outputs:** Validated digest. **Invariant:** Structure does not prove provenance. **Failure:** Malformed bytes. **Semantic prerequisite:** digest/representation. **Acceptance:** Valid digest alone cannot authenticate a ledger.

### FC-087 — `src/cryptography/hashing/sha256.rs`

**Responsibility:** Compute SHA-256 using reviewed dependency. **Inputs:** Byte stream. **Outputs:** Typed SHA-256 digest. **Invariant:** Standard digest bytes unchanged. **Failure:** Input or resource failure. **Semantic prerequisite:** digest/representation. **Acceptance:** Empty input matches published SHA-256 vector.

### FC-088 — `src/cryptography/hashing/streaming.rs`

**Responsibility:** Manage incremental digest lifecycle. **Inputs:** Chunks and algorithm descriptor. **Outputs:** Final digest or failure. **Invariant:** Chunk partition does not alter result. **Failure:** Read failure or finalized state. **Semantic prerequisite:** hashing/sha256. **Acceptance:** Interrupted stream never returns complete digest.

### FC-089 — `src/cryptography/hashing/verification.rs`

**Responsibility:** Recompute and compare expected digest. **Inputs:** Bytes and expected typed digest. **Outputs:** Match or mismatch. **Invariant:** No authenticity claim from unkeyed hash. **Failure:** Unsupported algorithm or read failure. **Semantic prerequisite:** hashing/streaming. **Acceptance:** Changed byte fails verification.

### FC-090 — `src/encoding/binary/base64.rs`

**Responsibility:** Encode and decode declared base64 variant. **Inputs:** Bytes or text and variant. **Outputs:** Canonical text or bytes. **Invariant:** Padding and alphabet explicit. **Failure:** Invalid alphabet or padding. **Semantic prerequisite:** errors/representation. **Acceptance:** Reject noncanonical padding in strict mode.

### FC-091 — `src/encoding/binary/hexadecimal.rs`

**Responsibility:** Encode and decode hexadecimal. **Inputs:** Bytes or text and case convention. **Outputs:** Canonical text or bytes. **Invariant:** No dropped leading zero. **Failure:** Odd length or invalid digit. **Semantic prerequisite:** errors/representation. **Acceptance:** 00ff round trips exactly.

### FC-092 — `src/encoding/canonical/decimal.rs`

**Responsibility:** Encode exact decimal under versioned grammar. **Inputs:** Decimal and encoding version. **Outputs:** Canonical bytes. **Invariant:** No implicit rounding. **Failure:** Unsupported version or budget. **Semantic prerequisite:** numeric/decimal/canonical. **Acceptance:** Equivalent decimals encode equally under value canonical scheme.

### FC-093 — `src/encoding/canonical/integer.rs`

**Responsibility:** Encode exact signed integer. **Inputs:** Integer and format version. **Outputs:** Canonical bytes. **Invariant:** Sign and magnitude preserved. **Failure:** Invalid or noncanonical input. **Semantic prerequisite:** numeric/integer/conversion. **Acceptance:** Negative one differs from positive one.

### FC-094 — `src/encoding/canonical/ordering.rs`

**Responsibility:** Order encoded keys under declared byte comparator. **Inputs:** Unique keys and comparator version. **Outputs:** Ordered keys. **Invariant:** Duplicate keys rejected before ordering. **Failure:** Duplicate or incomparable keys. **Semantic prerequisite:** errors/validation. **Acceptance:** Input permutation gives identical order.

### FC-095 — `src/encoding/canonical/text.rs`

**Responsibility:** Encode text under declared Unicode policy. **Inputs:** Text and encoding version. **Outputs:** Bytes. **Invariant:** No implicit normalization of identifiers. **Failure:** Invalid text or unsupported policy. **Semantic prerequisite:** errors/representation. **Acceptance:** Distinct composed and decomposed forms remain distinct unless policy explicitly normalizes.

### FC-096 — `src/encoding/structured/extraction.rs`

**Responsibility:** Extract typed fields without coercion. **Inputs:** Structured input and field descriptor. **Outputs:** Typed field or presence state. **Invariant:** No numeric fallback. **Failure:** Wrong type or duplicate field. **Semantic prerequisite:** structured/presence. **Acceptance:** Malformed amount cannot become zero.

### FC-097 — `src/encoding/structured/presence.rs`

**Responsibility:** Distinguish missing null and present fields. **Inputs:** Field occurrence evidence. **Outputs:** Presence state. **Invariant:** Null is not absent or zero. **Failure:** Ambiguous duplicate. **Semantic prerequisite:** primitives/values/presence. **Acceptance:** Missing field differs from explicit null.

### FC-098 — `src/encoding/structured/validation.rs`

**Responsibility:** Validate declared structure and field constraints. **Inputs:** Parsed structure and versioned schema. **Outputs:** Validated structure. **Invariant:** No silent unknown required semantics. **Failure:** Unsupported schema or invalid field. **Semantic prerequisite:** structured/extraction. **Acceptance:** Duplicate amount keys rejected.

### FC-099 — `src/validation/numeric.rs`

**Responsibility:** Compose numeric validity predicates. **Inputs:** Exact number and declared constraints. **Outputs:** Validated number. **Invariant:** No arbitrary global amount cap. **Failure:** Predicate failure. **Semantic prerequisite:** numeric/precision/representability. **Acceptance:** Large valid amount accepted within resource budget.

### FC-100 — `src/validation/presence.rs`

**Responsibility:** Enforce declared presence requirements. **Inputs:** Presence state and requirement. **Outputs:** Validated presence. **Invariant:** Unknown cannot satisfy required value. **Failure:** Missing required value. **Semantic prerequisite:** primitives/values/presence. **Acceptance:** Absent required amount rejected.

### FC-101 — `src/validation/range.rs`

**Responsibility:** Check explicit interval membership. **Inputs:** Value and compatible bounds. **Outputs:** Membership outcome. **Invariant:** Endpoint semantics preserved. **Failure:** Incomparable value. **Semantic prerequisite:** primitives/ranges/intervals. **Acceptance:** Upper endpoint excluded for half-open interval.

### FC-102 — `src/validation/resource_budget.rs`

**Responsibility:** Check caller-supplied computation budget. **Inputs:** Budget and measured consumption. **Outputs:** Admission or exhaustion. **Invariant:** No business ceiling inferred. **Failure:** Invalid budget or exhaustion. **Semantic prerequisite:** errors/resource. **Acceptance:** Exhausted budget returns failure not truncated result.

### FC-103 — `src/validation/text.rs`

**Responsibility:** Check declared text grammar. **Inputs:** Text and grammar version. **Outputs:** Validated text. **Invariant:** No silent trimming. **Failure:** Malformed text. **Semantic prerequisite:** errors/representation. **Acceptance:** Unexpected trailing character rejected.

### FC-104 — `src/compatibility/deprecated_exports.rs`

**Responsibility:** Route legacy names to canonical implementations. **Inputs:** Legacy interface and validated arguments. **Outputs:** Compatible result. **Invariant:** No parallel arithmetic engine. **Failure:** Unsupported legacy semantics. **Semantic prerequisite:** canonical owner. **Acceptance:** Legacy and canonical exact operations agree.

### FC-105 — `src/compatibility/legacy_decimal.rs`

**Responsibility:** Decode historical decimal representation. **Inputs:** Historical value and format version. **Outputs:** Exact decimal or explicit incompatibility. **Invariant:** No float arithmetic or invented digits. **Failure:** Unrecoverable representation. **Semantic prerequisite:** numeric/decimal/parsing. **Acceptance:** Unknown binary approximation cannot be asserted exact original decimal.

### FC-106 — `src/compatibility/legacy_decimal_text.rs`

**Responsibility:** Preserve historical decimal lexemes. **Inputs:** Original text and format version. **Outputs:** Original bytes and parsed value. **Invariant:** Historical bytes not replaced by normalized text. **Failure:** Malformed lexeme. **Semantic prerequisite:** encoding/canonical/decimal. **Acceptance:** 1.00 historical bytes retained separately from value 1.

### FC-107 — `src/compatibility/legacy_identifier.rs`

**Responsibility:** Decode historical identifier scheme. **Inputs:** Original identifier and scheme. **Outputs:** Scoped reference and original evidence. **Invariant:** No identity merging. **Failure:** Ambiguous namespace. **Semantic prerequisite:** primitives/identifiers/parsing. **Acceptance:** Same legacy label across books remains distinct.

### FC-108 — `src/compatibility/legacy_payload.rs`

**Responsibility:** Preserve historical payload bytes. **Inputs:** Original bytes and format version. **Outputs:** Opaque evidence and decoded fields when supported. **Invariant:** Never reserialize for historical verification. **Failure:** Unknown schema or corruption. **Semantic prerequisite:** encoding/structured/validation. **Acceptance:** Historical digest verifies original bytes only.

### FC-109 — `src/compatibility/legacy_rounding.rs`

**Responsibility:** Interpret documented historical rounding. **Inputs:** Exact input and historical policy. **Outputs:** Reproduced rounded result or incompatibility. **Invariant:** No legacy default for new operations. **Failure:** Unknown policy. **Semantic prerequisite:** numeric/rounding/quantization. **Acceptance:** Tie cases reproduce declared historical mode.

### FC-110 — `src/compatibility/legacy_timestamp.rs`

**Responsibility:** Interpret historical temporal formats. **Inputs:** Original text and declared time convention. **Outputs:** Temporal value and original evidence. **Invariant:** No inferred zone. **Failure:** Ambiguous time. **Semantic prerequisite:** temporal/parsing. **Acceptance:** Unzoned timestamp cannot silently become UTC.

Coverage: 110/487; 377 remaining. Module entry points and legacy facades deferred to next batch.

Standalone specification written: `specifications/CANONICAL-ENCODING.md`. It is a proposed new primitive encoding contract, not an approved historical format change.


## Batch 20 — Module hierarchy and compatibility facade contracts

Proposed module declarations and semantic export rules; actual public symbols and legacy signatures require retained source evidence. Specialist modules remain provisional under ADR-003 and R1.

### FC-111 — `src/accumulation/mod.rs`

- **Responsibility:** Compose accumulation module family; declare direct children incremental, keyed, merge, ordered, signed_movement, sum.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** incremental, keyed, merge, ordered, signed_movement, sum
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-112 — `src/compatibility/mod.rs`

- **Responsibility:** Compose compatibility module family; declare direct children deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-113 — `src/cryptography/digest/mod.rs`

- **Responsibility:** Compose cryptography/digest module family; declare direct children algorithm, representation, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** algorithm, representation, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-114 — `src/cryptography/hashing/mod.rs`

- **Responsibility:** Compose cryptography/hashing module family; declare direct children sha256, streaming, verification.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** sha256, streaming, verification
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-115 — `src/cryptography/mod.rs`

- **Responsibility:** Compose cryptography module family; declare direct children digest, hashing.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** digest, hashing
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-116 — `src/encoding/binary/mod.rs`

- **Responsibility:** Compose encoding/binary module family; declare direct children base64, hexadecimal.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** base64, hexadecimal
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-117 — `src/encoding/canonical/mod.rs`

- **Responsibility:** Compose encoding/canonical module family; declare direct children decimal, integer, ordering, text.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** decimal, integer, ordering, text
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-118 — `src/encoding/mod.rs`

- **Responsibility:** Compose encoding module family; declare direct children binary, canonical, structured.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** binary, canonical, structured
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-119 — `src/encoding/structured/mod.rs`

- **Responsibility:** Compose encoding/structured module family; declare direct children extraction, presence, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** extraction, presence, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-120 — `src/errors/mod.rs`

- **Responsibility:** Compose errors module family; declare direct children arithmetic, compatibility, conversion, representation, resource, temporal, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** arithmetic, compatibility, conversion, representation, resource, temporal, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-121 — `src/foundation/mod.rs`

- **Responsibility:** Compose foundation module family; declare direct children capabilities, invariants, semantics, types.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** capabilities, invariants, semantics, types
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-122 — `src/monetary/allocation/mod.rs`

- **Responsibility:** Compose monetary/allocation module family; declare direct children proportional, reconciliation, remainder, weighted.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** proportional, reconciliation, remainder, weighted
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-123 — `src/monetary/arithmetic/mod.rs`

- **Responsibility:** Compose monetary/arithmetic module family; declare direct children addition, comparison, division, multiplication, subtraction.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** addition, comparison, division, multiplication, subtraction
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-124 — `src/monetary/conversion/mod.rs`

- **Responsibility:** Compose monetary/conversion module family; declare direct children exact, loss_detection, quantized.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** exact, loss_detection, quantized
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-125 — `src/monetary/mod.rs`

- **Responsibility:** Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** allocation, arithmetic, conversion, representation, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-126 — `src/monetary/representation/mod.rs`

- **Responsibility:** Compose monetary/representation module family; declare direct children amount, currency_amount, signed_amount.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** amount, currency_amount, signed_amount
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-127 — `src/monetary/validation/mod.rs`

- **Responsibility:** Compose monetary/validation module family; declare direct children amount, currency_compatibility, scale.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** amount, currency_compatibility, scale
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-128 — `src/numeric/approximation/mod.rs`

- **Responsibility:** Compose numeric/approximation module family; declare direct children error_bounds, finite, interpolation, solvers, tolerance, transcendental.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** error_bounds, finite, interpolation, solvers, tolerance, transcendental
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-129 — `src/numeric/decimal/mod.rs`

- **Responsibility:** Compose numeric/decimal module family; declare direct children arithmetic, canonical, comparison, parsing, representation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** arithmetic, canonical, comparison, parsing, representation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-130 — `src/numeric/fractions/mod.rs`

- **Responsibility:** Compose numeric/fractions module family; declare direct children percentage, ratio, rational.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** percentage, ratio, rational
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-131 — `src/numeric/integer/mod.rs`

- **Responsibility:** Compose numeric/integer module family; declare direct children checked, conversion.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** checked, conversion
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-132 — `src/numeric/mod.rs`

- **Responsibility:** Compose numeric module family; declare direct children approximation, decimal, fractions, integer, precision, rounding.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** approximation, decimal, fractions, integer, precision, rounding
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-133 — `src/numeric/precision/mod.rs`

- **Responsibility:** Compose numeric/precision module family; declare direct children context, exactness, representability, scale.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** context, exactness, representability, scale
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-134 — `src/numeric/rounding/mod.rs`

- **Responsibility:** Compose numeric/rounding module family; declare direct children modes, quantization, residual.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** modes, quantization, residual
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-135 — `src/primitives/identifiers/mod.rs`

- **Responsibility:** Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** generation, namespace, parsing, representation, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-136 — `src/primitives/mod.rs`

- **Responsibility:** Compose primitives module family; declare direct children identifiers, ranges, sequences, values, versions.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** identifiers, ranges, sequences, values, versions
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-137 — `src/primitives/ranges/mod.rs`

- **Responsibility:** Compose primitives/ranges module family; declare direct children bounds, intervals.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** bounds, intervals
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-138 — `src/primitives/sequences/mod.rs`

- **Responsibility:** Compose primitives/sequences module family; declare direct children exhaustion, progression, representation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** exhaustion, progression, representation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-139 — `src/primitives/values/mod.rs`

- **Responsibility:** Compose primitives/values module family; declare direct children comparison, presence, typed_value.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** comparison, presence, typed_value
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-140 — `src/primitives/versions/mod.rs`

- **Responsibility:** Compose primitives/versions module family; declare direct children comparison, progression, representation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** comparison, progression, representation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-141 — `src/temporal/clocks/mod.rs`

- **Responsibility:** Compose temporal/clocks module family; declare direct children contract, supplied, system.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** contract, supplied, system
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-142 — `src/temporal/mod.rs`

- **Responsibility:** Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** civil_date, clocks, duration, instant, interval, offset, parsing
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-143 — `src/validation/mod.rs`

- **Responsibility:** Compose validation module family; declare direct children numeric, presence, range, resource_budget, text.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** numeric, presence, range, resource_budget, text
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

### FC-144 — `src/clock.rs`

- **Responsibility:** Legacy clock facade
- **Inputs:** Existing clock calls and explicit source
- **Outputs:** Canonical temporal clock result
- **Invariant:** No clock grants ordering authority
- **Failure:** Unsupported clock semantics
- **Semantic prerequisite:** temporal/clocks
- **Acceptance:** Supplied clock replay deterministic

### FC-145 — `src/currencies.rs`

- **Responsibility:** Legacy currency lookup facade
- **Inputs:** Code and historical context
- **Outputs:** Qualified currency reference or ambiguity
- **Invariant:** No second registry
- **Failure:** Unknown or ambiguous currency
- **Semantic prerequisite:** currency
- **Acceptance:** Reused code cannot merge identities

### FC-146 — `src/iso_currencies.rs`

- **Responsibility:** ISO reference compatibility facade
- **Inputs:** Code and edition
- **Outputs:** Versioned reference record
- **Invariant:** ISO subset not universal currency authority
- **Failure:** Unknown edition or code
- **Semantic prerequisite:** currency
- **Acceptance:** Non-ISO currency remains representable

### FC-147 — `src/dates.rs`

- **Responsibility:** Legacy date facade
- **Inputs:** Date text and declared convention
- **Outputs:** Validated temporal value
- **Invariant:** No implicit timezone or calendar
- **Failure:** Ambiguous or invalid date
- **Semantic prerequisite:** temporal; calendar
- **Acceptance:** Unzoned instant rejected

### FC-148 — `src/document_money.rs`

- **Responsibility:** Legacy document amount facade
- **Inputs:** Document numeric text and explicit currency context
- **Outputs:** Exact monetary value or error
- **Invariant:** No independent money type or rounding
- **Failure:** Lossy or ambiguous input
- **Semantic prerequisite:** monetary
- **Acceptance:** Excess precision retained internally

### FC-149 — `src/fx.rs`

- **Responsibility:** Legacy exchange conversion facade
- **Inputs:** Amount and supplied dated rate evidence
- **Outputs:** Exact rational or explicit quantized result
- **Invariant:** No market rate selection or posting authority
- **Failure:** Missing rate or incompatible pair
- **Semantic prerequisite:** currency; monetary
- **Acceptance:** Inverted pair requires explicit orientation

### FC-150 — `src/hash.rs`

- **Responsibility:** Legacy hashing facade
- **Inputs:** Bytes and algorithm version
- **Outputs:** Digest
- **Invariant:** No ledger commitment schema
- **Failure:** Unsupported algorithm
- **Semantic prerequisite:** cryptography
- **Acceptance:** Historical bytes hash unchanged

### FC-151 — `src/ids.rs`

- **Responsibility:** Legacy identifier facade
- **Inputs:** Namespace and identifier input
- **Outputs:** Validated reference
- **Invariant:** No authorization inference
- **Failure:** Invalid or ambiguous identity
- **Semantic prerequisite:** primitives/identifiers
- **Acceptance:** Equal labels in distinct scopes remain distinct

### FC-152 — `src/ledger.rs`

- **Responsibility:** Legacy shared ledger vocabulary facade
- **Inputs:** Existing shared reference types
- **Outputs:** Compatible primitive references
- **Invariant:** No journal validation or commitment
- **Failure:** Unsupported legacy semantics
- **Semantic prerequisite:** primitives; ledger-core external owner
- **Acceptance:** No dependency from Common to ledger-core

### FC-153 — `src/money.rs`

- **Responsibility:** Legacy Money facade
- **Inputs:** Exact decimal and explicit operation
- **Outputs:** Canonical Money or typed failure
- **Invariant:** One representation; no float fallback
- **Failure:** Unrepresentable or lossy conversion
- **Semantic prerequisite:** monetary
- **Acceptance:** 0.1 plus 0.2 exactly 0.3

### FC-154 — `src/normal.rs`

- **Responsibility:** Legacy normalization facade
- **Inputs:** Input and explicit normalization policy
- **Outputs:** Normalized value and evidence
- **Invariant:** No silent change of historical bytes
- **Failure:** Unsupported policy
- **Semantic prerequisite:** encoding; validation
- **Acceptance:** Historical lexeme preserved separately

### FC-155 — `src/numbers.rs`

- **Responsibility:** Legacy numeric facade
- **Inputs:** Exact numeric operands
- **Outputs:** Exact or certified approximate result
- **Invariant:** No independent arithmetic
- **Failure:** Undefined or nonconvergent operation
- **Semantic prerequisite:** numeric
- **Acceptance:** 1/3 never falsely marked exact

### FC-156 — `src/lib.rs`

- **Responsibility:** Root module and public API boundary
- **Inputs:** Qualified module declarations and export register
- **Outputs:** Stable reviewed crate API
- **Invariant:** Forbid unsafe; no upward workspace dependency; no blanket reexports
- **Failure:** Unapproved API or dependency blocks release
- **Semantic prerequisite:** All qualified direct modules
- **Acceptance:** Compile-fail test rejects private imports

Coverage: 156/487; 331 remaining. Standalone specifications written: EXACT-NUMERIC-SEMANTICS.md, MONETARY-SEMANTICS.md. Specification candidates are not counted as individually contracted files yet.


## Batch 21 — Currency, Units and Calendar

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

### FC-179 — `src/calendar/business/adjustment.rs`

- **Responsibility:** Business-day convention application
- **Inputs:** Date, edition, convention, search budget
- **Outputs:** Adjusted date and evidence
- **Invariant:** Modified following respects original month
- **Failure:** No eligible date within budget
- **Semantic prerequisite:** calendar/business/editions.rs; calendar/civil/validation.rs
- **Acceptance:** Month-end holiday with next business day next month uses preceding under modified following

### FC-180 — `src/calendar/business/editions.rs`

- **Responsibility:** Versioned business calendar definition
- **Inputs:** Calendar ID, jurisdiction reference, holidays, weekend rules, validity
- **Outputs:** Immutable edition
- **Invariant:** No universal weekend assumption
- **Failure:** Conflicting rules or missing coverage
- **Semantic prerequisite:** primitives/identifiers; temporal
- **Acceptance:** Friday can be nonworking in one edition and working in another

### FC-181 — `src/calendar/business/mod.rs`

- **Responsibility:** Declare and curate calendar/business module
- **Inputs:** Qualified child declarations: src/calendar/business/adjustment.rs, src/calendar/business/editions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/adjustment.rs; src/calendar/business/editions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-182 — `src/calendar/civil/mod.rs`

- **Responsibility:** Declare and curate calendar/civil module
- **Inputs:** Qualified child declarations: src/calendar/civil/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/civil/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-183 — `src/calendar/civil/validation.rs`

- **Responsibility:** Calendar-specific civil date validation
- **Inputs:** Calendar system and year/month/day
- **Outputs:** Validated date
- **Invariant:** Apply explicit calendar leap rules
- **Failure:** Invalid date or unsupported system
- **Semantic prerequisite:** temporal/civil_date.rs
- **Acceptance:** Gregorian 1900-02-29 fails; 2000-02-29 succeeds

### FC-184 — `src/calendar/compatibility/legacy.rs`

- **Responsibility:** Legacy date facade
- **Inputs:** Historical date text and explicit convention
- **Outputs:** Validated date or preserved failure
- **Invariant:** No silent repair
- **Failure:** Malformed or ambiguous date
- **Semantic prerequisite:** calendar/civil/validation.rs; temporal/parsing.rs
- **Acceptance:** 2025-02-30 rejected without rewriting input

### FC-185 — `src/calendar/compatibility/mod.rs`

- **Responsibility:** Declare and curate calendar/compatibility module
- **Inputs:** Qualified child declarations: src/calendar/compatibility/legacy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/compatibility/legacy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-186 — `src/calendar/day_count/conventions.rs`

- **Responsibility:** Exact day-count convention
- **Inputs:** Dates, convention edition, schedule evidence
- **Outputs:** Rational year fraction
- **Invariant:** Endpoint and denominator rules explicit
- **Failure:** Missing schedule or invalid ordering
- **Semantic prerequisite:** calendar/civil/validation.rs; numeric/fractions
- **Acceptance:** ACT/365F for one day returns 1/365

### FC-187 — `src/calendar/day_count/mod.rs`

- **Responsibility:** Declare and curate calendar/day_count module
- **Inputs:** Qualified child declarations: src/calendar/day_count/conventions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/day_count/conventions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-188 — `src/calendar/intervals/boundaries.rs`

- **Responsibility:** Calendar-aware interval boundaries
- **Inputs:** Validated endpoints and inclusion policy
- **Outputs:** Interval or intersection
- **Invariant:** Delegate generic interval predicates; no period closure authority
- **Failure:** Inverted endpoints or incompatible calendars
- **Semantic prerequisite:** temporal/interval.rs; calendar/civil/validation.rs
- **Acceptance:** Adjacent half-open intervals share no day

### FC-189 — `src/calendar/intervals/mod.rs`

- **Responsibility:** Declare and curate calendar/intervals module
- **Inputs:** Qualified child declarations: src/calendar/intervals/boundaries.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/intervals/boundaries.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-190 — `src/calendar/mod.rs`

- **Responsibility:** Declare and curate calendar module
- **Inputs:** Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/mod.rs; src/calendar/civil/mod.rs; src/calendar/compatibility/mod.rs; src/calendar/day_count/mod.rs; src/calendar/intervals/mod.rs; src/calendar/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-191 — `src/calendar/temporal/mod.rs`

- **Responsibility:** Declare and curate calendar/temporal module
- **Inputs:** Qualified child declarations: src/calendar/temporal/zones.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/temporal/zones.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-192 — `src/calendar/temporal/zones.rs`

- **Responsibility:** Versioned local time resolution
- **Inputs:** Local time, zone ID, rules edition, disambiguation
- **Outputs:** Instant or ambiguity/nonexistence result
- **Invariant:** No host-local default
- **Failure:** Gap, overlap without choice, missing rules
- **Semantic prerequisite:** temporal/instant.rs; temporal/offset.rs
- **Acceptance:** DST overlap requires explicit choice

Batch 21: FC-157–FC-192; 192/487 individually contracted; 295 pending. Three standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Batch 22 — Jurisdiction, Classification, Standards and Internationalisation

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

### FC-208 — `src/classification/codes/mod.rs`

- **Responsibility:** Declare and curate classification/codes module
- **Inputs:** Qualified child declarations: src/classification/codes/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/codes/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-209 — `src/classification/codes/validation.rs`

- **Responsibility:** Validate code against scheme edition
- **Inputs:** Scheme ID, edition, code, effective date
- **Outputs:** Validated concept reference
- **Invariant:** Codes are opaque strings
- **Failure:** Unknown or retired code at date
- **Semantic prerequisite:** schemes/identity.rs; history/retirement.rs
- **Acceptance:** Leading zeros preserved

### FC-210 — `src/classification/concepts/hierarchy.rs`

- **Responsibility:** Validate typed concept hierarchy
- **Inputs:** Concept IDs, typed edges, edition
- **Outputs:** Validated graph
- **Invariant:** Reject cycles in hierarchical edges; allow multiple parents
- **Failure:** Dangling edge or cycle
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Diamond hierarchy valid; self-parent rejected

### FC-211 — `src/classification/concepts/mod.rs`

- **Responsibility:** Declare and curate classification/concepts module
- **Inputs:** Qualified child declarations: src/classification/concepts/hierarchy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/concepts/hierarchy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-212 — `src/classification/extensions/mod.rs`

- **Responsibility:** Declare and curate classification/extensions module
- **Inputs:** Qualified child declarations: src/classification/extensions/namespaces.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/extensions/namespaces.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-213 — `src/classification/extensions/namespaces.rs`

- **Responsibility:** Qualify local extensions
- **Inputs:** Owner namespace, scheme edition, extension code
- **Outputs:** Namespaced extension reference
- **Invariant:** No collision with standard codes
- **Failure:** Unqualified or conflicting namespace
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Two owners may reuse local code without collision

### FC-214 — `src/classification/history/mod.rs`

- **Responsibility:** Declare and curate classification/history module
- **Inputs:** Qualified child declarations: src/classification/history/retirement.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/history/retirement.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-215 — `src/classification/history/retirement.rs`

- **Responsibility:** Represent concept retirement and succession
- **Inputs:** Concept ID, effective date, successor references
- **Outputs:** Versioned lifecycle evidence
- **Invariant:** Never rewrite historical classifications
- **Failure:** Invalid dates or unknown successor
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Split successor requires explicit mapping

### FC-216 — `src/classification/labels/localisation.rs`

- **Responsibility:** Resolve concept display labels
- **Inputs:** Concept reference, locale, label edition, fallback policy
- **Outputs:** Label with actual locale
- **Invariant:** Labels never identify concepts
- **Failure:** Missing label without allowed fallback
- **Semantic prerequisite:** schemes/identity.rs; internationalisation/locale/identity.rs
- **Acceptance:** Two concepts may share label

### FC-217 — `src/classification/labels/mod.rs`

- **Responsibility:** Declare and curate classification/labels module
- **Inputs:** Qualified child declarations: src/classification/labels/localisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/labels/localisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-218 — `src/classification/mappings/crosswalk.rs`

- **Responsibility:** Represent cross-scheme mapping
- **Inputs:** Source and target edition references, relation type, evidence
- **Outputs:** Typed mapping candidates
- **Invariant:** No assumption of bijection or equivalence
- **Failure:** Unknown endpoint or ambiguous required exact mapping
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** One-to-many mapping cannot silently choose first

### FC-219 — `src/classification/mappings/mod.rs`

- **Responsibility:** Declare and curate classification/mappings module
- **Inputs:** Qualified child declarations: src/classification/mappings/crosswalk.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/mappings/crosswalk.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-220 — `src/classification/mod.rs`

- **Responsibility:** Declare and curate classification module
- **Inputs:** Qualified child declarations: src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/codes/mod.rs; src/classification/concepts/mod.rs; src/classification/extensions/mod.rs; src/classification/history/mod.rs; src/classification/labels/mod.rs; src/classification/mappings/mod.rs; src/classification/schemes/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-221 — `src/classification/schemes/identity.rs`

- **Responsibility:** Identify scheme and immutable edition
- **Inputs:** Issuer namespace, scheme ID, edition, validity
- **Outputs:** Scheme reference
- **Invariant:** Edition is part of meaning
- **Failure:** Conflicting edition identity
- **Semantic prerequisite:** Common identifiers and versions
- **Acceptance:** Same code in two editions may differ

### FC-222 — `src/classification/schemes/mod.rs`

- **Responsibility:** Declare and curate classification/schemes module
- **Inputs:** Qualified child declarations: src/classification/schemes/identity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/schemes/identity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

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

Batch 22: FC-193–FC-252; 252/487 individually contracted; 235 pending. Four standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Batch 23 — Commodities, Contracts, Financial Instruments and Economic Events

### FC-253 — `src/commodities/delivery/mod.rs`

- **Responsibility:** Declare and curate commodities/delivery module
- **Inputs:** Qualified child declarations: src/commodities/delivery/reference.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/delivery/reference.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-254 — `src/commodities/delivery/reference.rs`

- **Responsibility:** Describe delivery basis
- **Inputs:** Location, period, delivery convention edition
- **Outputs:** Qualified delivery reference
- **Invariant:** No assertion of delivery completion
- **Failure:** Missing location or invalid interval
- **Semantic prerequisite:** Common identifiers and temporal
- **Acceptance:** Different delivery locations remain distinct

### FC-255 — `src/commodities/grades/mod.rs`

- **Responsibility:** Declare and curate commodities/grades module
- **Inputs:** Qualified child declarations: src/commodities/grades/specifications.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/grades/specifications.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-256 — `src/commodities/grades/specifications.rs`

- **Responsibility:** Define versioned grade requirements
- **Inputs:** Commodity ID, grade edition, measurable predicates
- **Outputs:** Grade specification
- **Invariant:** No inferred grade from price
- **Failure:** Invalid predicate or unit
- **Semantic prerequisite:** identity/registry.rs; Units
- **Acceptance:** Changed grade thresholds retain old edition

### FC-257 — `src/commodities/history/mapping.rs`

- **Responsibility:** Resolve historical commodity aliases
- **Inputs:** Code, namespace, date, edition
- **Outputs:** Identity candidates
- **Invariant:** No silent alias selection
- **Failure:** Ambiguous or absent mapping
- **Semantic prerequisite:** identity/registry.rs
- **Acceptance:** Reused code resolves only with evidence

### FC-258 — `src/commodities/history/mod.rs`

- **Responsibility:** Declare and curate commodities/history module
- **Inputs:** Qualified child declarations: src/commodities/history/mapping.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/history/mapping.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-259 — `src/commodities/identity/mod.rs`

- **Responsibility:** Declare and curate commodities/identity module
- **Inputs:** Qualified child declarations: src/commodities/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-260 — `src/commodities/identity/registry.rs`

- **Responsibility:** Validate commodity identities
- **Inputs:** Issuer, commodity ID, edition, provenance
- **Outputs:** Immutable registry
- **Invariant:** Names not identity
- **Failure:** Conflicting definition
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Same name different grades not merged

### FC-261 — `src/commodities/mod.rs`

- **Responsibility:** Declare and curate commodities module
- **Inputs:** Qualified child declarations: src/commodities/delivery/mod.rs, src/commodities/grades/mod.rs, src/commodities/history/mod.rs, src/commodities/identity/mod.rs, src/commodities/pricing/mod.rs, src/commodities/quality/mod.rs, src/commodities/quantity/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/delivery/mod.rs; src/commodities/grades/mod.rs; src/commodities/history/mod.rs; src/commodities/identity/mod.rs; src/commodities/pricing/mod.rs; src/commodities/quality/mod.rs; src/commodities/quantity/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-262 — `src/commodities/pricing/mod.rs`

- **Responsibility:** Declare and curate commodities/pricing module
- **Inputs:** Qualified child declarations: src/commodities/pricing/reference.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/pricing/reference.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-263 — `src/commodities/pricing/reference.rs`

- **Responsibility:** Describe quotation basis
- **Inputs:** Commodity grade, delivery, currency, quantity unit
- **Outputs:** Qualified quote reference
- **Invariant:** No market observation fabrication
- **Failure:** Missing basis or incompatible unit
- **Semantic prerequisite:** grades/specifications.rs; delivery/reference.rs; quantity/basis.rs
- **Acceptance:** Price per tonne not price per kilogram

### FC-264 — `src/commodities/quality/evidence.rs`

- **Responsibility:** Bind measured quality to grade
- **Inputs:** Measurement, method, uncertainty, grade edition
- **Outputs:** Evidence with predicate outcomes
- **Invariant:** Unknown measurement not pass
- **Failure:** Incompatible units or missing evidence
- **Semantic prerequisite:** grades/specifications.rs; Units
- **Acceptance:** Missing moisture measurement remains unresolved

### FC-265 — `src/commodities/quality/mod.rs`

- **Responsibility:** Declare and curate commodities/quality module
- **Inputs:** Qualified child declarations: src/commodities/quality/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/quality/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-266 — `src/commodities/quantity/basis.rs`

- **Responsibility:** Represent gross net and dry quantity basis
- **Inputs:** Quantity, unit, basis, contextual evidence
- **Outputs:** Qualified quantity
- **Invariant:** No implicit moisture or density assumption
- **Failure:** Missing conversion evidence
- **Semantic prerequisite:** Units; Common numeric
- **Acceptance:** Wet mass cannot silently become dry mass

### FC-267 — `src/commodities/quantity/mod.rs`

- **Responsibility:** Declare and curate commodities/quantity module
- **Inputs:** Qualified child declarations: src/commodities/quantity/basis.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/quantity/basis.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-268 — `src/contracts/amendments/lineage.rs`

- **Responsibility:** Validate amendment lineage
- **Inputs:** Prior revision, successor, effective date, scope
- **Outputs:** Revision graph
- **Invariant:** No destructive rewrite
- **Failure:** Cycle or conflicting successor
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Backdated amendment preserves earlier knowledge

### FC-269 — `src/contracts/amendments/mod.rs`

- **Responsibility:** Declare and curate contracts/amendments module
- **Inputs:** Qualified child declarations: src/contracts/amendments/lineage.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/amendments/lineage.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-270 — `src/contracts/evidence/mod.rs`

- **Responsibility:** Declare and curate contracts/evidence module
- **Inputs:** Qualified child declarations: src/contracts/evidence/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/evidence/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-271 — `src/contracts/evidence/validation.rs`

- **Responsibility:** Validate contract evidence references
- **Inputs:** Revision, source digest, provenance, completeness
- **Outputs:** Evidence status
- **Invariant:** Digest not proof of enforceability
- **Failure:** Missing source or mismatch
- **Semantic prerequisite:** identity/revisions.rs; Common cryptography
- **Acceptance:** Matching digest alone cannot establish consent

### FC-272 — `src/contracts/identity/mod.rs`

- **Responsibility:** Declare and curate contracts/identity module
- **Inputs:** Qualified child declarations: src/contracts/identity/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/identity/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-273 — `src/contracts/identity/revisions.rs`

- **Responsibility:** Identify contract and immutable revisions
- **Inputs:** Namespace, contract ID, revision, dates
- **Outputs:** Qualified revision reference
- **Invariant:** Revision distinct from identity
- **Failure:** Conflicting revision binding
- **Semantic prerequisite:** Common identifiers and versions
- **Acceptance:** Same contract retains multiple revisions

### FC-274 — `src/contracts/mod.rs`

- **Responsibility:** Declare and curate contracts module
- **Inputs:** Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/amendments/mod.rs; src/contracts/evidence/mod.rs; src/contracts/identity/mod.rs; src/contracts/terms/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-275 — `src/contracts/terms/consideration.rs`

- **Responsibility:** Describe promised consideration
- **Inputs:** Party reference, amount or quantity, currency or unit
- **Outputs:** Typed consideration term
- **Invariant:** Promise not settlement
- **Failure:** Missing unit or party
- **Semantic prerequisite:** Common Money; Units
- **Acceptance:** Noncash consideration remains noncash

### FC-276 — `src/contracts/terms/contingencies.rs`

- **Responsibility:** Describe conditional terms
- **Inputs:** Predicate reference, triggering evidence, alternative terms
- **Outputs:** Conditional term with unresolved state
- **Invariant:** Unknown condition not false
- **Failure:** Invalid predicate or missing branch
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Unknown trigger cannot activate payment

### FC-277 — `src/contracts/terms/mod.rs`

- **Responsibility:** Declare and curate contracts/terms module
- **Inputs:** Qualified child declarations: src/contracts/terms/consideration.rs, src/contracts/terms/contingencies.rs, src/contracts/terms/rights.rs, src/contracts/terms/schedules.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/terms/consideration.rs; src/contracts/terms/contingencies.rs; src/contracts/terms/rights.rs; src/contracts/terms/schedules.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-278 — `src/contracts/terms/rights.rs`

- **Responsibility:** Describe rights and obligations
- **Inputs:** Parties, resource, direction, scope, validity
- **Outputs:** Typed term references
- **Invariant:** No legal enforcement decision
- **Failure:** Missing party or invalid scope
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Right and obligation retain distinct directions

### FC-279 — `src/contracts/terms/schedules.rs`

- **Responsibility:** Describe contractual schedule
- **Inputs:** Dates, recurrence, calendar edition, term reference
- **Outputs:** Schedule occurrences
- **Invariant:** No posting or automatic settlement
- **Failure:** Invalid recurrence or resource exhaustion
- **Semantic prerequisite:** Calendar; identity/revisions.rs
- **Acceptance:** Holiday adjustment uses pinned calendar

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

### FC-294 — `src/economic_events/effects/mod.rs`

- **Responsibility:** Declare and curate economic_events/effects module
- **Inputs:** Qualified child declarations: src/economic_events/effects/references.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/effects/references.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-295 — `src/economic_events/effects/references.rs`

- **Responsibility:** Reference proposed or observed effects
- **Inputs:** Occurrence ID, effect ID, status, evidence
- **Outputs:** Typed effect reference
- **Invariant:** No ledger receipt fabrication
- **Failure:** Missing occurrence or contradictory status
- **Semantic prerequisite:** identity/occurrence.rs
- **Acceptance:** Proposed effect not committed

### FC-296 — `src/economic_events/evidence/mod.rs`

- **Responsibility:** Declare and curate economic_events/evidence module
- **Inputs:** Qualified child declarations: src/economic_events/evidence/provenance.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/evidence/provenance.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-297 — `src/economic_events/evidence/provenance.rs`

- **Responsibility:** Bind occurrence source evidence
- **Inputs:** Source ID, digest, acquisition context, revision
- **Outputs:** Provenance reference
- **Invariant:** Digest not truth or authorization
- **Failure:** Missing source or digest mismatch
- **Semantic prerequisite:** Common cryptography
- **Acceptance:** Conflicting observations retained

### FC-298 — `src/economic_events/facts/mod.rs`

- **Responsibility:** Declare and curate economic_events/facts module
- **Inputs:** Qualified child declarations: src/economic_events/facts/resources.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/facts/resources.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-299 — `src/economic_events/facts/resources.rs`

- **Responsibility:** Describe resource changes
- **Inputs:** Resource ID, quantity, unit, direction, parties
- **Outputs:** Typed resource fact
- **Invariant:** No accounting recognition
- **Failure:** Missing unit or ambiguous direction
- **Semantic prerequisite:** Units; identity/occurrence.rs
- **Acceptance:** Physical movement not automatically expense

### FC-300 — `src/economic_events/identity/mod.rs`

- **Responsibility:** Declare and curate economic_events/identity module
- **Inputs:** Qualified child declarations: src/economic_events/identity/occurrence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/identity/occurrence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-301 — `src/economic_events/identity/occurrence.rs`

- **Responsibility:** Identify economic occurrence
- **Inputs:** Namespace, occurrence ID, source reference
- **Outputs:** Stable occurrence reference
- **Invariant:** Not ledger idempotency authority
- **Failure:** Conflicting identity binding
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Two identical amounts may be distinct occurrences

### FC-302 — `src/economic_events/mod.rs`

- **Responsibility:** Declare and curate economic_events module
- **Inputs:** Qualified child declarations: src/economic_events/effects/mod.rs, src/economic_events/evidence/mod.rs, src/economic_events/facts/mod.rs, src/economic_events/identity/mod.rs, src/economic_events/relationships/mod.rs, src/economic_events/taxonomy/mod.rs, src/economic_events/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/effects/mod.rs; src/economic_events/evidence/mod.rs; src/economic_events/facts/mod.rs; src/economic_events/identity/mod.rs; src/economic_events/relationships/mod.rs; src/economic_events/taxonomy/mod.rs; src/economic_events/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-303 — `src/economic_events/relationships/causality.rs`

- **Responsibility:** Describe causal relationships
- **Inputs:** Occurrence IDs, relation, evidence
- **Outputs:** Typed causal graph
- **Invariant:** Temporal order alone not causation
- **Failure:** Dangling edge or causal cycle
- **Semantic prerequisite:** identity/occurrence.rs
- **Acceptance:** Later observation may describe earlier cause

### FC-304 — `src/economic_events/relationships/mod.rs`

- **Responsibility:** Declare and curate economic_events/relationships module
- **Inputs:** Qualified child declarations: src/economic_events/relationships/causality.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/relationships/causality.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-305 — `src/economic_events/taxonomy/kinds.rs`

- **Responsibility:** Resolve versioned event kind
- **Inputs:** Scheme, edition, kind ID
- **Outputs:** Qualified event classification
- **Invariant:** No automatic journal mapping
- **Failure:** Unknown kind or edition
- **Semantic prerequisite:** Classification
- **Acceptance:** New kind extensible without hardcoded enum

### FC-306 — `src/economic_events/taxonomy/mod.rs`

- **Responsibility:** Declare and curate economic_events/taxonomy module
- **Inputs:** Qualified child declarations: src/economic_events/taxonomy/kinds.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/taxonomy/kinds.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-307 — `src/economic_events/temporal/mod.rs`

- **Responsibility:** Declare and curate economic_events/temporal module
- **Inputs:** Qualified child declarations: src/economic_events/temporal/occurrence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/temporal/occurrence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-308 — `src/economic_events/temporal/occurrence.rs`

- **Responsibility:** Represent occurrence and knowledge times
- **Inputs:** Effective interval, observed time, recorded time
- **Outputs:** Temporal evidence
- **Invariant:** No ledger ordering inferred
- **Failure:** Invalid interval or missing required time
- **Semantic prerequisite:** Common temporal
- **Acceptance:** Late recording preserves effective date

Batch 23: FC-253–FC-308; 308/487 individually contracted; 179 pending. Four standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Batch 24 — Financial Mathematics, Statistics and Actuarial

### FC-309 — `src/financial_math/cash_flows/mod.rs`

- **Responsibility:** Declare and curate financial_math/cash_flows module
- **Inputs:** Qualified child declarations: src/financial_math/cash_flows/present_value.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/cash_flows/present_value.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-310 — `src/financial_math/cash_flows/present_value.rs`

- **Responsibility:** Calculate dated cash-flow present value
- **Inputs:** Cash flows, valuation date, discount factors, currency
- **Outputs:** Exact or bounded present value
- **Invariant:** No summing incompatible currencies
- **Failure:** Missing factor or incompatible currency
- **Semantic prerequisite:** Calendar; Common Money; time_value/discounting.rs
- **Acceptance:** 100 discounted by 4/5 equals 80

### FC-311 — `src/financial_math/curves/interpolation.rs`

- **Responsibility:** Apply financial curve conventions
- **Inputs:** Ordered knots, query maturity, interpolation convention
- **Outputs:** Qualified factor and error bound
- **Invariant:** No implicit extrapolation
- **Failure:** Duplicate knots or unsupported extrapolation
- **Semantic prerequisite:** Common numeric interpolation; rates/conventions.rs
- **Acceptance:** Exact knot query returns original value

### FC-312 — `src/financial_math/curves/mod.rs`

- **Responsibility:** Declare and curate financial_math/curves module
- **Inputs:** Qualified child declarations: src/financial_math/curves/interpolation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/curves/interpolation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-313 — `src/financial_math/mod.rs`

- **Responsibility:** Declare and curate financial_math module
- **Inputs:** Qualified child declarations: src/financial_math/cash_flows/mod.rs, src/financial_math/curves/mod.rs, src/financial_math/rates/mod.rs, src/financial_math/results/mod.rs, src/financial_math/schedules/mod.rs, src/financial_math/sensitivity/mod.rs, src/financial_math/solvers/mod.rs, src/financial_math/time_value/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/cash_flows/mod.rs; src/financial_math/curves/mod.rs; src/financial_math/rates/mod.rs; src/financial_math/results/mod.rs; src/financial_math/schedules/mod.rs; src/financial_math/sensitivity/mod.rs; src/financial_math/solvers/mod.rs; src/financial_math/time_value/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-314 — `src/financial_math/rates/conventions.rs`

- **Responsibility:** Represent rate quotation conventions
- **Inputs:** Rate, compounding basis, day-count edition
- **Outputs:** Qualified rate convention
- **Invariant:** Nominal and effective rates distinct
- **Failure:** Missing basis or invalid domain
- **Semantic prerequisite:** Calendar; Common numeric
- **Acceptance:** Zero rate converts exactly to zero

### FC-315 — `src/financial_math/rates/mod.rs`

- **Responsibility:** Declare and curate financial_math/rates module
- **Inputs:** Qualified child declarations: src/financial_math/rates/conventions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/rates/conventions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-316 — `src/financial_math/results/mod.rs`

- **Responsibility:** Declare and curate financial_math/results module
- **Inputs:** Qualified child declarations: src/financial_math/results/quantisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/results/quantisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-317 — `src/financial_math/results/quantisation.rs`

- **Responsibility:** Apply authorized financial result quantization
- **Inputs:** Exact or bounded result, target quantum, rounding rule
- **Outputs:** Quantized value and residual evidence
- **Invariant:** No implicit rounding
- **Failure:** Unresolved rounding interval
- **Semantic prerequisite:** Common rounding and monetary conversion
- **Acceptance:** Half-even tie resolves only with sufficient evidence

### FC-318 — `src/financial_math/schedules/amortisation.rs`

- **Responsibility:** Calculate contractual amortisation schedule
- **Inputs:** Principal, rate, dates, payment rule
- **Outputs:** Schedule with principal and interest components
- **Invariant:** Principal conservation and explicit residual
- **Failure:** Invalid schedule or nonconvergence
- **Semantic prerequisite:** Calendar; Common Money; rates/conventions.rs
- **Acceptance:** Zero-interest equal principal schedule conserves principal

### FC-319 — `src/financial_math/schedules/mod.rs`

- **Responsibility:** Declare and curate financial_math/schedules module
- **Inputs:** Qualified child declarations: src/financial_math/schedules/amortisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/schedules/amortisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-320 — `src/financial_math/sensitivity/derivatives.rs`

- **Responsibility:** Calculate financial sensitivity
- **Inputs:** Qualified model, parameter, differentiation convention
- **Outputs:** Derivative or bounded estimate
- **Invariant:** Units and perturbation recorded
- **Failure:** Discontinuity or unbounded error
- **Semantic prerequisite:** Common numerical approximation
- **Acceptance:** Linear payoff slope exact away from kink

### FC-321 — `src/financial_math/sensitivity/mod.rs`

- **Responsibility:** Declare and curate financial_math/sensitivity module
- **Inputs:** Qualified child declarations: src/financial_math/sensitivity/derivatives.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/sensitivity/derivatives.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-322 — `src/financial_math/solvers/irr.rs`

- **Responsibility:** Solve cash-flow yield equation
- **Inputs:** Dated signed flows, search domain, precision budget
- **Outputs:** Root candidates and convergence evidence
- **Invariant:** No assumption of unique root
- **Failure:** No root, multiple roots or exhausted search
- **Semantic prerequisite:** Common solvers; cash_flows/present_value.rs
- **Acceptance:** Flows -100,230,-132 have roots 10% and 20% for equal periods

### FC-323 — `src/financial_math/solvers/mod.rs`

- **Responsibility:** Declare and curate financial_math/solvers module
- **Inputs:** Qualified child declarations: src/financial_math/solvers/irr.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/solvers/irr.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-324 — `src/financial_math/time_value/discounting.rs`

- **Responsibility:** Compute discount and accumulation factors
- **Inputs:** Rate convention, exact time fraction, precision context
- **Outputs:** Exact rational or certified factor
- **Invariant:** Positive admissible factor; no float fallback
- **Failure:** Invalid rate domain or exhausted precision
- **Semantic prerequisite:** rates/conventions.rs; Common transcendental algorithms
- **Acceptance:** Zero rate yields factor one

### FC-325 — `src/financial_math/time_value/mod.rs`

- **Responsibility:** Declare and curate financial_math/time_value module
- **Inputs:** Qualified child declarations: src/financial_math/time_value/discounting.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/time_value/discounting.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-326 — `src/statistics/aggregation/mod.rs`

- **Responsibility:** Declare and curate statistics/aggregation module
- **Inputs:** Qualified child declarations: src/statistics/aggregation/scenarios.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/aggregation/scenarios.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-327 — `src/statistics/aggregation/scenarios.rs`

- **Responsibility:** Aggregate weighted scenario outcomes
- **Inputs:** Outcomes, weights, units, scenario IDs
- **Outputs:** Expectation and provenance
- **Invariant:** No incompatible units or silent normalization
- **Failure:** Invalid weights or missing outcome
- **Semantic prerequisite:** probability/weights.rs; Common accumulation
- **Acceptance:** Equal weights on 2 and 4 yield 3

### FC-328 — `src/statistics/descriptive/mod.rs`

- **Responsibility:** Declare and curate statistics/descriptive module
- **Inputs:** Qualified child declarations: src/statistics/descriptive/moments.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/descriptive/moments.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-329 — `src/statistics/descriptive/moments.rs`

- **Responsibility:** Compute descriptive moments
- **Inputs:** Observations, weights, population or sample convention
- **Outputs:** Mean and variance with exactness evidence
- **Invariant:** Sample and population denominators distinct
- **Failure:** Empty sample or undefined degrees of freedom
- **Semantic prerequisite:** Common rational and accumulation
- **Acceptance:** Population variance of 1 and 3 equals 1

### FC-330 — `src/statistics/distributions/continuous.rs`

- **Responsibility:** Evaluate continuous distribution functions
- **Inputs:** Distribution edition, parameters, argument, precision
- **Outputs:** Bounded density or probability
- **Invariant:** CDF monotone within certified bounds
- **Failure:** Invalid parameters or insufficient precision
- **Semantic prerequisite:** Common approximation; probability/weights.rs
- **Acceptance:** CDF bounds remain within zero and one

### FC-331 — `src/statistics/distributions/discrete.rs`

- **Responsibility:** Evaluate discrete probability masses
- **Inputs:** Support, parameters, outcome
- **Outputs:** Exact or bounded mass
- **Invariant:** Mass nonnegative and normalized
- **Failure:** Invalid support or parameters
- **Semantic prerequisite:** probability/weights.rs; Common rational
- **Acceptance:** Fair two-outcome mass is 1/2 each

### FC-332 — `src/statistics/distributions/mod.rs`

- **Responsibility:** Declare and curate statistics/distributions module
- **Inputs:** Qualified child declarations: src/statistics/distributions/continuous.rs, src/statistics/distributions/discrete.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/distributions/continuous.rs; src/statistics/distributions/discrete.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-333 — `src/statistics/estimation/mod.rs`

- **Responsibility:** Declare and curate statistics/estimation module
- **Inputs:** Qualified child declarations: src/statistics/estimation/regression.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/estimation/regression.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-334 — `src/statistics/estimation/regression.rs`

- **Responsibility:** Fit qualified regression model
- **Inputs:** Design matrix, response, weights, method
- **Outputs:** Coefficients and diagnostics
- **Invariant:** No silent rank deficiency
- **Failure:** Singular design or convergence failure
- **Semantic prerequisite:** Common solvers; descriptive/moments.rs
- **Acceptance:** Constant predictor with intercept reports rank deficiency

### FC-335 — `src/statistics/forecasting/mod.rs`

- **Responsibility:** Declare and curate statistics/forecasting module
- **Inputs:** Qualified child declarations: src/statistics/forecasting/time_series.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/forecasting/time_series.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-336 — `src/statistics/forecasting/time_series.rs`

- **Responsibility:** Evaluate versioned time-series model
- **Inputs:** Ordered observations, model edition, horizon
- **Outputs:** Forecast and uncertainty evidence
- **Invariant:** No future observation leakage
- **Failure:** Missing time policy or invalid model
- **Semantic prerequisite:** estimation/regression.rs; uncertainty/intervals.rs; Calendar
- **Acceptance:** Training cutoff excludes later observations

### FC-337 — `src/statistics/mod.rs`

- **Responsibility:** Declare and curate statistics module
- **Inputs:** Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/aggregation/mod.rs; src/statistics/descriptive/mod.rs; src/statistics/distributions/mod.rs; src/statistics/estimation/mod.rs; src/statistics/forecasting/mod.rs; src/statistics/probability/mod.rs; src/statistics/ranking/mod.rs; src/statistics/sampling/mod.rs; src/statistics/uncertainty/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-338 — `src/statistics/probability/mod.rs`

- **Responsibility:** Declare and curate statistics/probability module
- **Inputs:** Qualified child declarations: src/statistics/probability/weights.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/probability/weights.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-339 — `src/statistics/probability/weights.rs`

- **Responsibility:** Validate probability weights
- **Inputs:** Exact or bounded weights, normalization policy
- **Outputs:** Qualified distribution weights
- **Invariant:** Nonnegative and total one unless explicit normalization
- **Failure:** Negative or zero total
- **Semantic prerequisite:** Common rational arithmetic
- **Acceptance:** Weights 1/3 and 2/3 sum exactly to one

### FC-340 — `src/statistics/ranking/mod.rs`

- **Responsibility:** Declare and curate statistics/ranking module
- **Inputs:** Qualified child declarations: src/statistics/ranking/quantiles.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/ranking/quantiles.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-341 — `src/statistics/ranking/quantiles.rs`

- **Responsibility:** Compute convention-specific quantiles
- **Inputs:** Ordered sample, probability, interpolation edition
- **Outputs:** Quantile with convention evidence
- **Invariant:** No hidden interpolation choice
- **Failure:** Empty sample or invalid probability
- **Semantic prerequisite:** Common comparison and interpolation
- **Acceptance:** Median of 1 and 3 under midpoint convention is 2

### FC-342 — `src/statistics/sampling/mod.rs`

- **Responsibility:** Declare and curate statistics/sampling module
- **Inputs:** Qualified child declarations: src/statistics/sampling/reproducibility.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/sampling/reproducibility.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-343 — `src/statistics/sampling/reproducibility.rs`

- **Responsibility:** Specify reproducible sampling stream
- **Inputs:** Algorithm edition, seed, stream ID, draw index
- **Outputs:** Deterministic sample evidence
- **Invariant:** No use as security randomness
- **Failure:** Unsupported edition or exhausted stream
- **Semantic prerequisite:** Common integers; distributions
- **Acceptance:** Same seed and stream reproduce draws independent of partition

### FC-344 — `src/statistics/uncertainty/intervals.rs`

- **Responsibility:** Construct qualified uncertainty intervals
- **Inputs:** Estimate, method, coverage, assumptions
- **Outputs:** Interval and interpretation
- **Invariant:** Confidence not prediction or numerical error
- **Failure:** Invalid coverage or missing assumptions
- **Semantic prerequisite:** distributions; Common approximation
- **Acceptance:** Coverage outside zero to one rejected

### FC-345 — `src/statistics/uncertainty/mod.rs`

- **Responsibility:** Declare and curate statistics/uncertainty module
- **Inputs:** Qualified child declarations: src/statistics/uncertainty/intervals.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/uncertainty/intervals.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-346 — `src/actuarial/annuities/life_contingent.rs`

- **Responsibility:** Calculate life-contingent annuity value
- **Inputs:** Payment schedule, survival probabilities, discount factors
- **Outputs:** Exact or bounded expected present value
- **Invariant:** Payment timing explicit
- **Failure:** Missing mortality or discount evidence
- **Semantic prerequisite:** survival/transitions.rs; Financial Mathematics
- **Acceptance:** Certain survival reduces to ordinary annuity

### FC-347 — `src/actuarial/annuities/mod.rs`

- **Responsibility:** Declare and curate actuarial/annuities module
- **Inputs:** Qualified child declarations: src/actuarial/annuities/life_contingent.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/annuities/life_contingent.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-348 — `src/actuarial/assumptions/editions.rs`

- **Responsibility:** Bind immutable actuarial assumption sets
- **Inputs:** Table editions, improvement model, effective and recorded dates
- **Outputs:** Qualified assumption snapshot
- **Invariant:** No retrospective overwrite
- **Failure:** Missing edition or contradictory validity
- **Semantic prerequisite:** Common versions; Calendar
- **Acceptance:** Revised mortality retains earlier valuation basis

### FC-349 — `src/actuarial/assumptions/mod.rs`

- **Responsibility:** Declare and curate actuarial/assumptions module
- **Inputs:** Qualified child declarations: src/actuarial/assumptions/editions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/assumptions/editions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-350 — `src/actuarial/cash_flows/contingencies.rs`

- **Responsibility:** Evaluate contingent expected cash flows
- **Inputs:** Benefit terms, transition probabilities, timing
- **Outputs:** Expected cash-flow candidates
- **Invariant:** Expectation not actual payment
- **Failure:** Unknown trigger or incompatible currency
- **Semantic prerequisite:** survival/transitions.rs; Contracts; Common Money
- **Acceptance:** Zero event probability gives zero expected benefit

### FC-351 — `src/actuarial/cash_flows/mod.rs`

- **Responsibility:** Declare and curate actuarial/cash_flows module
- **Inputs:** Qualified child declarations: src/actuarial/cash_flows/contingencies.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/cash_flows/contingencies.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-352 — `src/actuarial/experience/assumption_changes.rs`

- **Responsibility:** Compare experience and assumption revisions
- **Inputs:** Observed exposures, events, old and new assumptions
- **Outputs:** Experience diagnostics and attribution
- **Invariant:** No automatic assumption adoption
- **Failure:** Missing exposure or incomparable basis
- **Semantic prerequisite:** Statistics; assumptions/editions.rs
- **Acceptance:** Zero exposure yields undefined rate not zero

### FC-353 — `src/actuarial/experience/mod.rs`

- **Responsibility:** Declare and curate actuarial/experience module
- **Inputs:** Qualified child declarations: src/actuarial/experience/assumption_changes.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/experience/assumption_changes.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-354 — `src/actuarial/life_tables/mod.rs`

- **Responsibility:** Declare and curate actuarial/life_tables module
- **Inputs:** Qualified child declarations: src/actuarial/life_tables/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/life_tables/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-355 — `src/actuarial/life_tables/validation.rs`

- **Responsibility:** Validate mortality and survival tables
- **Inputs:** Age basis, qx, lx, table edition
- **Outputs:** Qualified life table
- **Invariant:** Probabilities bounded and survival nonincreasing
- **Failure:** Inconsistent table or missing required age
- **Semantic prerequisite:** Statistics weights; assumptions/editions.rs
- **Acceptance:** qx greater than one rejected

### FC-356 — `src/actuarial/mod.rs`

- **Responsibility:** Declare and curate actuarial module
- **Inputs:** Qualified child declarations: src/actuarial/annuities/mod.rs, src/actuarial/assumptions/mod.rs, src/actuarial/cash_flows/mod.rs, src/actuarial/experience/mod.rs, src/actuarial/life_tables/mod.rs, src/actuarial/models/mod.rs, src/actuarial/results/mod.rs, src/actuarial/survival/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/annuities/mod.rs; src/actuarial/assumptions/mod.rs; src/actuarial/cash_flows/mod.rs; src/actuarial/experience/mod.rs; src/actuarial/life_tables/mod.rs; src/actuarial/models/mod.rs; src/actuarial/results/mod.rs; src/actuarial/survival/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-357 — `src/actuarial/models/mod.rs`

- **Responsibility:** Declare and curate actuarial/models module
- **Inputs:** Qualified child declarations: src/actuarial/models/projection.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/models/projection.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-358 — `src/actuarial/models/projection.rs`

- **Responsibility:** Project multi-state actuarial model
- **Inputs:** Initial state, transition assumptions, horizon, scenario
- **Outputs:** State probabilities and expected flows
- **Invariant:** Probability mass conserved
- **Failure:** Invalid transition or resource exhaustion
- **Semantic prerequisite:** survival/transitions.rs; cash_flows/contingencies.rs
- **Acceptance:** Absorbing death state cannot return to alive

### FC-359 — `src/actuarial/results/assurance.rs`

- **Responsibility:** Bind actuarial results to reproducibility evidence
- **Inputs:** Model edition, assumptions, inputs, numerical bounds
- **Outputs:** Qualified result evidence
- **Invariant:** No regulatory certification claim
- **Failure:** Missing provenance or unresolved precision
- **Semantic prerequisite:** assumptions/editions.rs; models/projection.rs
- **Acceptance:** Changed assumption edition changes result evidence

### FC-360 — `src/actuarial/results/mod.rs`

- **Responsibility:** Declare and curate actuarial/results module
- **Inputs:** Qualified child declarations: src/actuarial/results/assurance.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/results/assurance.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-361 — `src/actuarial/survival/mod.rs`

- **Responsibility:** Declare and curate actuarial/survival module
- **Inputs:** Qualified child declarations: src/actuarial/survival/transitions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/survival/transitions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-362 — `src/actuarial/survival/transitions.rs`

- **Responsibility:** Compute survival and state transitions
- **Inputs:** Qualified table, interval, transition convention
- **Outputs:** Survival or transition probabilities
- **Invariant:** No negative mass or implicit interpolation
- **Failure:** Unsupported age or invalid transition
- **Semantic prerequisite:** life_tables/validation.rs; Calendar
- **Acceptance:** Survival over two periods equals product of conditional survivals

Batch 24: FC-309–FC-362; 362/487 individually contracted; 125 pending. Three standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Batch 25 — Market Data and Valuation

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

### FC-381 — `src/valuation/approaches/cost.rs`

- **Responsibility:** Evaluate supplied cost approach model
- **Inputs:** Replacement cost, deterioration evidence, units, currency
- **Outputs:** Qualified measurement and assumptions
- **Invariant:** No implicit depreciation or accounting posting
- **Failure:** Missing adjustment evidence
- **Semantic prerequisite:** Common Money; Units; inputs/evidence.rs
- **Acceptance:** Cost 100 less qualified adjustment 20 equals 80

### FC-382 — `src/valuation/approaches/income.rs`

- **Responsibility:** Evaluate income approach using shared financial mathematics
- **Inputs:** Forecast cash flows, discount basis, terminal assumptions
- **Outputs:** Present value with uncertainty evidence
- **Invariant:** No duplicate discount engine
- **Failure:** Missing factor or incompatible currency
- **Semantic prerequisite:** Financial Mathematics; inputs/evidence.rs
- **Acceptance:** 100 at factor 4/5 yields 80

### FC-383 — `src/valuation/approaches/market.rs`

- **Responsibility:** Evaluate comparable market approach
- **Inputs:** Qualified comparables, adjustment model, measurement basis
- **Outputs:** Measurement and comparable references
- **Invariant:** No invented comparable or automatic midpoint
- **Failure:** Missing comparable or adjustment evidence
- **Semantic prerequisite:** Market Data; inputs/evidence.rs
- **Acceptance:** Unqualified comparable excluded with reason

### FC-384 — `src/valuation/approaches/mod.rs`

- **Responsibility:** Declare and curate valuation/approaches module
- **Inputs:** Qualified child declarations: src/valuation/approaches/cost.rs, src/valuation/approaches/income.rs, src/valuation/approaches/market.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/approaches/cost.rs; src/valuation/approaches/income.rs; src/valuation/approaches/market.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-385 — `src/valuation/history/mod.rs`

- **Responsibility:** Declare and curate valuation/history module
- **Inputs:** Qualified child declarations: src/valuation/history/reproduction.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/history/reproduction.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-386 — `src/valuation/history/reproduction.rs`

- **Responsibility:** Reproduce historical measurement from pinned evidence
- **Inputs:** Model edition, input snapshot, precision and policy
- **Outputs:** Reproduced result or explicit mismatch
- **Invariant:** No substitution of latest observation
- **Failure:** Unavailable edition or digest mismatch
- **Semantic prerequisite:** methods/registry.rs; inputs/evidence.rs; Common encoding
- **Acceptance:** Later quote cannot change pinned historical result

### FC-387 — `src/valuation/inputs/evidence.rs`

- **Responsibility:** Bind measurement inputs and assumptions
- **Inputs:** Observation references, currency, units, dates, model assumptions
- **Outputs:** Qualified input snapshot
- **Invariant:** Missing distinct from zero; no future leakage
- **Failure:** Missing required evidence or incompatible basis
- **Semantic prerequisite:** Market Data; Currency; Units; Calendar
- **Acceptance:** Missing discount rate fails rather than zero

### FC-388 — `src/valuation/inputs/mod.rs`

- **Responsibility:** Declare and curate valuation/inputs module
- **Inputs:** Qualified child declarations: src/valuation/inputs/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/inputs/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-389 — `src/valuation/measurement/hierarchy.rs`

- **Responsibility:** Classify input observability under supplied measurement policy
- **Inputs:** Input evidence, hierarchy edition, significance rule
- **Outputs:** Classification and rationale
- **Invariant:** No universal hierarchy across standards
- **Failure:** Missing policy or unresolved significance
- **Semantic prerequisite:** Standards; inputs/evidence.rs
- **Acceptance:** Significant unobservable input cannot be labelled observable solely by other inputs

### FC-390 — `src/valuation/measurement/mod.rs`

- **Responsibility:** Declare and curate valuation/measurement module
- **Inputs:** Qualified child declarations: src/valuation/measurement/hierarchy.rs, src/valuation/measurement/recoverable.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/measurement/hierarchy.rs; src/valuation/measurement/recoverable.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-391 — `src/valuation/measurement/recoverable.rs`

- **Responsibility:** Compare qualified recoverable amount candidates under supplied policy
- **Inputs:** Value in use, fair value less disposal costs, policy edition
- **Outputs:** Selected amount and basis
- **Invariant:** No accounting impairment decision
- **Failure:** Incompatible currency or missing required measure
- **Semantic prerequisite:** approaches/income.rs; approaches/market.rs; Standards
- **Acceptance:** Under max rule 80 and 90 select 90

### FC-392 — `src/valuation/methods/mod.rs`

- **Responsibility:** Declare and curate valuation/methods module
- **Inputs:** Qualified child declarations: src/valuation/methods/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/methods/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-393 — `src/valuation/methods/registry.rs`

- **Responsibility:** Resolve versioned measurement method definitions
- **Inputs:** Method ID, edition, applicability evidence
- **Outputs:** Qualified method descriptor
- **Invariant:** No automatic substitution of method
- **Failure:** Unknown edition or incompatible scope
- **Semantic prerequisite:** Common identifiers and versions; Standards
- **Acceptance:** Unknown method fails explicitly

### FC-394 — `src/valuation/mod.rs`

- **Responsibility:** Declare and curate valuation module
- **Inputs:** Qualified child declarations: src/valuation/approaches/mod.rs, src/valuation/history/mod.rs, src/valuation/inputs/mod.rs, src/valuation/measurement/mod.rs, src/valuation/methods/mod.rs, src/valuation/pricing/mod.rs, src/valuation/results/mod.rs, src/valuation/uncertainty/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/approaches/mod.rs; src/valuation/history/mod.rs; src/valuation/inputs/mod.rs; src/valuation/measurement/mod.rs; src/valuation/methods/mod.rs; src/valuation/pricing/mod.rs; src/valuation/results/mod.rs; src/valuation/uncertainty/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-395 — `src/valuation/pricing/mod.rs`

- **Responsibility:** Declare and curate valuation/pricing module
- **Inputs:** Qualified child declarations: src/valuation/pricing/options.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/pricing/options.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-396 — `src/valuation/pricing/options.rs`

- **Responsibility:** Evaluate qualified option pricing model
- **Inputs:** Instrument terms, market inputs, model edition, precision
- **Outputs:** Price or certified bounds
- **Invariant:** Payoff distinct from model price
- **Failure:** Invalid model domain or missing volatility
- **Semantic prerequisite:** Financial Instruments; Financial Mathematics; Statistics; inputs/evidence.rs
- **Acceptance:** At expiry call payoff equals max(spot-strike,0)

### FC-397 — `src/valuation/results/mod.rs`

- **Responsibility:** Declare and curate valuation/results module
- **Inputs:** Qualified child declarations: src/valuation/results/quantisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/results/quantisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-398 — `src/valuation/results/quantisation.rs`

- **Responsibility:** Apply explicit result quantisation through shared arithmetic
- **Inputs:** Measurement interval, quantum, rounding rule
- **Outputs:** Rounded result and residual or unresolved
- **Invariant:** No hidden rounding
- **Failure:** Bounds span different rounded values
- **Semantic prerequisite:** Common monetary and rounding
- **Acceptance:** Interval straddling rounding boundary remains unresolved

### FC-399 — `src/valuation/uncertainty/mod.rs`

- **Responsibility:** Declare and curate valuation/uncertainty module
- **Inputs:** Qualified child declarations: src/valuation/uncertainty/sensitivity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/uncertainty/sensitivity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-400 — `src/valuation/uncertainty/sensitivity.rs`

- **Responsibility:** Evaluate measurement sensitivity under named perturbations
- **Inputs:** Model, base inputs, parameter changes, uncertainty method
- **Outputs:** Scenario results and sensitivity evidence
- **Invariant:** Numerical error distinct from model uncertainty
- **Failure:** Invalid perturbation or nonconvergence
- **Semantic prerequisite:** Financial Mathematics; Statistics; methods/registry.rs
- **Acceptance:** Linear model slope reproduces exact coefficient

Batch 25: FC-363–FC-400; 400/487 individually contracted; 87 pending. Two standalone specialist specifications written. Test and vector candidates remain pending individual qualification. No repository rescan or source changes. Original specialist designs unavailable; final replacement blocked.


## Batch 26 — Individual supporting file contracts

### FC-401 — `COMMON-DESIGN.md`

- **Responsibility:** Maintain normative design for COMMON-DESIGN.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Comprehensive design specification for `common/`; 1. Repository verification and institutional purpose; 2. Observed source and migration ownership; 3. Proposed expanded structure; 4. Exact numerical and monetary architecture
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

### FC-402 — `Cargo.toml`

- **Responsibility:** Declare approved package targets and dependencies
- **Inputs:** Reviewed ADRs, target list and dependency versions
- **Outputs:** Cargo manifest
- **Invariant:** No unapproved workspace dependency or unsafe first-party code
- **Failure:** Unresolved dependency or target conflict
- **Semantic prerequisite:** ADR-001/003 and R1
- **Acceptance:** Cargo metadata and locked builds resolve approved targets; no duplicate test registration

### FC-403 — `benches/accumulation.rs`

- **Responsibility:** Measure accumulation scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified accumulation interfaces
- **Acceptance:** partitioned exact sums equal serial sum; failed update preserves prior state

### FC-404 — `benches/allocation.rs`

- **Responsibility:** Measure allocation scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified allocation interfaces
- **Acceptance:** signed allocation conserves exact total; deterministic residual tie handling

### FC-405 — `benches/encoding.rs`

- **Responsibility:** Measure encoding scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified encoding interfaces
- **Acceptance:** duplicate fields reject; null, absent and zero remain distinct

### FC-406 — `benches/hashing.rs`

- **Responsibility:** Measure hashing scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified hashing interfaces
- **Acceptance:** chunked and single-pass digest agree for same bytes

### FC-407 — `benches/identifiers.rs`

- **Responsibility:** Measure identifiers scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified identifiers interfaces
- **Acceptance:** same local ID in different namespaces remains distinct

### FC-408 — `benches/monetary.rs`

- **Responsibility:** Measure monetary scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified monetary interfaces
- **Acceptance:** USD plus EUR rejects; 0.0000001 preserved internally

### FC-409 — `benches/numerical.rs`

- **Responsibility:** Measure numerical scaling under configurable workloads
- **Inputs:** Validated inputs, size/precision sweep and resource budget
- **Outputs:** Timing and resource measurements with environment metadata
- **Invariant:** Assert correct result before timing; no fabricated thresholds
- **Failure:** Incorrect result or exhausted workload reported separately
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified numerical interfaces
- **Acceptance:** solver convergence bounds verified; nonconvergence reported

### FC-410 — `conformance/PORTABLE-CONFORMANCE.md`

- **Responsibility:** Maintain normative design for PORTABLE-CONFORMANCE.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with PC-01 — Vector envelope; PC-02 — Independent oracle; PC-03 — Harness ownership; PC-04 — Portable execution; PC-05 — Negative and metamorphic tests
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

### FC-411 — `examples/exact_money.rs`

- **Responsibility:** Demonstrate exact monetary operations
- **Inputs:** Explicit currency identity and decimal strings
- **Outputs:** Runnable example with checked results
- **Invariant:** No float or implicit conversion
- **Failure:** Invalid amount or incompatible currency
- **Semantic prerequisite:** specifications/MONETARY-SEMANTICS.md
- **Acceptance:** 0.1 plus 0.2 equals 0.3; cross-currency addition rejects

### FC-412 — `specifications/CANONICAL-ENCODING.md`

- **Responsibility:** Maintain normative design for CANONICAL-ENCODING.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with 1. Versioned encoding contract; 2. Proposed decimal and integer grammar; 3. Text and structure; 4. Digest boundary; 5. Failure and resource model
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

### FC-413 — `specifications/EXACT-NUMERIC-SEMANTICS.md`

- **Responsibility:** Maintain normative design for EXACT-NUMERIC-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Representation and equality; Arithmetic; Approximation and quantization; Resource and reproducibility; Acceptance vectors
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

### FC-414 — `specifications/MONETARY-SEMANTICS.md`

- **Responsibility:** Maintain normative design for MONETARY-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Value and identity; Operations; Allocation; Boundaries and historical compatibility; Acceptance vectors
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

### FC-415 — `specifications/RESOURCE-AND-FAILURE-MODEL.md`

- **Responsibility:** Maintain normative design for RESOURCE-AND-FAILURE-MODEL.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with RFM-01 — Budget contract; RFM-02 — Numerical growth; RFM-03 — Streaming and cancellation; RFM-04 — Failure atomicity; RFM-05 — Concurrency and isolation
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval

### FC-416 — `test_vectors/arithmetic/vectors.json`

- **Responsibility:** Portable independent oracle dataset for arithmetic
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 0.1 + 0.2 equals 0.3; division by zero fails

### FC-417 — `test_vectors/compatibility/vectors.json`

- **Responsibility:** Portable independent oracle dataset for compatibility
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** historical bytes remain unchanged; unknown edition rejects

### FC-418 — `test_vectors/cryptographic/vectors.json`

- **Responsibility:** Portable independent oracle dataset for cryptographic
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** known digest vectors match independent oracle; unknown algorithm rejects

### FC-419 — `test_vectors/manifest.json`

- **Responsibility:** Bind every vector dataset to identity and digest
- **Inputs:** Canonical dataset paths, editions and exact bytes
- **Outputs:** Complete manifest
- **Invariant:** Unique case and dataset IDs; no missing dataset
- **Failure:** Digest mismatch or unknown schema
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md
- **Acceptance:** Reject omitted, duplicate or altered dataset

### FC-420 — `test_vectors/monetary/vectors.json`

- **Responsibility:** Portable independent oracle dataset for monetary
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** USD plus EUR rejects; 0.0000001 preserved internally

### FC-421 — `test_vectors/temporal/vectors.json`

- **Responsibility:** Portable independent oracle dataset for temporal
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** adjacent half-open intervals do not double count; ambiguous local time rejects

### FC-422 — `tests/allocation/cases.rs`

- **Responsibility:** Execute allocation positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** signed allocation conserves exact total; deterministic residual tie handling

### FC-423 — `tests/arithmetic/cases.rs`

- **Responsibility:** Execute arithmetic positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** 0.1 + 0.2 equals 0.3; division by zero fails

### FC-424 — `tests/compatibility/cases.rs`

- **Responsibility:** Execute compatibility positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** historical bytes remain unchanged; unknown edition rejects

### FC-425 — `tests/concurrency/cases.rs`

- **Responsibility:** Execute concurrency positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** failed concurrent update cannot publish partial state; partition sums equal exact serial sum

### FC-426 — `tests/conformance.rs`

- **Responsibility:** Register foundational nested cases once
- **Inputs:** Foundation case modules and manifest
- **Outputs:** Cargo-discoverable harness
- **Invariant:** No duplicate execution or omitted case
- **Failure:** Missing module or failed assertion
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md
- **Acceptance:** Enumerate every foundational group and reject missing cases

### FC-427 — `tests/conformance/cases.rs`

- **Responsibility:** Execute conformance positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** missing or duplicate case ID blocks coverage

### FC-428 — `tests/cross_component.rs`

- **Responsibility:** Verify composition of shared primitives and specialists
- **Inputs:** Qualified money, currency, units, calendar and mathematical interfaces
- **Outputs:** Composition assertions
- **Invariant:** No second implementation or duplicate unit tests
- **Failure:** Incompatible evidence or wrong composed result
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md
- **Acceptance:** Currency conversion and temporal discounting preserve exact evidence and reject incompatible inputs

### FC-429 — `tests/cryptography/cases.rs`

- **Responsibility:** Execute cryptography positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** known digest vectors match independent oracle; interrupted stream has no final digest

### FC-430 — `tests/determinism/cases.rs`

- **Responsibility:** Execute determinism positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** pinned input and edition produce identical canonical bytes across targets

### FC-431 — `tests/encoding/cases.rs`

- **Responsibility:** Execute encoding positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** duplicate fields reject; null, absent and zero remain distinct

### FC-432 — `tests/identifiers/cases.rs`

- **Responsibility:** Execute identifiers positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** same local ID in different namespaces remains distinct

### FC-433 — `tests/monetary/cases.rs`

- **Responsibility:** Execute monetary positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** USD plus EUR rejects; 0.0000001 preserved internally

### FC-434 — `tests/precision/cases.rs`

- **Responsibility:** Execute precision positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** 1/3 remains rational or explicitly bounded; no silent rounding

### FC-435 — `tests/properties/cases.rs`

- **Responsibility:** Execute properties positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** exact associativity and allocation conservation; no approximate associativity assumption

### FC-436 — `tests/resource_limits/cases.rs`

- **Responsibility:** Execute resource_limits positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** huge exponent under small budget rejects before expansion; cancellation leaves no success

### FC-437 — `tests/secret.rs`

- **Responsibility:** Verify sensitive diagnostic handling
- **Inputs:** Synthetic secret-bearing input and error paths
- **Outputs:** Redaction assertions
- **Invariant:** No actual secrets or sensitive payloads in diagnostics
- **Failure:** Secret leakage or unredacted error
- **Semantic prerequisite:** specifications/RESOURCE-AND-FAILURE-MODEL.md
- **Acceptance:** Synthetic marker absent from error/debug output where confidentiality required

### FC-438 — `tests/specialists.rs`

- **Responsibility:** Register all sixteen specialist modules once
- **Inputs:** Specialist contract modules and manifest
- **Outputs:** Cargo-discoverable harness
- **Invariant:** Exactly one registration per specialist
- **Failure:** Missing or duplicate specialist
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md
- **Acceptance:** All sixteen groups discovered and executed

### FC-439 — `tests/temporal/cases.rs`

- **Responsibility:** Execute temporal positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- **Acceptance:** adjacent half-open intervals do not double count; ambiguous local time rejects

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

### FC-449 — `specifications/commodities/REFERENCE-SEMANTICS.md`

- **Responsibility:** Maintain normative design for REFERENCE-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; wet-to-dry conversion without moisture evidence rejects

### FC-450 — `test_vectors/commodities/vectors.json`

- **Responsibility:** Portable independent oracle dataset for commodities
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** wet-to-dry conversion without moisture evidence rejects

### FC-451 — `tests/commodities/contracts.rs`

- **Responsibility:** Execute commodities positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** wet-to-dry conversion without moisture evidence rejects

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

### FC-455 — `specifications/calendar/TEMPORAL-CONVENTIONS.md`

- **Responsibility:** Maintain normative design for TEMPORAL-CONVENTIONS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 1900 leap day rejects; ACT/365F one day equals 1/365

### FC-456 — `test_vectors/calendar/vectors.json`

- **Responsibility:** Portable independent oracle dataset for calendar
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 1900 leap day rejects; ACT/365F one day equals 1/365

### FC-457 — `tests/calendar/contracts.rs`

- **Responsibility:** Execute calendar positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 1900 leap day rejects; ACT/365F one day equals 1/365

### FC-458 — `specifications/classification/SCHEME-SEMANTICS.md`

- **Responsibility:** Maintain normative design for SCHEME-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; code 001 preserves zeros; cyclic hierarchy rejects

### FC-459 — `test_vectors/classification/vectors.json`

- **Responsibility:** Portable independent oracle dataset for classification
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** code 001 preserves zeros; cyclic hierarchy rejects

### FC-460 — `tests/classification/contracts.rs`

- **Responsibility:** Execute classification positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** code 001 preserves zeros; cyclic hierarchy rejects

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

### FC-467 — `specifications/valuation/MEASUREMENT-MODELS.md`

- **Responsibility:** Maintain normative design for MEASUREMENT-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Measurement contract; Approaches; Measurement policy and uncertainty; Acceptance and failure
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved

### FC-468 — `test_vectors/valuation/vectors.json`

- **Responsibility:** Portable independent oracle dataset for valuation
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved

### FC-469 — `tests/valuation/contracts.rs`

- **Responsibility:** Execute valuation positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved

### FC-470 — `specifications/financial_math/FINANCIAL-MODELS.md`

- **Responsibility:** Maintain normative design for FINANCIAL-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Model contract; Time value and curves; Schedules and solvers; Qualification
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; zero rate factor equals 1; multiple IRR roots not silently collapsed

### FC-471 — `test_vectors/financial_math/vectors.json`

- **Responsibility:** Portable independent oracle dataset for financial_math
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** zero rate factor equals 1; multiple IRR roots not silently collapsed

### FC-472 — `tests/financial_math/contracts.rs`

- **Responsibility:** Execute financial_math positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** zero rate factor equals 1; multiple IRR roots not silently collapsed

### FC-473 — `specifications/actuarial/LIFE-CONTINGENT-MODELS.md`

- **Responsibility:** Maintain normative design for LIFE-CONTINGENT-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Assumption evidence; Survival and multi-state projection; Expected benefits and annuities; Qualification and assurance
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; certain survival reduces to ordinary annuity; invalid probability rejects

### FC-474 — `test_vectors/actuarial/vectors.json`

- **Responsibility:** Portable independent oracle dataset for actuarial
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** certain survival reduces to ordinary annuity; invalid probability rejects

### FC-475 — `tests/actuarial/contracts.rs`

- **Responsibility:** Execute actuarial positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** certain survival reduces to ordinary annuity; invalid probability rejects

### FC-476 — `specifications/economic_events/OCCURRENCE-SEMANTICS.md`

- **Responsibility:** Maintain normative design for OCCURRENCE-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects

### FC-477 — `test_vectors/economic_events/vectors.json`

- **Responsibility:** Portable independent oracle dataset for economic_events
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects

### FC-478 — `tests/economic_events/contracts.rs`

- **Responsibility:** Execute economic_events positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects

### FC-479 — `specifications/contracts/TERM-SEMANTICS.md`

- **Responsibility:** Maintain normative design for TERM-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; unknown condition does not activate obligation; original revision retained

### FC-480 — `test_vectors/contracts/vectors.json`

- **Responsibility:** Portable independent oracle dataset for contracts
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** unknown condition does not activate obligation; original revision retained

### FC-481 — `tests/contracts/contracts.rs`

- **Responsibility:** Execute contracts positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** unknown condition does not activate obligation; original revision retained

### FC-482 — `specifications/statistics/STATISTICAL-MODELS.md`

- **Responsibility:** Maintain normative design for STATISTICAL-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Observation and probability contract; Estimation and uncertainty; Reproducible sampling; Qualification
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; population variance of 1 and 3 equals 1; empty sample rejects

### FC-483 — `test_vectors/statistics/vectors.json`

- **Responsibility:** Portable independent oracle dataset for statistics
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** population variance of 1 and 3 equals 1; empty sample rejects

### FC-484 — `tests/statistics/contracts.rs`

- **Responsibility:** Execute statistics positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** population variance of 1 and 3 equals 1; empty sample rejects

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


## Batch 26 — Supporting file qualification

FC-401–FC-487 complete the initial 487-path responsibility register. All 21 planned standalone Common specifications are now present. PORTABLE-CONFORMANCE.md follows the canonical inventory under conformance/, not specifications/. Supporting test, vector, benchmark and package contracts are design-only; no executable artifacts or tests created. Original specialist designs remain unavailable; final replacement blocked. Next: requirement traceability and dependency qualification.


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `root` has 195 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 28 — Semantic traceability supplement

Component-qualified identifiers disambiguate earlier local contract IDs from collective ownership IDs. Exact candidate path matches are proposed implementation anchors, not evidence of source equivalence. Original requirements and counterexamples remain controlling.

| Contract | Candidate path | FC | Original responsibility | Acceptance obligation |
|---|---|---|---|---|
| commodities:CO-01 | `src/commodities/identity/registry.rs` | FC-260 | Stable commodity identity independent of product labels; edition and namespace distinguish aliases from identity. | Same label with different grade or origin must not merge. |
| commodities:CO-02 | `src/commodities/grades/specifications.rs` | FC-256 | Versioned grade attributes, tolerances and measurement methods; Units owns dimensional quantities. | Reject incompatible units and unknown mandatory grade attributes. |
| commodities:CO-03 | `src/commodities/quality/evidence.rs` | FC-264 | Represent assay, purity, moisture and sampling evidence with provenance and uncertainty; no certification decision. | Missing assay cannot imply pure material. |
| commodities:CO-04 | `src/commodities/quantity/basis.rs` | FC-266 | Declare gross, net, dry or payable quantity basis; conversion requires explicit evidence and exact arithmetic. | Wet-to-dry conversion without moisture evidence fails. |
| commodities:CO-05 | `src/commodities/delivery/reference.rs` | FC-254 | Describe delivery location, condition and specification references; Logistics owns execution. | Different delivery basis cannot silently substitute in price comparison. |
| commodities:CO-06 | `src/commodities/pricing/reference.rs` | FC-263 | Bind commodity edition, quote unit, currency and delivery basis to Market Data observation references; no price engine. | Price per tonne cannot be treated as price per kilogram. |
| commodities:CO-07 | `src/commodities/history/mapping.rs` | FC-257 | Version aliases, supersession and equivalence mappings without rewriting historical identity. | Retired grade remains resolvable at its original edition. |
| contracts:CT-01 | `src/contracts/identity/revisions.rs` | FC-273 | Typed agreement and revision references, parties and roles; Identity owns verified principals. | A party label cannot prove identity or authority. |
| contracts:CT-02 | `src/contracts/terms/rights.rs` | FC-278 | Represent rights, obligations, conditions and beneficiary references without enforcing legal conclusions. | Unknown condition cannot be treated as satisfied. |
| contracts:CT-03 | `src/contracts/terms/consideration.rs` | FC-275 | Represent monetary and nonmonetary consideration with Common Money and Units; no recognition decision. | Incompatible units cannot be aggregated. |
| contracts:CT-04 | `src/contracts/terms/schedules.rs` | FC-279 | Represent due-date rules and schedule references using Calendar; no scheduler or duplicate cash-flow algorithm. | Missing calendar edition prevents deterministic schedule interpretation. |
| contracts:CT-05 | `src/contracts/terms/contingencies.rs` | FC-276 | Represent options, guarantees, termination and contingent obligations as typed evidence. | Unexercised option cannot imply completed obligation. |
| contracts:CT-06 | `src/contracts/amendments/lineage.rs` | FC-268 | Represent amendment, novation and supersession links; domain Contracts owns approval and lifecycle. | Amendment cannot rewrite prior committed evidence. |
| contracts:CT-07 | `src/contracts/evidence/validation.rs` | FC-271 | Validate structural completeness and typed references, not enforceability, signatures or authorization. | Structurally valid agreement cannot be labelled legally enforceable. |
| financial_instruments:FI-01 | `src/financial_instruments/identity/registry.rs` | FC-285 | Typed instrument identity, issuer and edition references; external codes are aliases, not universal identity. | Reused ticker cannot merge two instruments. |
| financial_instruments:FI-02 | `src/financial_instruments/terms/cash_flows.rs` | FC-287 | Represent fixed, contingent, indexed and floating contractual cash-flow terms using exact numbers and explicit conventions. | Unknown index fixing cannot become zero. |
| financial_instruments:FI-03 | `src/financial_instruments/terms/debt.rs` | FC-290 | Represent principal, coupon, maturity, seniority, collateral and embedded option references; no amortisation engine. | Missing maturity is distinct from perpetual terms. |
| financial_instruments:FI-04 | `src/financial_instruments/terms/equity.rs` | FC-292 | Represent share classes, participation, voting and distribution rights; Ownership owns holdings and corporate actions. | Different share classes cannot be treated as identical rights. |
| financial_instruments:FI-05 | `src/financial_instruments/terms/derivatives.rs` | FC-291 | Represent underlying, strike, exercise, settlement, multiplier and payoff description; no pricing or risk engine. | Reject inconsistent settlement currency or multiplier units. |
| financial_instruments:FI-06 | `src/financial_instruments/terms/collective.rs` | FC-288 | Represent fund units, participation, redemption and reference portfolio terms; Investment owns positions. | Fund unit is not a direct holding of underlying assets. |
| financial_instruments:FI-07 | `src/financial_instruments/terms/contingent.rs` | FC-289 | Represent guarantees, insurance-linked and contingent rights with trigger and limit evidence; no actuarial valuation. | Unmet or unknown trigger cannot imply payable amount. |
| financial_instruments:FI-08 | `src/financial_instruments/classification/evidence.rs` | FC-280 | Expose contractual characteristics for Accounting classification including SPPI evidence; no classification verdict. | Instrument label alone cannot establish SPPI. |
| financial_instruments:FI-09 | `src/financial_instruments/history/revisions.rs` | FC-283 | Immutable terms revisions, corporate-action references and lineage; no lifecycle mutation. | Historical valuation retains original terms edition. |
| economic_events:EE-01 | `src/economic_events/identity/occurrence.rs` | FC-301 | Stable occurrence identity scoped to originating authority; distinguish occurrence from delivery and ledger operation. | Redelivery cannot create a new occurrence identity. |
| economic_events:EE-02 | `src/economic_events/taxonomy/kinds.rs` | FC-305 | Extensible versioned economic event vocabulary; Classification owns generic schemes. | Unknown event kind remains explicit, never mapped silently. |
| economic_events:EE-03 | `src/economic_events/facts/resources.rs` | FC-299 | Represent parties, resources, quantities and monetary facts with provenance; domains own fact validity. | Absent amount cannot become zero. |
| economic_events:EE-04 | `src/economic_events/temporal/occurrence.rs` | FC-308 | Distinguish occurrence, effective, observation and recording times using Calendar and root primitives. | Late observation cannot rewrite occurrence time. |
| economic_events:EE-05 | `src/economic_events/relationships/causality.rs` | FC-303 | Represent causal, correction and correlation references; ledger owns commitment causality verification. | Correlation alone cannot prove causal dependency. |
| economic_events:EE-06 | `src/economic_events/evidence/provenance.rs` | FC-297 | Bind source references, schema editions and uncertainty; no authentication or trust decision. | Unverified source cannot be marked authoritative. |
| economic_events:EE-07 | `src/economic_events/effects/references.rs` | FC-295 | Reference intended economic effects without generating postings; Accounting determines recognition and ledger owns atomic effects. | Delivery acknowledgement cannot prove durable financial commitment. |
| market_data:B6-MARKET_DATA-06 | `src/market_data/curves/observations.rs` | FC-364 | Represent dated curve knots and tenor conventions; Financial Math owns interpolation and discount arithmetic. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-09 | `src/market_data/datasets/portability.rs` | FC-366 | Versioned portable observation envelopes with canonical encoding, source identifiers and integrity references; Reference Data and Integrations own acquisition and distribution. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-08 | `src/market_data/exchange_rates/authority.rs` | FC-367 | Distinguish external market observations from Banking-approved exchange-rate evidence; Currency owns conversion. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-01 | `src/market_data/observations/identity.rs` | FC-370 | Immutable observation identity binds instrument or commodity, venue, quote kind, source and edition; distinguish bid, ask, trade, indicative and fixing. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-02 | `src/market_data/observations/time.rs` | FC-372 | Record observation, publication and acquisition times separately with Calendar semantics; as-of selection uses only information available at the declared cutoff. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-05 | `src/market_data/quality/eligibility.rs` | FC-373 | Represent freshness, gaps, conflicts, source quality and indicative status; supplied selection policy is versioned, never invented. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-03 | `src/market_data/quotes/normalisation.rs` | FC-376 | Exact decimal quote, currency pair orientation, unit, lot and price basis; retain original representation and conversion evidence. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-07 | `src/market_data/selection/evidence.rs` | FC-377 | Pure deterministic selection from supplied snapshots with explicit ordering, tie policy and provenance; no network access. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-04 | `src/market_data/series/revisions.rs` | FC-380 | Append revisions and cancellation evidence with stable lineage; preserve original observations and immutable dataset edition references. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-05 | `src/valuation/approaches/cost.rs` | FC-381 | Generic replacement-cost and disposal-cost arithmetic with supplied evidence; Costing and Assets own business inputs. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-04 | `src/valuation/approaches/income.rs` | FC-382 | Delegate discounting and cash-flow arithmetic to Financial Math; specify terminal value, timing and scenario assumptions. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-03 | `src/valuation/approaches/market.rs` | FC-383 | Generic comparable-price and adjustment contracts; preserve source and adjustment evidence, no universal comparability assumptions. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-11 | `src/valuation/history/reproduction.rs` | FC-386 | Pin all inputs, method and algorithm versions, precision and reference editions; preserve old results and issue new revisions. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-02 | `src/valuation/inputs/evidence.rs` | FC-387 | Bind measurement subject, date, currency, unit, observations, assumptions and source editions. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-07 | `src/valuation/measurement/hierarchy.rs` | FC-389 | Represent observable and unobservable input evidence and measurement hierarchy; Accounting owns applicable standards classification and recognition. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-08 | `src/valuation/measurement/recoverable.rs` | FC-391 | Generic evidenced value-in-use and fair-value-less-disposal-cost results; Accounting owns impairment decisions and Group Accounting allocation. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-01 | `src/valuation/methods/registry.rs` | FC-393 | Versioned method identifiers, applicability, required inputs and model ownership; no dynamic unreviewed formula execution. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-06 | `src/valuation/pricing/options.rs` | FC-396 | Canonical reusable pricing interface with model assumptions and Greeks units; Statistics owns distributions and Financial Math owns discounting; specialist model relocation requires approval. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-10 | `src/valuation/results/quantisation.rs` | FC-398 | Return currency-tagged estimate, numerical bounds, method and evidence references; explicit quantisation only under supplied policy. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-09 | `src/valuation/uncertainty/sensitivity.rs` | FC-400 | Separate numerical enclosure, market uncertainty and model sensitivity; delegate generic statistics and derivative algorithms. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |

### Resolution of previously unmatched families

- CF-10: `foundation/errors` maps to FC-046–052 and the errors module entry point; retain distinct typed arithmetic, compatibility, conversion, representation, resource, temporal and validation failures. A failed conversion must not become zero.
- B5-FINANCIAL_MATH-07: retired `numerical/transcendentals` maps to FC-023 under Common root, with FC-018 error bounds and FC-022 solvers where applicable. Financial Mathematics consumes the implementation; log(0) must fail, exp(0) must equal one.


### Collective integration control review anchors

These are selected candidate review anchors, not exhaustive semantic proof. Original control text is preserved verbatim below.

- B2-01: Common root owns exact numerical operations and typed errors. Currency, Units and Calendar consume these primitives; no reverse specialist dependency in the root primitive layer. Semantic prerequisites do not approve Cargo edges.
  - Candidate review anchors: FC-001, FC-046.

- B2-02: Currency identity and settlement quantum are distinct from Money precision; ledger validates declared currency evidence and journal interchange, Banking approves rates and Accounting determines recognition.
  - Candidate review anchors: FC-024, FC-041, FC-164.

- B2-03: Units supplies dimensional compatibility and conversion evidence; Commodities supplies reference identity, Catalogue commercial products and Inventory stock facts. No implicit conversion of quantity to money.
  - Candidate review anchors: FC-172, FC-169.

- B2-04: Calendar supplies versioned dates and day-count fractions; Runtime supplies clocks and scheduling; Accounting owns periods; ledger binds temporal evidence. Financial Mathematics and Actuarial consume declared conventions, never duplicate them.
  - Candidate review anchors: FC-186, FC-188.

- B2-05: Market Data owns observation semantics, not approved rates; Valuation consumes versioned currency, quantity and date evidence. No network fetch inside pure calculation.
  - Candidate review anchors: FC-160, FC-364.

- B2-06: Internationalisation formats values without changing canonical identity or precision. Jurisdiction and Standards supply versioned reference evidence, not executable accounting policy.
  - Candidate review anchors: FC-247, FC-249.

- B2-07: Preserve historical bytes, reject malformed new input, distinguish unknown evidence from zero. All migrations require consumer equivalence and independent verification.
  - Candidate review anchors: FC-092, FC-047.

- B2-08: No new ledger amendment identified by these proposed contracts. Existing six-decimal interchange and ADR packaging constraints remain controlling. No source execution or physical module approval.
  - Candidate review anchors: FC-041, FC-410.

- B3-01: All four reference components use stable typed identities and immutable edition references. Common root owns generic identifiers, intervals, exact numbers and digest primitives; no duplicate primitive types.
  - Candidate review anchors: FC-053, FC-058, FC-084.

- B3-02: Reference Data acquires, distributes and caches datasets; Common defines their semantic validation. Authenticity and trust decisions remain with authorized external owners. Offline missing or stale evidence is explicit, never fabricated.
  - Candidate review anchors: FC-203, FC-410.

- B3-03: Jurisdiction describes authority and adoption evidence; Standards describes framework editions; Taxation, Compliance and Accounting decide applicability and recognition. No statutory defaults or executable policy engine in Common.
  - Candidate review anchors: FC-193, FC-223.

- B3-04: Classification maps reference concepts; Accounting owns account classification and chart decisions. A crosswalk is evidence, not an authorization to reclassify committed entries.
  - Candidate review anchors: FC-218, FC-210.

- B3-05: Internationalisation is a presentation and explicit input-parsing boundary; canonical serialization and ledger commitment are locale-independent. Currency and Calendar retain semantic authority.
  - Candidate review anchors: FC-247, FC-092.

- B3-06: Reference editions may be superseded, never destructively rewritten. Effective time and recorded time remain distinct. Historical lookup requires the originally bound edition or explicit unavailable evidence.
  - Candidate review anchors: FC-206, FC-226.

- B3-07: Semantic prerequisites do not approve Cargo dependencies. Root primitives cannot depend on specialist modules; shared reference contracts must not create mutual imports.
  - Candidate review anchors: FC-156, FC-410.

- B3-08: All tests below are proposed acceptance obligations, not executed results. No ledger amendment is proposed; XO-48, XO-50, XO-51, XO-59 boundaries must be checked against the retained ledger register. Original specialist documents remain missing; no replacement approval.
  - Candidate review anchors: FC-410, FC-452.

- B4-01: Commodity identity, instrument identity, agreement revision and occurrence identity are distinct typed references. Common root owns generic identity primitives; no duplicate Money or Quantity representation.
  - Candidate review anchors: FC-053, FC-166.

- B4-02: Commodities owns grades and reference specifications; Catalogue owns commercial products, Inventory owns stock, Logistics owns delivery execution and Costing owns cost assignment.
  - Candidate review anchors: FC-164, FC-177.

- B4-03: Financial Instruments owns typed instrument terms; Contracts owns generic agreement terms. Instrument-specific terms reference agreement revisions without duplicating generic obligations or introducing reciprocal dependencies.
  - Candidate review anchors: FC-157, FC-443.

- B4-04: Domain Contracts owns lifecycle and enforceability workflows; Investment owns holdings; Accounting owns classification, recognition and measurement policy. Common structural validation is not a business approval.
  - Candidate review anchors: FC-479, FC-443.

- B4-05: Economic Events represents occurrences, not transport messages or journal entries. Platform Events owns delivery; Application orchestrates; ledger-core owns operation equivalence and commitment evidence.
  - Candidate review anchors: FC-476, FC-054.

- B4-06: Market Data observations and Valuation results reference immutable terms, grade, currency, quantity and calendar editions. No network acquisition, pricing engine or implicit currency conversion in these four components.
  - Candidate review anchors: FC-464, FC-467.

- B4-07: Preserve exact decimals and rational quantities, distinguish unknown from zero, retain historical evidence and explicit uncertainty. Six-decimal journal interchange remains a separate existing boundary.
  - Candidate review anchors: FC-001, FC-018.

- B4-08: Proposed module families and semantic prerequisites are not approved Cargo edges or physical files. No ledger amendment is identified by this batch; original specialist recovery, indirect master screening and executable qualification remain pending.
  - Candidate review anchors: FC-410, FC-415.

- **MC-25 — Single numerical owner:** Common root owns generic arithmetic and transcendental algorithms; specialists delegate. No competing decimal type.
  - Candidate review anchors: FC-001, FC-023.

- **MC-26 — Approximation evidence:** Every approximate result records method/version, input digest, precision, enclosure or justified error estimate, and convergence status. Estimates are not certified bounds.
  - Candidate review anchors: FC-018, FC-020.

- **MC-27 — Resource and failure:** Caller supplies resource budget; deterministic work accounting; exhausted budget returns incomplete outcome, never success or zero.
  - Candidate review anchors: FC-050, FC-415.

- **MC-28 — Monetary boundary:** Quantise only under explicit policy; preserve currency and residual; existing six-decimal journal interchange remains until approved amendment.
  - Candidate review anchors: FC-016, FC-038, FC-041.

- **MC-29 — Model ownership:** Common owns reusable primitives; Calculations owns approved specialist measurement; domains own facts and decisions; Accounting recognition; ledger-core commitment.
  - Candidate review anchors: FC-470, FC-467.

- **MC-30 — Historical reproducibility:** Pin data, assumptions, calendar, method and precision versions; no implicit current time or network; historical evidence remains immutable.
  - Candidate review anchors: FC-473, FC-464.

- **MC-31 — Independent tests:** Use exact rational reference cases, independently derived bounds, metamorphic properties and adversarial cases; no float oracle for authoritative results.
  - Candidate review anchors: FC-410, FC-413.

- **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.
  - Candidate review anchors: FC-156, FC-470.

- **MC-33 — Observation versus approval:** Market Data records evidence; Banking approves posting rates; Currency converts. Reject market quote substituted for approval.
  - Candidate review anchors: FC-160, FC-464.

- **MC-34 — Historical knowledge:** Separate effective and knowledge times; pin editions. Replay must exclude later revisions.
  - Candidate review anchors: FC-206, FC-464.

- **MC-35 — Single mathematical engine:** Valuation delegates generic numerical, probability and discount algorithms; no duplicate production pricing model pending ownership approval.
  - Candidate review anchors: FC-023, FC-470, FC-482.

- **MC-36 — Measurement versus recognition:** Valuation returns evidence, Accounting selects recognition and ledger-core validates committed effects. No direct journal writer.
  - Candidate review anchors: FC-467, FC-476.

- **MC-37 — Precision and uncertainty:** No floats; distinguish numerical enclosure from model uncertainty; explicit quantisation with refusal on unresolved rounding.
  - Candidate review anchors: FC-018, FC-016.

- **MC-38 — Offline evidence:** Pure selection and measurement consume supplied snapshots; Integrations and Reference Data own transport; missing evidence is typed failure.
  - Candidate review anchors: FC-464, FC-415.

- **MC-39 — Resource and determinism:** Explicit budgets and stable ordering; exhaustion cannot produce certified result; no hardcoded business capacity.
  - Candidate review anchors: FC-050, FC-415.

- **MC-40 — Qualification:** Independent vectors, historical replay and consumer migration required; no implied Cargo package approval or D4 claim.
  - Candidate review anchors: FC-410, FC-047.


## Batch 29 — Public interface qualification

FC-001–041 have individual proposed visibility and construction/operation boundaries in `assurance/PUBLIC-INTERFACE-CONTRACT.md`. 446 candidates remain. PI-01–08 control exports, validation, exactness, failures, ownership, historical compatibility and release evidence. This is an additional assurance document, not a change to the 487 implementation candidate inventory. Actual symbols and consumers remain unverified.


## Batch 30 — Foundational interface qualification

FC-042–110 receive individual exposure and semantic interface boundaries in `assurance/PUBLIC-INTERFACE-CONTRACT.md`. Cumulative 110/487; 377 pending. No inventory change or new standalone document. Existing source signatures and original specialist designs remain unverified.


## Batch 31 — Module hierarchy interface qualification

FC-111 through FC-156 receive individual exposure, boundary, input, output, failure and acceptance dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 33 internal namespace candidates, 12 compatibility facades and one reviewed root facade. Cumulative interface coverage 156/487; 331 remain. The 487 candidate inventory is unchanged. Source signatures and actual exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 32 — Universal monetary and temporal interface qualification

FC-157 through FC-192 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 11 Currency, 11 Units and 14 Calendar candidates. Cumulative coverage 192/487; 295 remain. 2 compatibility-only facade, 17 internal namespace, 17 reviewed public facade candidate. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 33 — Universal reference interface qualification

FC-193 through FC-252 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 15 each for Jurisdiction, Classification, Standards and Internationalisation candidates. Cumulative coverage 252/487; 235 remain. 27 reviewed public facade candidate, 31 internal namespace, 2 compatibility-only facade. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 34 — Economic and financial interface qualification

FC-253 through FC-308 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 15 Commodities, 12 Contracts, 14 Financial Instruments and 15 Economic Events candidates. Cumulative coverage 308/487; 179 remain. 26 internal namespace, 29 reviewed public facade candidate, 1 compatibility-only facade. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 35 — Mathematical and actuarial interface qualification

FC-309 through FC-362 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 17 Financial Mathematics, 20 Statistics and 17 Actuarial candidates. Cumulative coverage 362/487; 125 remain. 28 internal namespace, 26 reviewed public facade candidate. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 36 — Market Data and Valuation interface qualification

FC-363 through FC-400 receive individual interface dispositions in `assurance/PUBLIC-INTERFACE-CONTRACT.md`: 18 Market Data and 20 Valuation candidates. Cumulative coverage 400/487; 87 remain. 18 internal namespace, 20 reviewed public facade candidate. Actual Rust signatures and exports remain unverified. Original specialist designs remain unavailable; replacement approval remains blocked.


## Batch 38 — Source reconciliation

Batch 38: SRC-001–010 corrective contracts in assurance/SOURCE-RECONCILIATION.md govern exact allocation, checked division, wire input, numeric compatibility and FX ownership. Pending caller verification and approval.

## Batch 39 — source ownership and migration

Nine additional module observations SRC-011–019 recorded in Common assurance/SOURCE-RECONCILIATION.md. Preserve legacy APIs until consumer inventory and replacement tests are complete. No authoritative replay, document transport parsing, clock acquisition or identifier minting in pure Common target. Proposed interface coverage unchanged; no D4 promotion.


## Batch 41 - ADR reconciliation

See assurance/ADR-RECONCILIATION.md under Common for proposed successor policy boundaries and acceptance gates. ADR-012 remains accepted and unchanged; preserve legacy behavior until formal approval. ADR-013 and MONEY.md constraints remain mandatory. No D4 promotion.


## Batch 42 — boundary reconciliation
See `common/rust/crates/common/assurance/LEDGER-BOUNDARY-RECONCILIATION.md` for pinned source evidence, exact monetary ingress, scale enforcement, commitment ownership and qualification gates. Proposed only; no implementation certification.


## Batch 43 - Common-only specialist reconciliation

Currency, Units and Calendar original designs located at pinned baseline; opening sections reconciled in `assurance/SPECIALIST-ORIGINAL-RECONCILIATION.md` under Common. Original full requirement recovery pending. Ledger documents unchanged. No D4 promotion.


## Batch 44
See assurance/BASELINE-CONTINUITY.md for verified Batch 26 preservation and proposed collective ownership review. Existing register numbering unchanged.


## Batch 45 - Collective reference and market infrastructure
Three standalone Common specifications added for classification crosswalks, standards adoption and market observation selection. Existing OVL/CO/DA/FC identifiers unchanged. Original specialist opening sections inspected at a8b5ac33941a5a008718c45c6771f0d78de503d3. No source changes, executable verification or D4 promotion.

## Batch 46 — collective mathematical interfaces

Four supplemental contracts cover valuation reproducibility, financial solvers and curves, statistical estimation and replay, and actuarial contingent projections. Original specialist design openings inspected at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Existing OVL/CO/DA/FC registers preserved without renumbering. Full specialist comparison and executable qualification remain pending.

## Batch 47 — contractual and economic foundations
Three supplemental contracts cover obligation lifecycle, occurrence evidence and instrument terms/settlement. Pinned original design openings inspected; full comparison pending. Existing registers unchanged. No source modification or D4 promotion.


## Batch 48 — international interoperability
Five supplemental specifications cover denomination history, authority claims, temporal replay, conversion evidence and presentation isolation. Pinned specialist opening sections inspected; full comparison and exact finding mapping pending. No source changes or D4 promotion.


## Batch 49 — interface register continuity correction
All 487 unique FC headings and paths match between COMMON-DESIGN.md and assurance/PUBLIC-INTERFACE-CONTRACT.md. The historical 400/487 figure is superseded as a coverage metric; this is structural design coverage, not executable qualification. See assurance/SUPPORTING-INTERFACE-QUALIFICATION.md. No source changes or D4 promotion.


## Batch 50 - workspace dependency qualification
See Common assurance/WORKSPACE-DEPENDENCY-QUALIFICATION.md for WD-01 through WD-06, pinned manifest and public interface evidence, migration sequence and acceptance gates. Resolved Cargo graph and consumer qualification remain pending. Original registers unchanged; no source changes or D4 promotion.


## Batch 51 — Consumer dependency evidence

Five direct Common consumer manifests verified at pinned commit. See `assurance/CONSUMER-DEPENDENCY-EVIDENCE.md` for CE-01–CE-05 and migration gates. Symbol inventory, resolved graph, executable qualification and exact finding links remain open. Original registers unchanged.


## Batch 52 — Monetary consumer qualification

See `common/rust/crates/common/assurance/MONETARY-CONSUMER-QUALIFICATION.md` for MC-01–MC-06, pinned source evidence, proposed OVL anchors and release gates. Existing registers retained; call-site inventory and executable qualification pending.


## Batch 53 — Foundational integrity

See assurance/FOUNDATIONAL-INTEGRITY-QUALIFICATION.md for FI-01–FI-08 and pinned source evidence. Existing registers preserved; executable qualification and exact finding mapping pending.


## Batch 54 — Financial semantics reconciliation

See `common/rust/crates/common/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md` for pinned source evidence and FS-01–10. Strict monetary and party validation, deterministic indexed aggregation and explicit movement policy are required; preserve Ledger Core ownership. Existing registers remain unchanged; exact mappings and executable qualification pending.


## Batch 55 - Failure and resilience qualification

FR-01 through FR-10 define typed failures, checked arithmetic, numerical qualification, resource budgets, concurrency, cancellation, offline reference integrity, failure propagation, recovery isolation and scalability evidence. See `common/rust/crates/common/assurance/FAILURE-RESILIENCE-QUALIFICATION.md` (archive-relative). These are proposed supplementary contracts; original register IDs and dispositions remain unchanged. Exact OVL mappings and executable evidence remain pending. No fresh source retrieval or readiness promotion in this batch.


## Batch 56 — Security and trust qualification

ST-01–ST-10 are specified in `assurance/SECURITY-TRUST-QUALIFICATION.md` under Common. They supplement existing contracts without renumbering. Common validates values and consumes verified evidence; platform security owns trust roots and secrets, Runtime owns admission, Ledger Core owns authoritative replay. Consumer migration requires negative tests, historical parity and independent verification. Exact OVL mapping and executable evidence remain pending; no D4 promotion.


## Batch 57 — Testing and verification

TV-01–TV-12 in `common/rust/crates/common/assurance/TESTING-VERIFICATION-QUALIFICATION.md` extend PC-01–09 with concrete source-linked acceptance cases, evidence and ownership. Existing registers and historical fixtures remain controlling. No executable results or exact OVL/FC mapping are asserted.


## Batch 58: Implementation sequencing

See Common assurance/IMPLEMENTATION-SEQUENCING-QUALIFICATION.md for W00-W10, prerequisite gates, consumer compatibility and rollback. Commodities is included in W04. Wave ordering is proposed; resolved dependency graph, exact FC/OVL wave mapping and executable qualification remain pending. No source or Ledger Core design changes.


## Batch 59 - provisional file-wave index

See `assurance/FILE-WAVE-TRACEABILITY.md` under Common for all 487 candidate paths and 300 original findings. Path-family scheduling is provisional; exact OVL-to-FC links and resolved symbol dependencies remain open. No readiness promotion.


## Batch 60 — Explicit dependency reconciliation

195 unique path matches; 9 declared roots; 283 unresolved anchors; 0 cycles in matched subgraph; 93 candidates reachable from declared roots. See assurance/FILE-DEPENDENCY-RECONCILIATION.md for all 487 candidate rows, provisional planning layers and unresolved gates. No source or Cargo graph qualification performed.


## Batch 61 — Composite prerequisite reconciliation
See `COMPOSITE-PREREQUISITE-RECONCILIATION.md` under Common assurance. Of 283 unresolved anchors, 96 fully matched, 52 partially matched, 135 open. All matches remain provisional; broad semantic anchors require owner review. No source or D4 qualification performed.


## Batch 62 — Semantic prerequisite ownership
All 187 incomplete contracts classified in `SEMANTIC-PREREQUISITE-OWNERSHIP.md`: {'provider candidate': 135, 'owner review': 67, 'external boundary': 1, 'design evidence': 58, 'verification artifact candidate': 51}. Provider candidates require symbol-level review; non-import evidence is excluded from compile graph. Batch 61 graph and readiness status remain provisional.


## Batch 63 — canonical interface and ownership reconciliation

See `assurance/CANONICAL-INTERFACE-BINDING.md` (135 individual proposed bindings) and `assurance/EXPLICIT-OWNERSHIP-DECISIONS.md` (67 individual dispositions). Fresh pinned source inspection confirms legacy Money and hash exports, not target exports. No dependency graph promotion; exact signatures, feature configuration and consumer compilation remain pending. Signed allocation residual termination is a priority regression case.


## Batch 64 — Rust interface and allocation qualification
See assurance/RUST-PUBLIC-INTERFACE-QUALIFICATION.md and assurance/EXACT-ALLOCATION-CORRECTION.md under Common. All 135 PB bindings reviewed; exact exports remain pending. OR-005 proposes a shared integer apportionment kernel, subject to approval and path reconciliation. Allocation nontermination is production-blocking. No new compile edges or D4 promotion; existing source evidence reused.


## Batch 65 — collective numerical qualification
NC-01–12 in `assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md` extend existing exact numerical and monetary contracts with checked division, precision propagation, resource admission, specialist ownership and independent acceptance vectors. Existing Money remains canonical; legacy zero and float fallbacks require explicit migration. No implementation or D4 evidence; no new dependency edges.


## Batch 66 — Temporal and historical qualification

TC-01–12 establish shared effective/knowledge time semantics, pinned reference editions and deterministic replay. Common remains pure; ledger recording and reporting stay with their owners.


## Batch 67 — Reference lifecycle reconciliation

Shared reference lifecycle follows RD-01–12; specialist payloads remain authoritative, no competing catalogue engine.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


## Batch 68 — Interoperability
IC-01–12 qualify canonical representation across all specialist foundations; preserve existing encoding authority and historical bytes. See `assurance/INTEROPERABILITY-QUALIFICATION.md` (relative to Common root).


## Batch 69 scalability reconciliation

SP-01–12 qualify computational scalability without fixed business limits. All specialist workloads use the shared resource contracts; no competing scheduler or ledger replay.


## Batch 70 — concurrency reconciliation

CD-01–12 govern deterministic concurrent computation; immutable snapshots and captured time are mandatory for replay. Runtime and Storage retain execution and publication ownership.

See `assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` for acceptance and evidence.


## Batch 71 — Operational diagnostics
Common returns typed diagnostic evidence; platform owns telemetry and persistence. OD-01–12 extend existing contracts without adding file candidates. See `OBSERVABILITY-DIAGNOSTICS-QUALIFICATION.md`.


## Batch 72 policy qualification
CP-01–12 require immutable resolved policies; mathematical invariants cannot be overridden. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.


## Batch 73 dependency governance

DG-01–12 govern admission; avoid facade-to-specialist-to-facade cycles. See `assurance/DEPENDENCY-GOVERNANCE-QUALIFICATION.md` relative to Common root.


## Batch 74 — build and release qualification

BR-01–12 govern admission of each specialist package; retain facade compatibility and portable invariants. See assurance/BUILD-RELEASE-QUALIFICATION.md.


## Batch 75 — Migration qualification

Require MR-01–12 before legacy retirement; retain Money identity and separate typed party projection from journal replay. See `assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` relative to Common root.


## Batch 76 closure review
Register integrity verified: 300 OVL, 20 CO, 36 DA, 487 FC; all FC path pairs match interface register. Closure remains pending. See `assurance/ARCHITECTURAL-CLOSURE-GAP-REASSESSMENT.md` under Common.


## Batch 77 — Currency closure review
Seven existing currency-linked findings OVL-052/057/066/107/122/129/200 have proposed dispositions in `assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original heading inventory and static catalogue source reviewed; full clause comparison, FC binding and executable evidence pending. No register status or package allocation changed.


## Batch 78 — Units closure

Units closure review preserves typed quantities, exact conversions, affine distinctions, contextual evidence, historical definitions and external domain ownership. See assurance/UNITS-ORIGINAL-CLOSURE-REVIEW.md.


## Batch 79 — Calendar closure

Calendar closure preserves exact instants, validated civil dates, recurrence evidence and runtime/Accounting separation. See assurance/CALENDAR-ORIGINAL-CLOSURE-REVIEW.md.


## Batch 80 — Jurisdiction closure review

See `assurance/JURISDICTION-ORIGINAL-CLOSURE-REVIEW.md` under Common. OVL-054, OVL-107 and OVL-154 have proposed dispositions, not closure. Fresh taxation rates source confirms default percentages, first-match selection, implicit active flag and string date comparisons. Jurisdiction supplies versioned scoped claims; Taxation and Accounting retain rule and recognition authority. 18 candidate contracts remain unbound individually; no new edges or package admission. Four of sixteen specialist initial reviews recorded; D4 unverified.


## Batch 81 — Standards closure review

See Common `assurance/STANDARDS-ORIGINAL-CLOSURE-REVIEW.md`. OVL-074, OVL-149, OVL-154 and OVL-187 receive proposed review dispositions, not closure. Fresh Accounting excerpts confirm embedded catalogue and replacement of previous assessment records; distinguish reference identity, implementation evidence and compliance. 18 candidate FCs remain individually unbound. Five of sixteen initial specialist reviews recorded. No new edges or D4 promotion.


## Batch 82 — Classification closure review

See `common/rust/crates/common/assurance/CLASSIFICATION-ORIGINAL-CLOSURE-REVIEW.md`. OVL-054, 081, 107, 193 and 197 have proposed dispositions and negative acceptance vectors; no formal closure or new dependency edges. Fresh original design opening sections inspected at pinned commit; consumer source confirmation and full clause comparison remain pending.


## Batch 83 — Commodities closure review

OVL-055 and OVL-107 reassessed; XO-47 retained. Commodity grade, quantity basis, quote basis and historical evidence are distinct from operational inventory and ledger commitment. See `assurance/COMMODITIES-ORIGINAL-CLOSURE-REVIEW.md` under Common for source evidence, acceptance vectors and unresolved gates. Initial specialist review 7/16; no formal closure or new dependencies.


## Batch 84 — Internationalisation closure supplement

See `common/rust/crates/common/assurance/INTERNATIONALISATION-ORIGINAL-CLOSURE-REVIEW.md`. OVL-057, OVL-107 and XO-59 retained; explicit locale and edition, exact parsing, presentation-only rounding, immutable canonical bytes and platform distribution separation. Original opening reviewed at pinned commit; full clauses, consumer inspection, FC bindings and executable evidence pending. No package or dependency approval. Initial specialist reviews 8/16; D4 unverified.


## Batch 85 — Financial Instruments initial closure review

See `common/rust/crates/common/assurance/FINANCIAL-INSTRUMENTS-ORIGINAL-CLOSURE-REVIEW.md`. Fresh original design evidence at pinned commit; XO-45 and OVL-058/149/151 retained. Exact terms, immutable revisions, explicit fixing and settlement evidence; no holdings, recognition, pricing or ledger execution in this foundation. Twelve proposed qualification contracts; no executable evidence, new FC or dependency edges. Initial specialist reviews: 9/16. Full original clause comparison and consumer verification pending.


## Batch 86 — Contracts original closure review

Fresh original design opening reviewed at pinned commit; blob 295e61934bf3f6b7f895f89fda4acac56a06d970. OVL-033 / XO-57 remain open. Common owns pure typed terms and revision evaluation; domain owns lifecycle and persistence. Economic Events supplies occurrence evidence, Accounting recognition, Ledger Core existing evidence binding. Twelve proposed acceptance vectors and migration gates are recorded in common/rust/crates/common/assurance/CONTRACTS-ORIGINAL-CLOSURE-REVIEW.md. No new FC or edges, no executable qualification. Initial specialist reviews 10/16; next Economic Events.


## Batch 87 — Economic Events initial closure review

See `assurance/ECONOMIC-EVENTS-ORIGINAL-CLOSURE-REVIEW.md` under Common. Fresh original design blob 20cd9052b778ea455d540bd00769872ce47399e0; opening 14,000 characters reviewed. EE-01–07 candidate bindings retained; twelve proposed acceptance vectors; distinguish occurrence, transport, recognition and commitment. No new FC or dependency edges, no register status changes, no executable qualification. Initial specialist reviews 11/16; next Market Data.


## Batch 88 — Market Data initial closure review

See `assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original blob bae53cddb130fea9e866167b79fc828ba6ac73ac; opening 15,000 characters reviewed. CO-18 / DA-33 and six OVL anchors retained; twelve proposed acceptance vectors; separate observation selection from accounting policy and transport. No new FC or edges, no executable qualification. Initial specialist reviews 12/16; next Valuation.


## Batch 89 — Valuation initial closure review

See `common/rust/crates/common/assurance/VALUATION-ORIGINAL-CLOSURE-REVIEW.md` (archive-root path). Existing FC-381–400 selected anchors and FC-467–469 retained; 23 candidate bindings pending. Measurement composition belongs to Valuation; generic mathematics, statistics, actuarial models, observations and accounting recognition remain separate. Twelve proposed acceptance vectors, no execution. Fresh original opening review only; consumer source and full clauses pending. No register status or dependency edge changed. Initial specialist reviews: 13 of 16. D4 unverified.


## Batch 90 — Financial Mathematics
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/FINANCIAL-MATHEMATICS-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and FMQ-01–12 proposed acceptance vectors. 14 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 91 — Statistics
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/STATISTICS-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and STQ-01–12 proposed acceptance vectors. 15 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 92 — Actuarial
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/ACTUARIAL-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and AQ-01–12 proposed acceptance vectors. 16 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.


## Batch 93 collective verification
All sixteen initial reviews present; 487 FC path pairs match. Literal specialist references cover 28 distinct OVL and 25 distinct FC identifiers, not semantic closure. See assurance/COLLECTIVE-COMMON-VERIFICATION.md for per-review counts and remaining gates. No readiness promotion or new edges.


## Batch 94 ownership audit
Sixteen specialist ownership dispositions proposed; fresh normal.rs evidence separates probability, option valuation and payload decoding. See assurance/CROSS-SPECIALIST-OWNERSHIP-AUDIT.md. Package placement, consumer inventory and executable qualification remain pending. No readiness promotion.


## Batch 95 — Canonical type reconciliation
See `assurance/CANONICAL-TYPE-RECONCILIATION.md` under Common: sixteen proposed semantic ownership pairs, fresh Money source evidence, checked construction and decoding, dimensionless rates, evidence identity and compatibility gates. Existing FC paths and statuses unchanged; concrete exports and package placement pending.


## Batch 96 — Individual prerequisite evidence audit

See `assurance/INDIVIDUAL-PREREQUISITE-EVIDENCE-AUDIT.md`: 187 incomplete contracts, 312 individual anchors, canonical consumer/provider path checks and evidence gates. FC-156 remains open against pinned root exports. No dependency or readiness promotion.


## Batch 97 — Dependency graph qualification
Reconstructed 573 provisional edges across 487 canonical contracts; 0 nodes remain after topological elimination. See Common assurance `DEPENDENCY-GRAPH-QUALIFICATION.md` for edge register and admission rules. Fresh workspace manifest confirms only root Common membership. No actual Cargo graph or executable verification; 187 incomplete contracts unchanged.


## Batch 98 - Consumer migration evidence
Fresh pinned Treasury FX exports, Ledger Core manifest and Wire manifest reviewed. See assurance/COLLECTIVE-CONSUMER-MIGRATION-REVIEW.md for consumer-specific migration gates and acceptance cases. Preserve canonical type identity and historical ledger bytes; no source changes, executable verification or prerequisite promotion.


## Batch 99 — Consolidated directory architecture
See `assurance/CONSOLIDATED-DIRECTORY-ARCHITECTURE.md` for all 487 matching logical paths, 400 source contracts, 0 candidate module assembly gaps and explicit package allocation gates. No path renumbering, new dependency admission or readiness promotion.


## Batch 100 - Common readiness reassessment
See `assurance/COMMON-D4-READINESS-REASSESSMENT.md` for sixteen specialist admission gates and ordered blockers. All 487 ID/path pairs retained; 187 incomplete contracts unchanged. D4 not demonstrated. No source changes or executable tests.


## Batch 101 numerical prerequisite refinement

See `assurance/NUMERICAL-PREREQUISITE-CLOSURE.md` under Common for 32 individual numerical anchor dispositions, concrete candidate providers, source evidence and counterexamples. No executable closure or dependency admission; FC-320 and FC-334 require additional algorithm ownership decisions. Existing statuses retained.


## Batch 102 monetary closure

See Common `assurance/MONETARY-ARITHMETIC-ALLOCATION-CLOSURE.md` for FC-024–041 refinements and 13776 independent Python reference allocation cases. Rust implementation remains unverified; no contract promotion or dependency admission.


## Batch 103 — Identity and evidence
29 existing file contracts received targeted dispositions in `assurance/CANONICAL-IDENTITY-EVIDENCE-CLOSURE.md`. No new FC identifiers or admitted edges; 187 incomplete contracts retain status. Reference streaming comparisons passed 36/36; Rust qualification pending.


## Batch 104 — Temporal and reference closure
22 existing FC contracts refined in `assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md` (Common root). Strict date/instant separation, explicit clock failure and immutable as-known reference selection required. 148800 Python calendar reference comparisons passed; no Rust conformance or readiness promotion. No new admitted edges.


## Batch 105 — Currency and dimensional semantics

See `common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md`. FC-157–178 individually refined; exact conversion, edition identity, explicit quantum, contextual evidence and shared allocation required. Reference algebra checks passed; no Rust conformance or status promotion.


## Batch 106 — Financial mathematical interfaces

FC-310–325 refined in `assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md` (Common-relative). 136 exact rational reference checks passed; no Rust tests. Explicit signed cash flows, zero-rate handling, multiple-root search coverage and typed failure required. No dependency or readiness promotion.


## Batch 107 — statistical and actuarial refinement
See `assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md` for 18 individual contract dispositions, source evidence and 194 reference checks. Preserve distinct probability and monetary types, stable tail interfaces, immutable assumption editions and explicit incomplete results. No Rust tests, new dependency edges or D4 promotion. Baseline 300 findings, 487 contracts, 573 provisional edges and 187 incomplete contracts retained.


## Batch 108 reconciliation

## Boundary and processing contract
Contracts define obligations; Instruments define financial terms and payoff semantics; Economic Events describe actual occurrences. Application orchestration obtains authoritative identity and evidence, selects immutable revisions as of explicit cutoffs, validates typed facts, and submits recognition candidates to Accounting. Accounting selects policy and prepares instructions; Ledger Core alone commits. Storage enforces durable uniqueness; Security validates authority; Platform Events transports messages. No Common event bus, posting engine, ownership register or persistent lifecycle service. A replay of identical occurrence content is not a second economic event; changed content under same identity is a conflict, not an overwrite. Corrections reference prior occurrence and preserve history. Unknown conditions cannot be treated as false or satisfied. Resource exhaustion yields typed incomplete outcome, never a successful partial posting.


See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md` for the 21 individual contract dispositions and 5150 arithmetic reference checks. No status promotion.


## Batch 109 — Market Data and Valuation

Design-only. Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3; complete common/src/fx.rs blob dfbb3fe43bbfae3bdb6e67eb42d1edc1b658b18 freshly inspected. Rate fields from/to/rate/day/source lack recorded time and immutable revision identity. Constructor normalizes strings but does not validate rates. dated checks syntax only. in_force chooses max effective day, ties depend on order; latest has no freshness policy. gap fixes 5% and two decimals, checks zero not negative. Rates::for_item embeds accounting policy. Translated::balances subtracts its own computed residual, so cannot independently validate completeness. Preserve exact Money arithmetic and signed differences. Historical-cost versus fair-value translation policy belongs to Accounting; no universal official-rate rule.


See `common/rust/crates/common/assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md` for individual dispositions and 948 reference checks. No status promotion.

| FC-367 | `src/market_data/exchange_rates/authority.rs` | Require explicit source eligibility and authority policy; source labels alone do not prove authority. |
| FC-370 | `src/market_data/observations/identity.rs` | Bind observation identity to immutable content and namespace; changed content under same revision conflicts. |
| FC-372 | `src/market_data/observations/time.rs` | Require valid effective and recorded instants and explicit cutoff. |
| FC-373 | `src/market_data/quality/eligibility.rs` | Return stale, unavailable, invalid or eligible distinctly; never default to parity. |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Normalize quote direction and unit using exact rational arithmetic; reject incompatible denominations. |
| FC-377 | `src/market_data/selection/evidence.rs` | Return selected revision, rejected candidates and policy edition; equal-ranked conflicting values are ambiguous. |
| FC-380 | `src/market_data/series/revisions.rs` | Append revisions; preserve prior observations and replay cutoff. |
| FC-381 | `src/valuation/approaches/cost.rs` | Require evidenced replacement cost and depreciation assumptions; no default zero. |
| FC-382 | `src/valuation/approaches/income.rs` | Use Financial Mathematics discounting and signed cash flows; missing assumptions unavailable. |
| FC-383 | `src/valuation/approaches/market.rs` | Require comparable instrument, unit, market and date evidence. |
| FC-386 | `src/valuation/history/reproduction.rs` | Replay pinned inputs, model and precision editions; missing edition unavailable. |
| FC-387 | `src/valuation/inputs/evidence.rs` | Bind every material input to observation or explicit assumption evidence. |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Expose input observability and method evidence; Accounting decides applicable hierarchy policy. |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Compute recoverable amount only under supplied measurement policy; missing inputs not zero. |
| FC-393 | `src/valuation/methods/registry.rs` | Version method identity and supported input domains; unknown method rejected. |
| FC-396 | `src/valuation/pricing/options.rs` | Validate option domains; delegate distributions to Statistics; handle expiry and zero volatility explicitly. |
| FC-398 | `src/valuation/results/quantisation.rs` | Use shared quantisation and residual contract; preserve unrounded result. |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Report sensitivity method, perturbation units, uncertainty and numerical enclosure. |


## Batch 110 collective assessment

Archive-based assessment of Batch 109; no fresh repository fetch or Rust execution. Earlier pinned source evidence remains historical. All 487 canonical heading/path pairs agree between master and public interface register. The 196 reported activities correspond to 160 distinct registered contracts; 36 contracts recur. Of 187 incomplete prerequisite contracts, 77 received a targeted disposition and 110 did not. A disposition is not closure; all 187 retain their previous status. The 573 provisional edges are not promoted.

See `assurance/COLLECTIVE-ARCHITECTURAL-CLOSURE-ASSESSMENT.md` for the complete 487-row coverage matrix and remaining gates. No status promotion.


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

## Batch 112 — Classification and crosswalk interface closure

Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.

### Individual contract refinements

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-208 | `src/classification/codes/mod.rs` | Expose typed code validation only; no implicit integer coercion. |
| FC-209 | `src/classification/codes/validation.rs` | Validate scheme edition and lexical code; preserve leading zeros and case policy. |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Validate directed acyclic broader/narrower edges; allow multiple parents; return cycle witness and bounded traversal failure. |
| FC-211 | `src/classification/concepts/mod.rs` | Expose concept identity and graph queries without domain consequences. |
| FC-212 | `src/classification/extensions/mod.rs` | Expose extension contracts without modifying published schemes. |
| FC-213 | `src/classification/extensions/namespaces.rs` | Require namespace authority and collision checks; extensions cannot impersonate official editions. |
| FC-214 | `src/classification/history/mod.rs` | Expose immutable edition history and explicit historical lookup. |
| FC-215 | `src/classification/history/retirement.rs` | Retirement preserves old identity; successor relations may be many-to-many and never silently rewrite history. |
| FC-216 | `src/classification/labels/localisation.rs` | Resolve labels by explicit locale edition; missing label is not missing concept; delegate linguistic fallback. |
| FC-217 | `src/classification/labels/mod.rs` | Expose label references, not canonical identity derived from display text. |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Return directional typed exact/broader/narrower/related mappings with provenance; one-to-many remains ambiguous absent approved allocation policy. |
| FC-219 | `src/classification/mappings/mod.rs` | Expose mapping validation and lookup; no automatic transitive equivalence. |
| FC-220 | `src/classification/mod.rs` | Publish stable facade; no accounting, tax or security policy. |
| FC-221 | `src/classification/schemes/identity.rs` | Identity comprises namespace, scheme, edition and lexical code; same code across editions is not automatically equivalent. |
| FC-222 | `src/classification/schemes/mod.rs` | Expose scheme metadata and validation; no persistence or remote acquisition. |

### Crosswalk and failure contract

Mappings bind immutable source and target editions, direction, relation, evidence revision and validity. A split into two targets is not a monetary allocation. No inferred inverse or transitive exactness without explicit evidence. Distinguish missing, retired, ambiguous, invalid, unauthorized and resource-incomplete results. Historical selection uses effective time and recorded cutoff; offline missing editions remain unavailable. Security verifies authority; Storage persists snapshots; Internationalisation owns linguistic presentation; domains own consequences; Ledger Core commits records.

### Acceptance and reference verification

Executed 64 exhaustive directed graphs on three vertices: Kahn elimination compared with exhaustive topological permutation existence, all passed. This is a Python reference check, not Rust conformance. Pending vectors: leading-zero preservation; edition collision; diamond hierarchy; cycle witness; one-to-many mapping; missing translation; retired code historical replay; unauthorized extension; cutoff exclusion; bounded traversal failure. No new dependency edges or status promotions. All 187 incomplete contracts remain incomplete pending evidence.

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

## Batch 114 — Commodities and contextual measurement interface closure

Fresh evidence: `rust/crates/common/commodities/COMMODITIES-DESIGN.md`, blob `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters. Original design reports historical inventory Purchase/Sale f64 quantities and prices without independent commodity, grade or unit fields, at historical commit `f54657152668fa897240979147a642a45b78ade8`. No fresh inventory implementation inspection. Preserve inventory ownership and use typed references.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-253 | `src/commodities/delivery/mod.rs` | Expose delivery reference types only; no logistics execution. |
| FC-254 | `src/commodities/delivery/reference.rs` | Bind location, delivery window, specification and terms revision; distinguish location from jurisdiction. |
| FC-255 | `src/commodities/grades/mod.rs` | Expose grade and specification references without fixed grade enumeration. |
| FC-256 | `src/commodities/grades/specifications.rs` | Validate typed property constraints, measurement basis and inclusive/exclusive boundaries; missing required property is unknown. |
| FC-257 | `src/commodities/history/mapping.rs` | Map historical specifications directionally with evidence; never infer equivalence from labels. |
| FC-258 | `src/commodities/history/mod.rs` | Expose immutable revision and mapping contracts. |
| FC-259 | `src/commodities/identity/mod.rs` | Expose namespaced commodity identity independent of grade, lot and instrument. |
| FC-260 | `src/commodities/identity/registry.rs` | Validate registry identity collisions and immutable revisions; no storage ownership. |
| FC-261 | `src/commodities/mod.rs` | Facade exposes reference semantics, not holdings, prices or valuation. |
| FC-262 | `src/commodities/pricing/mod.rs` | Expose quotation compatibility contracts, not market acquisition. |
| FC-263 | `src/commodities/pricing/reference.rs` | Bind quote reference to grade, delivery basis, currency and denominator unit; reject incompatible references. |
| FC-264 | `src/commodities/quality/evidence.rs` | Bind assay evidence to lot, sample, method, uncertainty and recorded cutoff; distinguish missing from failed quality. |
| FC-265 | `src/commodities/quality/mod.rs` | Expose quality evidence and assessment types; no laboratory execution. |
| FC-266 | `src/commodities/quantity/basis.rs` | Define wet/dry and purity bases with typed contextual evidence; delegate arithmetic to Units/numerical foundation. |
| FC-267 | `src/commodities/quantity/mod.rs` | Expose quantity basis contracts without duplicating Units conversions. |

### Contextual measurement contract

Commodity identity is distinct from lot identity, grade, specification revision, quantity, quote and valuation. For wet-basis moisture fraction w in [0,1], dry mass = wet mass × (1-w). Inverse requires w < 1; dry-basis moisture is a different ratio and must not be substituted. Purity requires a specified denominator and assay method. For 1000 kg wet at 12% wet-basis moisture, dry mass is 880 kg; at 10% target moisture, equivalent wet mass is 880/0.9 kg assuming unchanged dry matter. This is a measurement equivalence, not an inventory movement or commercial settlement. No assumed density, moisture, purity or grade. Preserve uncertainty, sample representativeness, time and source; uncertain grade boundary returns indeterminate. Quote compatibility requires commodity/specification, unit, currency, delivery basis, location and time; conversion requires qualified evidence. Classification owns generic taxonomy; Units owns quantity arithmetic; Market Data owns observations; Valuation owns measurement models; Inventory owns holdings; Accounting owns recognition; Ledger Core commits records. No new dependency edges.

### Verification and pending acceptance

Executed 2,020 exact Fraction reference cases: 101 nonnegative integer wet masses (0–100), 20 moisture fractions (0–95% in steps of 5%). Each verifies conservation and inverse recovery. All passed; not Rust tests, assay validation or commercial equivalence verification. Pending acceptance: reject invalid fractions, inverse at 100%, missing basis, incompatible dimensions, conflicting grades, uncertain boundary, stale assay, missing historical specification, unsupported quote basis, unauthorized update, resource exhaustion. Preserve all 187 incomplete prerequisite statuses. FC-449–451 remain registered specification/vector/test anchors, not executed production tests.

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


## Batch 116 — Generic numerical ownership

Differentiation request binds function/model revision, ordered variables, domain, derivative order, method, precision, step policy and budget. Return value or enclosure, error estimate qualification and evaluation count. Exact symbolic/automatic differentiation where supported; finite differences are approximations, not proof. Reject undefined or nonsmooth points unless a separately typed directional/subgradient contract is requested. Gradient length n; Jacobian m by n; Hessian n by n with symmetry only under appropriate smoothness. Never infer a zero derivative from failed evaluation.

Matrix request binds shape, scalar representation, layout, precision and units supplied by consumer. Checked shape products and allocation; zero-sized shapes explicitly specified. Solve Ax=b with rank, residual, conditioning evidence and method version; distinguish inconsistent, underdetermined, singular, ill-conditioned and exhausted. Do not form inverse by default. LU with pivoting for general square systems, QR for least squares, SVD/rank-revealing methods for rank deficiency, Cholesky only for verified positive definite matrices. Deterministic tie rules and reduction order; no silent regularisation. Regression owns model assumptions and inference, not generic decomposition.

Optimisation request binds objective, feasible domain, constraints, starting point, tolerance and budget. Return feasible candidate with residual and termination reason; distinguish local convergence, global certificate, infeasible, unbounded, invalid and budget exhausted. No claim of global optimality from local stationarity. Preserve exact money at domain boundaries; approximations require explicit quantisation and uncertainty.

## Existing contract refinements
- FC-004 `src/numeric/decimal/arithmetic.rs`: Checked scalar arithmetic; no matrix-specific duplicate arithmetic.
- FC-008 `src/numeric/fractions/rational.rs`: Exact rational reference arithmetic; not mandatory production matrix scalar.
- FC-011 `src/numeric/precision/context.rs`: Precision context includes derivative step and conditioning policy references.
- FC-018 `src/numeric/approximation/error_bounds.rs`: Error bounds distinguish certified enclosure from heuristic estimate.
- FC-019 `src/numeric/approximation/finite.rs`: Reject nonfinite intermediate results explicitly.
- FC-020 `src/numeric/approximation/tolerance.rs`: Separate residual, step, feasibility and conditioning tolerances.
- FC-022 `src/numeric/approximation/solvers.rs`: Scalar root solving remains distinct from linear systems and optimisation.
- FC-320 `src/financial_math/sensitivity/derivatives.rs`: Financial derivative semantics consume proposed generic derivative mechanism; provider unresolved.
- FC-334 `src/statistics/estimation/regression.rs`: Regression consumes proposed matrix mechanisms; inference and model diagnostics remain Statistics-owned.


See assurance/GENERIC-NUMERICAL-OWNERSHIP-QUALIFICATION.md for evidence, proposed unregistered paths and reference checks. No status promotion or new edges.


## Batch 117 — Remaining prerequisite reconciliation

Reviewed all 187 incomplete consumers and 312 anchors; 97 consumers had no targeted review in Batches 101–116. See assurance/REMAINING-PREREQUISITE-RECONCILIATION.md for individual qualification gates. No status promotion or new edges.


## Batch 118 — Dependency graph reassessment

Reconstructed 573 provisional edges across 487 nodes; matched Batch 97 exactly. Two cycle checks passed for baseline only. See assurance/CANONICAL-DEPENDENCY-GRAPH-REASSESSMENT.md for individual screening and candidate cycle risks. No new edges or status promotion.


## Batch 119 — Consumer migration qualification

See `assurance/COLLECTIVE-CONSUMER-MIGRATION-QUALIFICATION.md` relative to Common root. Nine evidence-labelled consumer cohorts; fresh document_money source confirms lossy numeric rate decoding and malformed-as-absent behaviour. Require exact lexeme, qualified currency pair, historical schema, read-only shadow comparison, explicit cutover and rollback without rewriting commitments. 604 reference assertions passed; no Rust or consumer cutover qualification. Existing registers and Ledger Core unchanged.


## Batch 120 — Readiness decision

See `assurance/COMMON-ARCHITECTURAL-READINESS-DECISION.md` for 487 individual dispositions and seven open admission gates. Review cycle complete; D4 not demonstrated. 187 incomplete contracts, 312 anchors, 573 provisional edges, 14 proposed paths and zero of nine consumer cohorts qualified for cutover. No source change or status promotion.


## Batch 121 — Package allocation proposal

See `assurance/CANONICAL-PACKAGE-ALLOCATION.md` for all 487 path allocations and fourteen unregistered numerical proposals. Retain one vimbai_common package with internal modules pending explicit approval; no new Cargo dependencies, canonical IDs or edges. G1 remains open.

## Batch 122 — Exact Money correctness qualification

Fresh source: `rust/crates/common/src/money.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`, opening 23,000 characters including all arithmetic implementations and most tests. Preserve BigDecimal-backed Money and exact string serialization. Existing tests were read, not run.

### Concrete counterexamples

- Weighted allocation of 2 minor units across three equal weights: each share 2/3 rounds to 1; sum 3, leftover -1. The loop adds 1 to a part and subtracts 1 from leftover, moving away from zero indefinitely. Do not execute this unbounded loop. Negative 1 across three equal weights similarly starts with leftover -1.
- All-zero weights: 3 minor units across two recipients yields rounded base 2, spare -1; the bounded loop increments both parts, yielding 3+3=6 instead of 3. Negative weights are silently clamped and empty weights return empty even for nonzero amount.
- `over` and `ratio_pct` return zero on zero denominator; `Div` directly delegates to BigDecimal with no local guard. Exact dependency failure behaviour not tested. `over` rounds to 34 decimal places, not 34 significant digits; upstream division precision must also be qualified.
- `from_json` and `amount_of` use `as_f64().unwrap_or(0.0)`; null and missing become zero. Deserialize takes a different numeric path; exact lexical preservation depends on parser configuration. Preserve strict strings, isolate legacy input, do not silently reinterpret persisted records.
- `round` clamps negative scale to zero; `pow10` loops by scale; exponent and precision resource limits require explicit caller budgets, checked arithmetic and typed failure. Arbitrary precision is not infinite memory.

### Proposed checked allocation contract

Quantise once under explicit currency quantum and rounding policy, return quantisation residual separately. Convert target to integer quantum count. Reject negative weights, duplicate recipient IDs, empty nonzero allocation and all-zero weights unless an explicit equal-weight policy is selected. Use absolute target, exact rational quotas, integer floors, and distribute the bounded remainder by descending fractional remainder with stable recipient identity tie-break. Restore sign. Zero-weight recipients receive zero. Complexity O(n log n) comparisons, O(n) storage, subject to operand size and budget. No loop proportional to monetary magnitude. Require exact sum, sign symmetry, quota error less than one quantum and deterministic ordering. Reference test uses positional keys only; stable-ID permutation and resource failures remain pending.

### Interface and failure semantics

Checked arithmetic returns typed errors for invalid scale, undefined operation, budget exhaustion and incompatible currency context. Nonterminating division returns exact rational or explicitly rounded result with residual/enclosure; no implicit 34-place policy. Currency owns denomination, numerical foundation owns generic arithmetic, Money owns amount semantics, Wire owns lexical decoding, Accounting owns recognition, Ledger Core owns commitment. Preserve historical encoding and migrate call sites before retiring unchecked operators. No new edges or status promotions.

### Registered Money contract scope

| ID | Path | Qualification |
|---|---|---|
| FC-024 | `src/monetary/representation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-031 | `src/monetary/arithmetic/division.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-032 | `src/monetary/conversion/exact.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-035 | `src/monetary/allocation/proportional.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-036 | `src/monetary/allocation/weighted.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-037 | `src/monetary/allocation/remainder.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-039 | `src/monetary/validation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-041 | `src/monetary/validation/scale.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |

Executed 13776 exact Fraction allocation cases (1–4 recipients, weights 0–3 excluding all-zero, targets −20…20), four invariant assertions per case plus internal remainder bound. All passed. This is a synthetic reference algorithm, not a Rust test or proof of arbitrary resource behaviour. All 187 incomplete contracts retain status.

## Batch 123 — Lossless Wire representation qualification

Fresh complete source: `rust/crates/common/src/document_money.rs`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`. Numeric exchange rates pass through as_f64 and to_string; unsupported types and empty strings become absent. Null and missing are also absent. Positive-rate validation exists and must be preserved. Currency normalization is trim/uppercase, not identity validation. This is a Common boundary helper, not a fresh inspection of Wire itself. Batch 122 money.rs evidence remains applicable.

### Normative proposal

Wire owns schema-specific decoding and canonical external bytes; Common owns reusable decimal/integer/text primitives and Money semantics. Preserve exact numeric lexemes before generic JSON conversion, or require decimal strings on new authoritative schemas. Reject malformed types, duplicate object keys, nonfinite tokens and unsupported schema editions. Distinguish missing, null, invalid and explicit zero; optional null policy must be schema-defined. Preserve six-place boundary where explicitly required, never silently truncate higher precision: reject or explicitly quantise under approved policy with residual evidence. Rate precision is independently specified. Preserve original committed bytes and schema edition; canonicalization of new records must not rewrite historical commitments. Canonical decimal rules must define sign, zero, exponent, trailing zeros and scale semantics; numeric equality does not imply byte equality. Require explicit field ordering, UTF-8 and normalization policy, framing and version binding. Never normalize identifiers merely because presentation text can be normalized. Unknown fields must follow edition-specific reject/preserve rules. Bound input bytes, nesting, exponent and coefficient work through caller budgets before expansion; return typed failure without partial authoritative result. Offline replay uses original schema and reference editions. No reverse dependency from Common to Wire or Ledger Core. No new graph edges or status promotion.

### Acceptance gates

Exact large integer and fractional input; tiny and huge exponents under qualified budgets; negative zero policy; malformed and absent fields distinct; duplicate keys rejected before map collapse; unknown edition rejected; stable canonical bytes across targets; historical commitment unchanged; interrupted decoding no partial posting; resource exhaustion typed; compatibility adapters preserve original evidence. Actual Rust parser features, Wire call sites, canonical byte vectors and offline migration remain unverified.

| Contract | Registered path | Required qualification |
|---|---|---|
| FC-005 | `src/numeric/decimal/canonical.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-032 | `src/monetary/conversion/exact.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-092 | `src/encoding/canonical/decimal.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-093 | `src/encoding/canonical/integer.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-094 | `src/encoding/canonical/ordering.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-095 | `src/encoding/canonical/text.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-096 | `src/encoding/structured/extraction.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-097 | `src/encoding/structured/presence.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-098 | `src/encoding/structured/validation.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-117 | `src/encoding/canonical/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-118 | `src/encoding/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-119 | `src/encoding/structured/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-431 | `tests/encoding/cases.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |

Executed 1210 Python Decimal/JSON assertions: 201 signed values × three scales × two decoding routes, plus four large/exponent lexemes. All passed. This is a restricted reference model, not Rust or canonical byte conformance.

## Batch 124 — Individual interface signatures: numerical and monetary core

Scope: FC-001–041 only. Source evidence reused from Batch 122 money.rs and Batch 123 document_money.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. No fresh repository fetch or Rust compilation. All signatures below are proposed except the existing Money::parse signature. Names are not verified exports. Preserve root Money identity; SignedAmount must be an alias or validated view, not another arithmetic engine. BigInt is a provisional integer abstraction, not an approved dependency. Ratio and Percentage must specify units and conversion exactly. WorkBudget is caller-owned, monotonically consumed, and must cover coefficient sizes, allocation and intermediate work; no partial authoritative result on exhaustion. Borrowed inputs do not escape calls; outputs own their data. Error enums must distinguish invalid input, zero denominator, currency mismatch, unsupported policy, inexactness and resource exhaustion. No implicit f64 monetary conversion. Comparison may require budget qualification for large scales; the proposed compare_money signature must be revisited if its implementation cannot bound work. Quantized results carry residual and policy identity. DivisionEvidence must distinguish exact rational from explicitly rounded output. Allocation uses stable unique recipient identities and exact integer quotas, no residual loop proportional to amount. Existing unbudgeted Money::parse is compatibility only; strict callers use parse_money_exact. No new edges admitted; all existing prerequisite statuses retained.

| Contract | Canonical path | Proposed signature |
|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | `Decimal::from_parts(coefficient: BigInt, scale: Scale, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-002 | `src/numeric/decimal/parsing.rs` | `parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-003 | `src/numeric/decimal/comparison.rs` | `compare_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Ordering, NumericError>` |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | `add_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-005 | `src/numeric/decimal/canonical.rs` | `canonical_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, NumericError>` |
| FC-006 | `src/numeric/integer/checked.rs` | `checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, NumericError>` |
| FC-007 | `src/numeric/integer/conversion.rs` | `to_i64(value: &BigInt) -> Result<i64, NumericError>` |
| FC-008 | `src/numeric/fractions/rational.rs` | `Rational::new(numerator: BigInt, denominator: BigInt, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-009 | `src/numeric/fractions/ratio.rs` | `Ratio::new(value: Rational) -> Ratio` |
| FC-010 | `src/numeric/fractions/percentage.rs` | `Percentage::from_ratio(value: &Ratio, budget: &mut WorkBudget) -> Result<Percentage, NumericError>` |
| FC-011 | `src/numeric/precision/context.rs` | `PrecisionContext::validate(&self) -> Result<(), NumericError>` |
| FC-012 | `src/numeric/precision/exactness.rs` | `Exactness::is_exact(&self) -> bool` |
| FC-013 | `src/numeric/precision/representability.rs` | `is_representable(value: &Rational, scale: Scale, budget: &mut WorkBudget) -> Result<bool, NumericError>` |
| FC-014 | `src/numeric/precision/scale.rs` | `Scale::try_from_i64(value: i64) -> Result<Scale, NumericError>` |
| FC-015 | `src/numeric/rounding/modes.rs` | `RoundingMode::validate_for(&self, policy: &QuantizationPolicy) -> Result<(), NumericError>` |
| FC-016 | `src/numeric/rounding/quantization.rs` | `quantize(value: &Rational, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Decimal>, NumericError>` |
| FC-017 | `src/numeric/rounding/residual.rs` | `residual(original: &Rational, rounded: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | `Enclosure::new(lower: Decimal, upper: Decimal) -> Result<Enclosure, NumericError>` |
| FC-019 | `src/numeric/approximation/finite.rs` | `Finite::try_from_f64(value: f64) -> Result<Finite, NumericError>` |
| FC-020 | `src/numeric/approximation/tolerance.rs` | `Tolerance::validate(&self) -> Result<(), NumericError>` |
| FC-021 | `src/numeric/approximation/interpolation.rs` | `interpolate(points: &[Point], x: &Decimal, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-022 | `src/numeric/approximation/solvers.rs` | `solve_root<F: ScalarFunction>(f: &F, bracket: &Interval, policy: &SolverPolicy, budget: &mut WorkBudget) -> Result<RootEvidence, NumericError>` |
| FC-023 | `src/numeric/approximation/transcendental.rs` | `evaluate_transcendental(op: TranscendentalOp, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-024 | `src/monetary/representation/amount.rs` | `Money::parse(text: &str) -> Result<Money, MoneyError>` |
| FC-025 | `src/monetary/representation/currency_amount.rs` | `CurrencyAmount::new(amount: Money, currency: CurrencyId) -> CurrencyAmount` |
| FC-026 | `src/monetary/representation/signed_amount.rs` | `SignedAmount::new(amount: Money) -> SignedAmount` |
| FC-027 | `src/monetary/arithmetic/addition.rs` | `add_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | `subtract_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | `compare_money(a: &CurrencyAmount, b: &CurrencyAmount) -> Result<Ordering, MoneyError>` |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | `multiply_money(a: &Money, factor: &Decimal, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-031 | `src/monetary/arithmetic/division.rs` | `divide_checked(a: &Money, b: &Money, policy: &DivisionPolicy, budget: &mut WorkBudget) -> Result<DivisionEvidence, MoneyError>` |
| FC-032 | `src/monetary/conversion/exact.rs` | `parse_money_exact(text: &str, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | `detect_loss(original: &Decimal, converted: &Decimal, budget: &mut WorkBudget) -> Result<LossEvidence, MoneyError>` |
| FC-034 | `src/monetary/conversion/quantized.rs` | `quantize_money(value: &Money, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, MoneyError>` |
| FC-035 | `src/monetary/allocation/proportional.rs` | `allocate_proportional(total: &Money, recipients: &[RecipientId], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-036 | `src/monetary/allocation/weighted.rs` | `allocate_checked(total: &Money, shares: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-037 | `src/monetary/allocation/remainder.rs` | `rank_remainders(shares: &[ExactQuota], budget: &mut WorkBudget) -> Result<Vec<RecipientId>, AllocationError>` |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | `reconcile_allocation(target: &Money, result: &AllocationResult, budget: &mut WorkBudget) -> Result<(), AllocationError>` |
| FC-039 | `src/monetary/validation/amount.rs` | `validate_amount(value: &Money, policy: &AmountPolicy) -> Result<(), MoneyError>` |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | `require_same_currency(a: &CurrencyId, b: &CurrencyId) -> Result<(), MoneyError>` |
| FC-041 | `src/monetary/validation/scale.rs` | `validate_scale(value: &Money, policy: &ScalePolicy) -> Result<(), MoneyError>` |

Acceptance: compile each signature against the actual provider and consumer, verify type identity and visibility, check all supported feature/target combinations, exercise typed failures and resource budgets, verify historical canonical bytes unchanged. Remaining FC-042–487 require subsequent signature review; no claim of full interface closure.

## Batch 125 — Foundational interface signature reconciliation

Scope FC-042–103 (62 paths); FC-104–156 compatibility and assembly deferred, specialist reference data FC-157 onward deferred. Archive-based review using prior ids.rs, clock.rs, dates.rs, hash.rs and money.rs evidence; no fresh source fetch. All names are proposed, not compiled exports. Generic type declarations and error conversion bindings remain to be specified. No new edges or status promotions.

| Contract | Canonical path | Proposed interface |
|---|---|---|
| FC-042 | `src/foundation/types.rs` | `validate_type_identity(value: &TypeDescriptor, expected: &TypeDescriptor) -> Result<(), CompatibilityError>` |
| FC-043 | `src/foundation/semantics.rs` | `validate_semantics(actual: &SemanticEdition, required: &SemanticEdition) -> Result<(), CompatibilityError>` |
| FC-044 | `src/foundation/invariants.rs` | `check_invariant(value: &InvariantEvidence) -> Result<(), ValidationError>` |
| FC-045 | `src/foundation/capabilities.rs` | `require_capability(set: &CapabilitySet, required: &CapabilityId) -> Result<(), CompatibilityError>` |
| FC-046 | `src/errors/arithmetic.rs` | `ArithmeticError enum: ZeroDenominator, Unrepresentable, BudgetExceeded` |
| FC-047 | `src/errors/compatibility.rs` | `CompatibilityError enum: IncompatibleEdition, CurrencyMismatch, UnsupportedCapability` |
| FC-048 | `src/errors/conversion.rs` | `ConversionError enum: Inexact, InvalidSource, Unrepresentable` |
| FC-049 | `src/errors/representation.rs` | `RepresentationError enum: Malformed, UnsupportedEncoding, NonCanonical` |
| FC-050 | `src/errors/resource.rs` | `ResourceError enum: BudgetExceeded, AllocationFailed, Cancelled` |
| FC-051 | `src/errors/temporal.rs` | `TemporalError enum: InvalidDate, InvalidOffset, OutOfRange, Ambiguous` |
| FC-052 | `src/errors/validation.rs` | `ValidationError enum: Missing, Malformed, Conflict, OutOfRange` |
| FC-053 | `src/primitives/identifiers/representation.rs` | `Identifier::from_parts(namespace: NamespaceId, local: LocalId) -> Result<Identifier, ValidationError>` |
| FC-054 | `src/primitives/identifiers/namespace.rs` | `NamespaceId::parse(text: &str, budget: &mut WorkBudget) -> Result<NamespaceId, ValidationError>` |
| FC-055 | `src/primitives/identifiers/parsing.rs` | `parse_identifier(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Identifier, ValidationError>` |
| FC-056 | `src/primitives/identifiers/validation.rs` | `validate_identifier(id: &Identifier, policy: &IdentifierPolicy) -> Result<(), ValidationError>` |
| FC-057 | `src/primitives/identifiers/generation.rs` | `generate_identifier(source: &mut impl IdentifierSource, namespace: &NamespaceId, budget: &mut WorkBudget) -> Result<Identifier, ResourceError>` |
| FC-058 | `src/primitives/versions/representation.rs` | `VersionId::parse(text: &str, budget: &mut WorkBudget) -> Result<VersionId, ValidationError>` |
| FC-059 | `src/primitives/versions/comparison.rs` | `compare_versions(a: &VersionId, b: &VersionId, policy: &VersionPolicy) -> Result<Ordering, CompatibilityError>` |
| FC-060 | `src/primitives/versions/progression.rs` | `next_version(current: &VersionId, policy: &VersionPolicy) -> Result<VersionId, ValidationError>` |
| FC-061 | `src/primitives/sequences/representation.rs` | `Sequence::new(value: u64) -> Sequence` |
| FC-062 | `src/primitives/sequences/progression.rs` | `Sequence::next(self) -> Result<Sequence, SequenceError>` |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | `SequenceError enum: Exhausted` |
| FC-064 | `src/primitives/ranges/bounds.rs` | `Bounds::new(lower: Bound<T>, upper: Bound<T>) -> Result<Bounds<T>, ValidationError> where T: Ord` |
| FC-065 | `src/primitives/ranges/intervals.rs` | `Interval::new(start: T, end: T) -> Result<Interval<T>, ValidationError> where T: Ord` |
| FC-066 | `src/primitives/values/comparison.rs` | `compare_values(a: &TypedValue, b: &TypedValue, budget: &mut WorkBudget) -> Result<Ordering, CompatibilityError>` |
| FC-067 | `src/primitives/values/presence.rs` | `Presence<T> enum: Missing, Null, Present(T)` |
| FC-068 | `src/primitives/values/typed_value.rs` | `TypedValue::validate(&self, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-069 | `src/accumulation/sum.rs` | `sum_exact(values: impl Iterator<Item = Money>, budget: &mut WorkBudget) -> Result<Money, ArithmeticError>` |
| FC-070 | `src/accumulation/incremental.rs` | `Accumulator::push(&mut self, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` |
| FC-071 | `src/accumulation/keyed.rs` | `KeyedAccumulator::push(&mut self, key: &Identifier, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` |
| FC-072 | `src/accumulation/merge.rs` | `merge_accumulators(a: &Accumulator, b: &Accumulator, budget: &mut WorkBudget) -> Result<Accumulator, ArithmeticError>` |
| FC-073 | `src/accumulation/ordered.rs` | `accumulate_ordered(items: &[SequencedAmount], budget: &mut WorkBudget) -> Result<Money, ValidationError>` |
| FC-074 | `src/accumulation/signed_movement.rs` | `signed_movement(amount: &Money, direction: MovementDirection) -> Result<Money, ValidationError>` |
| FC-075 | `src/temporal/civil_date.rs` | `CivilDate::new(year: i64, month: u8, day: u8) -> Result<CivilDate, TemporalError>` |
| FC-076 | `src/temporal/instant.rs` | `Instant::from_parts(seconds: i64, nanos: u32) -> Result<Instant, TemporalError>` |
| FC-077 | `src/temporal/duration.rs` | `Duration::from_parts(seconds: i64, nanos: i32) -> Result<Duration, TemporalError>` |
| FC-078 | `src/temporal/offset.rs` | `Offset::from_seconds(seconds: i32) -> Result<Offset, TemporalError>` |
| FC-079 | `src/temporal/interval.rs` | `TemporalInterval::new(start: Instant, end: Instant) -> Result<TemporalInterval, TemporalError>` |
| FC-080 | `src/temporal/parsing.rs` | `parse_instant(text: &str, edition: &TemporalEdition, budget: &mut WorkBudget) -> Result<Instant, TemporalError>` |
| FC-081 | `src/temporal/clocks/contract.rs` | `trait Clock { fn now(&self) -> Result<Instant, TemporalError>; }` |
| FC-082 | `src/temporal/clocks/supplied.rs` | `SuppliedClock::new(instant: Instant) -> SuppliedClock` |
| FC-083 | `src/temporal/clocks/system.rs` | `SystemClock::now(&self) -> Result<Instant, TemporalError>` |
| FC-084 | `src/cryptography/digest/algorithm.rs` | `DigestAlgorithm::resolve(id: &AlgorithmId) -> Result<DigestAlgorithm, CompatibilityError>` |
| FC-085 | `src/cryptography/digest/representation.rs` | `Digest::new(algorithm: DigestAlgorithm, bytes: Vec<u8>) -> Result<Digest, ValidationError>` |
| FC-086 | `src/cryptography/digest/validation.rs` | `validate_digest(value: &Digest) -> Result<(), ValidationError>` |
| FC-087 | `src/cryptography/hashing/sha256.rs` | `sha256(bytes: &[u8], budget: &mut WorkBudget) -> Result<Digest, ResourceError>` |
| FC-088 | `src/cryptography/hashing/streaming.rs` | `trait DigestStream { fn update(&mut self, bytes: &[u8], budget: &mut WorkBudget) -> Result<(), ResourceError>; fn finish(self) -> Result<Digest, ResourceError>; }` |
| FC-089 | `src/cryptography/hashing/verification.rs` | `verify_digest(expected: &Digest, actual: &Digest) -> Result<bool, CompatibilityError>` |
| FC-090 | `src/encoding/binary/base64.rs` | `decode_base64(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | `decode_hex(text: &str, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-092 | `src/encoding/canonical/decimal.rs` | `encode_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` |
| FC-093 | `src/encoding/canonical/integer.rs` | `encode_integer(value: &BigInt, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` |
| FC-094 | `src/encoding/canonical/ordering.rs` | `compare_canonical_keys(a: &str, b: &str, edition: &EncodingEdition) -> Result<Ordering, RepresentationError>` |
| FC-095 | `src/encoding/canonical/text.rs` | `encode_text(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-096 | `src/encoding/structured/extraction.rs` | `extract_field<'a>(object: &'a StructuredValue, key: &str) -> Result<Presence<&'a StructuredValue>, ValidationError>` |
| FC-097 | `src/encoding/structured/presence.rs` | `require_present<T>(value: Presence<T>) -> Result<T, ValidationError>` |
| FC-098 | `src/encoding/structured/validation.rs` | `validate_structure(value: &StructuredValue, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-099 | `src/validation/numeric.rs` | `validate_numeric(value: &Decimal, policy: &NumericPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-100 | `src/validation/presence.rs` | `validate_presence<T>(value: &Presence<T>, policy: &PresencePolicy) -> Result<(), ValidationError>` |
| FC-101 | `src/validation/range.rs` | `validate_range<T: Ord>(value: &T, bounds: &Bounds<T>) -> Result<(), ValidationError>` |
| FC-102 | `src/validation/resource_budget.rs` | `WorkBudget::charge(&mut self, cost: WorkCost) -> Result<(), ResourceError>` |
| FC-103 | `src/validation/text.rs` | `validate_text(text: &str, policy: &TextPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` |

### Qualification rules
Identity generation consumes supplied entropy or authoritative identity source; no claim of uniqueness from local counters. Version comparison requires a declared scheme; sequence exhaustion never wraps. Bounds and intervals explicitly define endpoint inclusion; temporal intervals use half-open semantics and reject reversed endpoints. CivilDate validates month lengths and leap years; instant nanoseconds are normalized and checked; duration and offset policies need explicit ranges. SystemClock is a compatibility adapter, not a scheduling authority; wall clock is not monotonic. Accumulation accepts already qualified currency and movement semantics; no ledger replay or accounting policy. Merge must reject incompatible scopes and duplicate evidence where applicable. Digest equality is not authentication; Security owns signatures and trust. Streaming hashing must use reviewed implementation and reject updates after finalization. Canonical decimal encoding delegates to FC-005, not a second formatter; structured extraction borrows from its input only. Reject duplicate keys before map construction at Wire boundary. Missing/null/present are distinct; malformed is a typed error, not a fourth successful value. WorkBudget charges must be checked before allocation; no fixed business-size limits. Error enums above are illustrative minimum variants; all budgeted functions must preserve resource failure via explicit variants or a shared error wrapper. Generic comparison and validation need budget qualification for unbounded operands. No partial authoritative output on failure.

Acceptance: compile exact signatures and type identities, test exhaustion, malformed input, historical replay, duplicate identities, leap-day boundaries, digest chunk equivalence, and budget failures. No Rust tests executed. Cumulative detailed pass 103/487.

## Batch 126 — Compatibility and module assembly

Fresh complete lib.rs, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 73ad8040a697df04af553b24bb660f5b624d1a4a. Twelve public modules and three root reexports observed. Root py_round/py_round2 are binary float parity helpers; favorable_adverse classifies zero as adverse; with_id overwrites existing id on objects and silently ignores nonobjects; secret_from_environment reads process environment, secret_from selects first nonblank trimmed VIMBAI_JWT_SECRET then JWT_SECRET. Proposed migration: presentation parity adapters only; variance policy belongs to consuming domain; structured stamping requires explicit collision policy; secret resolution belongs to Security/deployment integration, preserving compatibility until callers migrate. No current call sites verified.

| Contract | Canonical path | Proposed assembly or adapter contract |
|---|---|---|
| FC-104 | `src/compatibility/deprecated_exports.rs` | Inventory deprecated exports by exact old path and signature; retain only qualified aliases; attach migration edition and consumer evidence. |
| FC-105 | `src/compatibility/legacy_decimal.rs` | adapt_legacy_decimal(value: f64) -> Result<Lossy<Money>, ConversionError>; never recover claimed original precision. |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | parse_legacy_decimal_text(text: &str, budget: &mut WorkBudget) -> Result<Money, ConversionError>; preserve lexical evidence separately. |
| FC-107 | `src/compatibility/legacy_identifier.rs` | adapt_legacy_identifier(text: &str, namespace: &NamespaceId) -> Result<Identifier, ValidationError>; no uniqueness claim. |
| FC-108 | `src/compatibility/legacy_payload.rs` | extract_legacy_payload(value: &StructuredValue, key: &str) -> Result<Presence<&StructuredValue>, ValidationError>; explicit input lifetime on return. |
| FC-109 | `src/compatibility/legacy_rounding.rs` | legacy_round(value: f64, places: usize) -> f64; preserve only qualified presentation parity; authoritative rounding delegates to FC-016. |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | adapt_legacy_timestamp(value: f64, policy: &TemporalEdition) -> Result<Lossy<Instant>, TemporalError>; reject nonfinite and out-of-range. |
| FC-111 | `src/accumulation/mod.rs` | Declare direct children: incremental, keyed, merge, ordered, signed_movement, sum. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-112 | `src/compatibility/mod.rs` | Declare direct children: deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-113 | `src/cryptography/digest/mod.rs` | Declare direct children: algorithm, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-114 | `src/cryptography/hashing/mod.rs` | Declare direct children: sha256, streaming, verification. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-115 | `src/cryptography/mod.rs` | Declare direct children: digest, hashing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-116 | `src/encoding/binary/mod.rs` | Declare direct children: base64, hexadecimal. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-117 | `src/encoding/canonical/mod.rs` | Declare direct children: decimal, integer, ordering, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-118 | `src/encoding/mod.rs` | Declare direct children: binary, canonical, structured. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-119 | `src/encoding/structured/mod.rs` | Declare direct children: extraction, presence, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-120 | `src/errors/mod.rs` | Declare direct children: arithmetic, compatibility, conversion, representation, resource, temporal, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-121 | `src/foundation/mod.rs` | Declare direct children: capabilities, invariants, semantics, types. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-122 | `src/monetary/allocation/mod.rs` | Declare direct children: proportional, reconciliation, remainder, weighted. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-123 | `src/monetary/arithmetic/mod.rs` | Declare direct children: addition, comparison, division, multiplication, subtraction. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-124 | `src/monetary/conversion/mod.rs` | Declare direct children: exact, loss_detection, quantized. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-125 | `src/monetary/mod.rs` | Declare direct children: allocation, arithmetic, conversion, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-126 | `src/monetary/representation/mod.rs` | Declare direct children: amount, currency_amount, signed_amount. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-127 | `src/monetary/validation/mod.rs` | Declare direct children: amount, currency_compatibility, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-128 | `src/numeric/approximation/mod.rs` | Declare direct children: error_bounds, finite, interpolation, solvers, tolerance, transcendental. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-129 | `src/numeric/decimal/mod.rs` | Declare direct children: arithmetic, canonical, comparison, parsing, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-130 | `src/numeric/fractions/mod.rs` | Declare direct children: percentage, ratio, rational. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-131 | `src/numeric/integer/mod.rs` | Declare direct children: checked, conversion. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-132 | `src/numeric/mod.rs` | Declare direct children: approximation, decimal, fractions, integer, precision, rounding. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-133 | `src/numeric/precision/mod.rs` | Declare direct children: context, exactness, representability, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-134 | `src/numeric/rounding/mod.rs` | Declare direct children: modes, quantization, residual. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-135 | `src/primitives/identifiers/mod.rs` | Declare direct children: generation, namespace, parsing, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-136 | `src/primitives/mod.rs` | Declare direct children: identifiers, ranges, sequences, values, versions. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-137 | `src/primitives/ranges/mod.rs` | Declare direct children: bounds, intervals. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-138 | `src/primitives/sequences/mod.rs` | Declare direct children: exhaustion, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-139 | `src/primitives/values/mod.rs` | Declare direct children: comparison, presence, typed_value. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-140 | `src/primitives/versions/mod.rs` | Declare direct children: comparison, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-141 | `src/temporal/clocks/mod.rs` | Declare direct children: contract, supplied, system. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-142 | `src/temporal/mod.rs` | Declare direct children: civil_date, clocks, duration, instant, interval, offset, parsing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-143 | `src/validation/mod.rs` | Declare direct children: numeric, presence, range, resource_budget, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-144 | `src/clock.rs` | Preserve existing clock exports pending migration; delegate to qualified Clock (FC-081); distinguish clock failure from epoch. |
| FC-145 | `src/currencies.rs` | Preserve currency helpers as adapters to specialist currency registry; unknown code must not silently acquire denomination. |
| FC-146 | `src/iso_currencies.rs` | Retain ISO catalogue compatibility view; provenance and edition owned by Currency; no second registry. |
| FC-147 | `src/dates.rs` | Legacy date functions delegate to validated temporal/calendar primitives; reject impossible dates and invalid offsets. |
| FC-148 | `src/document_money.rs` | Retain document-money adapter; exact lexical decoding and presence semantics; positive rates; no new FX engine. |
| FC-149 | `src/fx.rs` | Legacy FX facade delegates to qualified currency and market-data providers; Accounting owns rate selection policy. |
| FC-150 | `src/hash.rs` | Legacy digest facade delegates to FC-084–089; preserve historical digest bytes; no Ledger Core chain logic. |
| FC-151 | `src/ids.rs` | Retain service_id compatibility export; qualify namespace and entropy before authoritative use; no distributed uniqueness claim. |
| FC-152 | `src/ledger.rs` | Legacy projection only; migrate exact amounts and explicit movement semantics; never authoritative ledger replay. |
| FC-153 | `src/money.rs` | Preserve Money and MoneyError identity at crate root; one implementation; migrate checked division and allocation under qualified contracts. |
| FC-154 | `src/normal.rs` | Route normal distribution functions to Statistics, option pricing to Valuation, payload extraction to encoding; preserve qualified aliases. |
| FC-155 | `src/numbers.rs` | Legacy float presentation only; route exact rounding to FC-016 and locale presentation to Internationalisation. |
| FC-156 | `src/lib.rs` | Keep forbid(unsafe_code), twelve legacy module paths and Money/MoneyError/service_id exports until consumer migration; no new business policy or secret lookup in Common. |

Acceptance: compile old import paths against migration fixtures; check public type identity, no duplicate algorithms, no reverse dependencies, feature combinations, exact historical replay, explicit loss and error propagation. Proposed signatures and assembly are not compiled. No source changes or dependency admissions. Detailed pass 156/487, including assembly contracts rather than artificial function signatures.


## Batch 127 — Reference foundation interfaces

FC-157–207 individually specified in `assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md`: 51 contracts, cumulative detailed pass 207/487. Fresh currency source evidence; remaining evidence inherited. Proposed signatures and assembly boundaries require compilation and dependency qualification; no status promotion.


## Batch 128 — specialist signature pass
FC-208–267: 60 individual proposals (29 functions, 31 assembly), cumulative 267/487. See `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md`. Fresh numbers.rs evidence confirms legacy float and fixed two-place presentation; no authoritative use. All bindings and compilation pending; baseline 573 provisional edges and 187 incomplete contracts unchanged.


## Batch 129 — specialist signatures
FC-268–308: 41 contracts (23 functions, 18 assembly); cumulative 308/487. See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-SIGNATURE-RECONCILIATION.md`. Fresh ledger.rs evidence confirms lossy parsing and silent defaults. No new edges or readiness promotion; type binding and compilation pending.


## Batch 130 — specialist signatures
FC-309–362: 54 contracts (26 functions, 28 assembly); cumulative 362/487. See `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md`. Prior-turn normal.rs evidence confirms tail cancellation risk and unchecked model inputs. No new edges or readiness promotion; type binding and compilation pending.


## Batch 131 — specialist signatures
FC-363–400: 38 contracts (20 functions, 18 assembly); cumulative 400/487. See `common/rust/crates/common/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md`. Fresh fx.rs evidence confirms missing recorded cutoff and order-dependent ties. No new edges or readiness promotion; type binding and compilation pending.


## Batch 132 — supporting artifact qualification
FC-401–487 individually specified in `assurance/SUPPORTING-ARTIFACT-QUALIFICATION.md` (Common-relative). Cumulative detailed design coverage 487/487; no implementation or test execution. Fresh pinned Common manifest confirms three workspace dependencies. All seven readiness gates remain open; 573 provisional edges unchanged.


## Batch 133 — collective structural qualification
Detailed document path matches 487/487; baseline 573 edges, combined hypothetical 708 edges, blocked nodes 0. See assurance/COLLECTIVE-INTERFACE-DEPENDENCY-QUALIFICATION.md. No new edges or readiness promotion; semantic type binding and compilation remain open.


## Batch 134 — Numerical extension proposals

14 proposed paths individually specified in `assurance/NUMERICAL-EXTENSION-CONTRACT-QUALIFICATION.md` (11 function contracts, 3 assembly contracts). No canonical path collisions detected; no new IDs or edges admitted. Optimisation search-driver ownership remains open. Fresh root module evidence; no compilation or test execution. Canonical register remains 487.


## Batch 135 — Type binding inventory

246 extracted declaration rows, 359 distinct uppercase candidate tokens. All 487 canonical paths and 14 proposed paths reviewed by inventory; unparsed rows explicitly pending. See `assurance/COLLECTIVE-AUTHORITATIVE-TYPE-BINDING.md`. No semantic closure or compilation claimed.


## Batch 136 — Shared error propagation

Indexed 27 extracted error-family tokens with their referencing contracts and proposed ownership; see `assurance/SHARED-ERROR-PROPAGATION-QUALIFICATION.md`. Typed causes, explicit mathematical outcomes, resource exhaustion and compatibility mapping required. No semantic admission or compilation.


## Batch 137 — Precision and resource propagation

Indexed 15 candidate tokens from the lexical type inventory; proposed shared precision, enclosure, quantization and budget rules in `assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md`. 18225 Python reference assertions passed; no Rust execution or readiness promotion.


## Batch 138 — Module visibility and exports

See `assurance/MODULE-VISIBILITY-EXPORT-QUALIFICATION.md` for all 487 file-level dispositions and fourteen pending extensions. Fresh root source verified; preserve legacy exports, selective facade reexports, private implementation defaults and validated construction. No compile or readiness promotion.


## Batch 139 — Candidate dependency admission review

All 135 additional pairs individually screened; see `assurance/CANDIDATE-DEPENDENCY-ADMISSION-REVIEW.md`. No admission pending exact symbol binding, semantic evidence and compilation. Baseline 573 edges unchanged.


## Batch 140 — Prerequisite reassessment

All 312 anchors across 187 consumers retained and routed to later candidate evidence and outstanding acceptance gates in `assurance/COLLECTIVE-PREREQUISITE-CLOSURE-REASSESSMENT.md`. Category-level review only; individual semantic closure not established. No status promotion.


## Batch 141 — Consumer compatibility

Fresh Ledger Core manifest confirms direct Common dependency and lib/cdylib targets; actual imports and ABI remain unverified. Nine cohort-specific stop conditions and recovery requirements recorded in `assurance/CONSUMER-COMPATIBILITY-CUTOVER-QUALIFICATION.md`. Zero cutovers admitted. No changes to Ledger Core, canonical register or dependency status.


## Batch 142 — Collective implementation sequencing

See `assurance/COLLECTIVE-IMPLEMENTATION-SEQUENCING.md` for all 487 paths, 9 baseline waves and 28 hypothetical waves, plus 14 conditional extension sequences. No admission or readiness promotion.


## Batch 143 — Collective readiness reassessment

See `assurance/COLLECTIVE-READINESS-REASSESSMENT.md` for seven open gates, sixteen specialist release blockers and 487 individual inherited dispositions. No production readiness or implementation admission promoted. Archive-only review; no fresh source or Rust tests.


## Batch 144 — Fresh Money audit

See `assurance/MONEY-SOURCE-CORRECTIVE-CONTRACTS.md` for 11 corrective contract groups grounded in the complete pinned Money source, including bounded allocation, strict decoding, checked division and resource policy. No Rust tests or source changes; G2 remains open.


## Batch 145 — Signed allocation

See `assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md` for exact quota algorithm, proof, policy, complexity and 13776 executed Python reference cases. Rust and consumer qualification pending; G2 open.


## Batch 146 — Monetary Wire boundary

See `assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md` for fresh document_money.rs evidence, exact decoding, schema-specific quantisation, canonical encoding proposal and 1210 Python reference assertions plus two negative checks. Wire implementation and historical compatibility remain unverified; G2 open.


## Batch 147 — Undefined arithmetic and fallback elimination

Twelve interface groups reconciled in `assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md`; fresh currencies.rs evidence and inherited source findings separated. Strict failure and optional absence contracts, migration and acceptance vectors proposed. No implementation or readiness promotion.


## Batch 148 — Numerical type binding decisions

Sixteen binding groups and sixteen specialist consumption boundaries documented in `assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md`. Fresh root export evidence. Scale proposed at FC-014; Enclosure preferred; Quantity and Probability assembly ownership blockers explicitly retained. No new IDs, edges, implementation or gate closure.


## Batch 149 — Numerical extension admission decisions

Fourteen existing candidate paths conditionally retained; none admitted. Proposed fifteenth candidate `src/numeric/optimisation/search.rs` owns generic search, distinct from FC-022 root solving, FC-322 IRR and FC-334 regression. See `assurance/NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md`. Canonical register remains 487; no new edges or gate closure. Archive-based evidence only.


## Batch 150 — Shared error and resource contracts

Ten canonical anchors refined in `assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md`; proposed single budget owner FC-102, checked reservations and joins, explicit cancellation and typed causes. Python integer model: 1771 conservation cases and 105 refusal predicate checks passed. No Rust or fresh source verification; no gate closure or new edges.


## Batch 151 — Individual numerical prerequisites

Ten original anchors individually refined in `assurance/INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`; proposed leaf providers FC-001, FC-004, FC-008. All remain open; no graph admission. 2020 rational cases, 6060 assertions passed in independent Python reference model. No fresh source or Rust execution.


## Batch 152 — Identity and temporal prerequisites

Ten additional original anchors assessed in `assurance/INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md`. Cumulative 20/312; no closure or edge admission. 148800 Python date validity comparisons passed; no Rust execution or fresh source.


## Batch 153 — Jurisdiction, classification and standards prerequisites

Seven original anchors individually assessed in `assurance/INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`; cumulative 27/312, all open. 1386 synthetic selection comparisons passed. No fresh source, Rust execution or dependency admission.


## Batch 154 — Internationalisation and commodities

12 original anchors assessed in `assurance/INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`; cumulative 39/312. 20200 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 155 — Contracts, instruments and occurrences

13 original anchors assessed in `assurance/INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`; cumulative 52/312. 2646 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 156 — Remaining instrument and occurrence prerequisites

12 original anchors assessed in `assurance/INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`; cumulative 64/312. 5043 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 157 — Financial mathematics prerequisites

12 original anchors assessed in `assurance/INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`; cumulative 76/312. 14432 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 158 — Statistical prerequisites

8 original anchors assessed in `assurance/INDIVIDUAL-STATISTICAL-PREREQUISITES.md`; cumulative 84/312. 9604 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 159 — Actuarial prerequisites

7 original anchors assessed in `assurance/INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`; cumulative 91/312. 4375 exact reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 160 — Market data prerequisites

10 original anchors assessed in `assurance/INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`; cumulative 101/312. 1920 synthetic reference comparisons passed. No fresh source, Rust execution or dependency admission.


## Batch 161 — Valuation prerequisites

21 original anchors assessed in `assurance/INDIVIDUAL-VALUATION-PREREQUISITES.md`; cumulative 122/312. 3528 reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 162 — Numerical assurance prerequisites

10 original anchors assessed in `assurance/INDIVIDUAL-NUMERICAL-ASSURANCE-PREREQUISITES.md`; cumulative 132/312. 34371 reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 163 — Compatibility, encoding and cryptography

19 original anchors assessed in `assurance/INDIVIDUAL-COMPATIBILITY-ENCODING-CRYPTOGRAPHY-PREREQUISITES.md`; cumulative 151/312. Fresh hash.rs evidence; 2056 Python streaming comparisons passed. No Rust execution or dependency admission.


## Batch 164 — Legacy foundational validation

11 original anchors assessed in `assurance/INDIVIDUAL-LEGACY-FOUNDATIONAL-VALIDATION-PREREQUISITES.md`; cumulative 162/312. 27216 fixed-offset reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 165 — Portable conformance

14 original anchors assessed in `assurance/INDIVIDUAL-PORTABLE-CONFORMANCE-PREREQUISITES.md`; cumulative 176/312. 6050 rational reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 166 — Specialist reference conformance

30 original anchors assessed in `assurance/INDIVIDUAL-SPECIALIST-REFERENCE-CONFORMANCE-PREREQUISITES.md`; cumulative 206/312. 1600 Gregorian reference assertions passed. No fresh source, Rust execution or dependency admission.


## Batch 167 — Specialist semantic conformance

36 original anchors assessed in `assurance/INDIVIDUAL-SPECIALIST-SEMANTIC-CONFORMANCE-PREREQUISITES.md`; cumulative 242/312. Archive-based; no fresh source, reference calculation, Rust execution or dependency admission.


## Batch 168 — Quantitative specialist conformance

30 original anchors assessed in `assurance/INDIVIDUAL-QUANTITATIVE-SPECIALIST-CONFORMANCE-PREREQUISITES.md`; cumulative 272/312. Archive-based; no fresh source, reference calculation, Rust execution or dependency admission.


## Batch 169 — Final individual prerequisite assessment

40 previously unmatched original rows assessed in `assurance/INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`. Exact text coverage across individual documents: 312/312; 0 rows occur more than once. Coverage is not semantic closure; all original prerequisites remain open. No fresh source, Rust execution or dependency admission.


## Batch 170 — Collective consistency

See `assurance/COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md` for twelve proposed precedence decisions, implementation entry sequence and evidence record contract. Exact original row coverage 312/312; no closure, dependency admission or source changes. All seven gates remain open.


## Batch 171 — G1 qualification

See `assurance/G1-NUMERICAL-PACKAGE-QUALIFICATION.md`. Fresh pinned Cargo manifest; 15 distinct candidate paths checked against 487 canonical paths. Proposed type and package decisions; G1 remains open. No source changes or dependency admission.


## Batch 172 — G2 qualification

See `assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md`. Fresh pinned money.rs source; ten corrective groups and explicit Rust acceptance requirements. G2 remains open; no Rust execution or source modification.


## Batch 173 — G3 binding routing

See `assurance/G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md`: all 312 original rows linked to unique individual assessment documents; canonical consumer and candidate provider paths checked. All remain open; no actual symbol or dependency admission.


## Batch 174 — G4 specialist qualification

See `assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md`: 16 specialist triplets (48 canonical paths), 96 original prerequisite rows and 48 proposed positive/negative/metamorphic cases. All not run; G4 open. No fresh source inspection or dependency admission.


## Batch 175 — G5 migration qualification

See `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md`. Fresh pinned Common lib.rs confirms twelve public modules, three reexported symbols and seven root functions. Nine inherited consumer cohorts remain unqualified. Preserve Money identity, historical bytes and legacy adapters until approved cutover. No source changes, Rust execution, dependency admission or gate closure.


## Batch 176 — G6 operational assurance

See `common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md`. Ten existing contracts qualified for proposed Rust acceptance; fresh pinned hash.rs confirms full input copying and unchecked bit length. Reuse FC-102 and RFM-01–08. No execution, dependency admission or gate closure.


## Batch 177 — G7 handover
See `common/rust/crates/common/assurance/G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md` for the digest-bound six-gate evidence index, rejection criteria and implementation handover. All seven gates remain open. Independent review and explicit implementation authorisation are outstanding. No source or dependency admission; 487 canonical paths and 312 assessed prerequisites retain prior status.


## Batch 178 — Implementation work-package routing

See `common/rust/crates/common/assurance/FILE-LEVEL-IMPLEMENTATION-WORK-PACKAGES.md`. All 487 canonical identifier/path pairs match the inherited schedule; each work item retains its original acceptance counterexample. Twelve inherited conflict decisions remain proposed; no supersession or approval inferred. Nine baseline waves and 28 hypothetical waves remain provisional. No fresh source or Rust execution; all gates open.


## Batch 179 — Numerical and monetary work-package enrichment

See `common/rust/crates/common/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` for FC-001–041: individual implementation changes, inherited signatures, canonical acceptance and dependency routing. All proposed; no fresh source or Rust execution, no admission or gate closure.


## Batch 180 — Shared foundational work-package enrichment

See `common/rust/crates/common/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` for FC-042–103: individual implementation changes, inherited signatures, canonical acceptance and dependency routing. All proposed; no fresh source or Rust execution, no admission or gate closure.


## Batch 181 — Compatibility and assembly enrichment

See `common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` for FC-104–156: 7 adapters, 33 assembly contracts and 13 legacy/root contracts. Direct children checked against canonical paths. Cumulative 156/487 enriched; no fresh source, Rust execution or admission.


## Batch 182 — Reference foundation enrichment

See `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` for FC-157–207, 51 contracts (25 assembly, 26 functional). Cumulative 207/487 enriched. No fresh source or Rust execution; all admissions pending.


## Batch 183 — Classification, standards, locale and commodities enrichment

See `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` for FC-208–267, 60 contracts (31 assembly, 29 functional). Cumulative 267/487 enriched. No fresh source or Rust execution; all admissions pending.


## Batch 184 — Contracts, financial instruments and economic events enrichment

See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` for FC-268–308, 41 contracts (18 assembly, 23 functional). Cumulative 308/487 enriched. Pinned ledger.rs inspected; no Rust execution; all admissions pending.


## Batch 185 — Financial mathematics, statistics and actuarial enrichment

See `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` for FC-309–362, 54 contracts (28 assembly, 26 functional). Cumulative 362/487 enriched. Pinned normal.rs inspected; no Rust execution; all admissions pending.


## Batch 186 — Market Data and Valuation enrichment

See `common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` for FC-363–400, 38 contracts (18 assembly, 20 functional). Cumulative 400/487 enriched. Pinned fx.rs inspected; no Rust execution; all admissions pending.


## Batch 187 — Supporting artifact enrichment

See `common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` for FC-401–487, 87 contracts. Cumulative planned enrichment 487/487; actual execution and admission pending. Nested Rust test files require explicit harness registration and discovery evidence. No fresh repository retrieval or Rust execution.


## Batch 188 — Conditional extension work packages

See `common/rust/crates/common/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md` for 15 individually prepared conditional paths. 487 canonical packages remain unchanged in scope; 502 combined paths are proposed, not admitted. No fresh source or Rust execution; all seven gates remain open.


## Batch 189 — Collective implementation handover

See `common/rust/crates/common/assurance/COLLECTIVE-IMPLEMENTATION-HANDOVER.md` for digest-bound index of nine canonical enrichment documents and one conditional extension document, exact 487 canonical identifier/path matches and 15 disjoint candidate paths. Structural verification only; no fresh repository retrieval, Rust execution or admission.


## Batch 190 — Repository baseline

See `common/rust/crates/common/assurance/REPOSITORY-BASELINE-IMPLEMENTATION-ENTRY.md`. Refreshed HEAD 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; Common manifest and root blobs unchanged from prior pinned baseline. Complete tree, resolved graph, consumer inventory and Rust baseline execution remain outstanding. No admission or source edits.


## Batch 191 — Tree reconciliation

See `assurance/COMPLETE-REPOSITORY-TREE-RECONCILIATION.md` under Common. Complete pinned tree: 32 files, 18 directories; 16/487 canonical paths present, 471 absent; 16 additional existing specialist design documents preserved by proposed policy. All 15 numerical candidates absent and conditional. Tree evidence supersedes Batch 190 path-presence uncertainty, not source or readiness qualification. No source edits or gate closure.


## Batch 192 — Static workspace baseline

See `common/rust/crates/common/assurance/WORKSPACE-LOCKFILE-CONSUMER-BASELINE.md` for fresh pinned manifest and lockfile evidence, 452 package records and 63 direct lockfile reverse references. FC-402 and G1/G3/G5 remain open pending resolved Cargo metadata, consumer manifests/imports and executed Rust verification. No dependency admission or source change.


## Batch 193 — consumer manifest qualification

19 of 63 lockfile consumer records matched to retrieved manifests; 44 remain. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-01.md` for pinned blobs, proposed migration reviews and acceptance evidence. Source imports, Cargo resolution and Rust execution remain pending. No admission.


## Batch 194 - business consumer manifests

Eight additional pinned manifests inspected; cumulative 27/63, 36 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-02.md` for individual evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 195 - business consumer manifests

Eight additional pinned manifests inspected; cumulative 35/63, 28 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-03.md` for blob evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 196 - business consumer manifests

Seven additional pinned manifests inspected; cumulative 42/63, 21 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-04.md` for blob evidence and proposed migration tests. No source import qualification, Cargo execution or gate closure.


## Batch 197 — Platform consumer manifests

Seven additional pinned manifests inspected and matched to lockfile identities; cumulative 49/63, 14 pending. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-05.md` for individual blob evidence, ownership and acceptance specifications. No source import qualification, Cargo execution, migration or gate closure.


## Batch 198 — additional consumer qualification

Seven manifests matched to lockfile package identities; cumulative 56/63. See `assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-06.md`. Documents and Automation Hands paths corrected using workspace evidence; Common alias `common` must be included in import inventory. Source and runtime qualification remain open.


## Batch 199 — final consumer manifests

Seven remaining consumer manifests inspected at pinned commit; see `common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-07.md`. Financial Integrity uses a development dependency; API, Sync and Worker use alias `common`. Source imports, Cargo resolution and migration remain open. No gate closure.


## Batch 200 - Collective consumer identity reconciliation

All 63 archived manifest records match the lockfile identity register exactly once after heading normalization. Three fresh crate roots inspected; no explicit Common token matches in those roots. Source-level qualification remains open. See assurance/COLLECTIVE-CONSUMER-IDENTITY-SOURCE-INVENTORY.md. No gate closed.


## Batch 201 — Ledger Core consumer source qualification

Four pinned module files inspected; observed Common interfaces and proposed regression requirements are recorded in `assurance/LEDGER-CORE-COMMON-SOURCE-QUALIFICATION.md`. Preserve Money identity, legacy rounding/date/identifier compatibility and kernel hash-chain ownership. No source changes, executed Rust evidence or gate closure.


## Batch 202 - Ledger Services source qualification

Five declared modules retrieved at pinned commit. Money references in three modules; generic SHA-256 in integrity. Control account variance fallback at line 226 requires strict error qualification. See assurance/LEDGER-SERVICES-COMMON-SOURCE-QUALIFICATION.md. No gate closed.


## Batch 203 — Accounting source qualification I

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`. Receivables lines 340–341 convert parse errors to zero during sorting; qualify payable fallbacks separately. Preserve Money, date and currency interfaces. Bad-debt import scope remains unverified. Cumulative source files retrieved since Batch 200: 20. All gates remain open; no source changes or Rust execution.


## Batch 204 — Accounting source qualification II

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`. Cash flow lines 22 and 151 convert JSON through f64; departments line 273 defaults invalid percentages to zero. Qualify schedule padding separately. Preserve Money and currency interfaces. Cumulative source files retrieved since Batch 200: 28. All gates remain open; no source changes or Rust execution.


## Batch 205 — Accounting source qualification III

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`. FX balances lines 328 and 331 substitute zero on read errors; FX revaluation line 42 delegates difference to Common. Expenses and Find reference scopes remain unverified. Preserve Money and currency interfaces. Cumulative source files retrieved since Batch 200: 36. All gates remain open; no source changes or Rust execution.


## Batch 206 — Accounting source qualification IV

Eight pinned Accounting modules inspected; see `common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`. Measures lines 344 and 350 substitute zero on parse errors; periods line 22 publicly re-exports month_of. Preserve Money and date interfaces. Cumulative source files retrieved since Batch 200: 44; Accounting modules 32/43. All gates remain open; no source changes or Rust execution.


## Batch 389 — Root Common authoritative consolidation and controlling reading guide

Design-only consolidation of existing evidence; no new source audit. Original repository design inspected in B249–256, 77,963 characters, 52 sections, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Recovery digests are not original verbatim bytes. This section governs interpretation of the historical material above subject to accepted ADRs, canonical contracts and pending collective qualification.

### Controlling dispositions

- Retain vimbai_common and Money(BigDecimal); no V2. Six-decimal wire/journal boundary is not a universal internal scale. Exact lexical decoding, explicit quantisation and signed residual; no float or null fallback. Preserve historical committed bytes.
- Root owns generic numeric, monetary, accumulation, temporal primitives, encoding, digest, validation, identifiers, error and compatibility mechanisms. Specialist semantics remain with their reconciled owners. Generic accumulation has no transaction or debtor/creditor classification. Ledger posting, accounting recognition, authentication, storage, networking and scheduling are external.
- CI-01–12 control consumer independence: no consumer registry, reverse dependency or consumer-specific dispatch. Historical consumer audits are migration evidence, not provider readiness prerequisites. G5/G7 scope refinement remains subject to independent ratification.
- Allocation uses signed integer quanta, exact rational quotas and stable tie keys; bounded largest remainder. No loop proportional to monetary magnitude. Zero denominator is undefined, not zero. Explicit resource budgets, cancellation and typed failure; no partial successful result on exhaustion.
- Preserve legacy interfaces until approved migration; strict paths must not silently inherit legacy fallback. No changes to Accounting or Ledger Core. No new canonical files, signatures, dependency edges or admission. All seven implementation gates and 126 G3 routes remain open; 15 numerical candidates remain unadmitted.
- Existing root design contains historical batch notes; these are retained as evidence, not competing normative decisions. The original roadmap and acceptance criteria remain historical proposals; collective precedence and owner approval still required.

### Consolidated evidence register

The following retained documents are incorporated as traceable evidence, not new competing contracts. Historical status statements are scoped to their original batch. Each digest identifies the unchanged archive entry.


#### Evidence: `assurance/COMMON-ORIGINAL-MASTER-RECOVERY-01.md`

SHA-256: `75e37ca92ab889178067420263bf6c7cc2724b7432b42f6a44e6b9cef07b9716`

# Original master recovery — batches 249–250
Pinned commit: 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Source rust/crates/common/COMMON-DESIGN.md, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Inspected characters 1–18000 of 77963; next 18001. This is a recovery digest, not a verbatim original or final normative replacement.

## Batch 249
Preserve correctness, determinism, precision, portability, scalability without arbitrary business limits, Safe Rust, privacy, offline operation, independence, extensibility, compatibility, verification, single ownership and resource efficiency. Existing thirteen source files require explicit compatibility dispositions. Original concerns: JSON float/null decoding, clock-counter identifiers, float timestamps, incomplete date validation, malformed balance amounts, copied hash input, mixed normal.rs responsibilities and environment secret lookup. These are original documented findings, not new tests.

## Batch 250
Root owns Money, generic arithmetic, identifiers, sequences, versions and hashes. Specialists own currency, units, calendar, statistics, financial mathematics and instrument vocabulary. Ledger Core owns journal invariants, commitment, posting and reversal; Ledger Services owns projections and verification; Accounting owns recognition and measurement policy; Calculations/Application own business orchestration; Database owns transaction atomicity; Identity, Access Control, Security, Offline Sync and Runtime retain their respective authority. No reverse consumer imports or cycles. Specialist package boundaries require ADR-003/R1 reconciliation; conceptual supply does not authorize edges.

Original proposed root tree: foundation, errors, primitives, numeric, monetary, accumulation, temporal, cryptography, encoding, validation, compatibility and lib.rs. Preserve existing source facades during approved migration. Candidate overlap review: numeric vs monetary arithmetic and scale; temporal vs calendar civil dates; encoding vs numeric canonical decimals; validation vs encoding presence; allocation vs accumulation; hashing vs digest representation. Require one owner and delegating interfaces, not duplicate implementations. Original test tree includes conformance, monetary, arithmetic, precision, allocation, identifiers, temporal, cryptography, encoding, determinism, compatibility, concurrency, properties and resource limits; benches and test vectors also proposed. Directory proposals are not final file admission.

CI-01–12 remain proposed freeze requirements. Preserve canonical contracts and prerequisite routes unchanged. No new edges, source changes, executable tests or gate closures. Original remainder and all specialist originals still require retrieval and reconciliation. Next offset 18001.


#### Evidence: `assurance/COMMON-ORIGINAL-MASTER-RECOVERY-02.md`

SHA-256: `d9533f45b10fa20d284f3ee4083c9c21ef387d1ba2651084e1e1f3e4a2ff974c`

# Batch 251 — original master recovery 02

Source: rust/crates/common/COMMON-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Characters 18001–27000 of 77963; next 27001. Sections 5–7.2 complete in this slice; 7.3 truncated. This is a recovery disposition, not a verbatim original or approval.

## Retained requirements
- Directory candidates are responsibilities, not empty module mandates. Each file must have substantive testable functionality.
- Foundation types, invariants, semantics and capabilities exclude Book configuration, permissions, recognition and business validation. Every value defines representation, validity, comparison, serialization and failure. Distinguish missing/zero, invalid/unsupported, exact/approximate, unknown/empty, representation/equivalence, wall/monotonic time, identifier/proof, validity/authorization.
- Preserve Money(BigDecimal) identity; currency wrappers delegate arithmetic. Internal arbitrary precision subject to resources; exact add/subtract/multiply, explicit context for nonterminating division. Six-decimal journal representability is a boundary, not internal scale. Wire exact decimal strings under applicable contract; denomination, measurement, display and historical representation separate. Quantization explicit; otherwise reject unrepresentable journal amounts. Preserve residual where required.
- Strict parsing accepts decimal strings and exact integers; missing/null explicit, malformed/NaN/infinity/binary float rejected; unsupported exponent/resource explicit error. Negative amounts representable, permissibility external. Legacy numeric JSON compatibility separate; lost digits cannot be recovered.
- Rounding modes half-even, half-up, half-down, toward zero, away from zero, toward positive/negative infinity; caller supplies policy. No universal two-decimal rule.
- Allocation equal/weighted/proportional/signed, conservation and explicit deterministic residual order. Entitlement and accounting external. One decimal foundation; checked integer conversion rejects fractional truncation.

## Proposed freeze qualification
Preserve all canonical contracts and prerequisite routes; no new edges. Generic quantization must not hardcode a journal consumer. Keep journal-specific scale in applicable boundary contract. One numerical owner; Money delegates shared arithmetic without replacing public identity. Allocation must either conserve representable total or explicitly report residual/reject under selected policy; do not silently quantize total. Prior static defect (0.02 across three equal weights, negative residual) requires signed residual correction and termination. Acceptance cases: positive/negative totals, zero weights, invalid weights, stable tie keys, permutation with explicit keys, nonrepresentable total, resource exhaustion; 100.00 across three yields 33.34/33.33/33.33 under specified tie order. Exact integer 9007199254740993, fractional integer 12.5 rejection, missing/null distinction, nonterminating 1/3 with explicit context, exact decimal round-trip, all seven rounding modes including negative ties. No tests executed. No source edits. Final signatures and physical ownership pending; no freeze or admission granted. Accounting and Ledger Core unchanged. Next read 27001.


#### Evidence: `assurance/COMMON-ORIGINAL-MASTER-RECOVERY-03.md`

SHA-256: `37dfc1c6bcec173e77a7db778d87b51456b032d6debfb37b2250dc64489e6bdd`

# Batch 252 — Original master recovery 03

Source: rust/crates/common/COMMON-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Repository read offset 27001, next_offset 36001, total 77963. Partial source review; not a verbatim recovery.

## Extracted requirements and proposed dispositions

| Source section | Requirement | Proposed freeze disposition |
|---|---|---|
| 7.3–7.5 | Distinguish scale, significant precision, exactness, tolerance, representability and resource budget | Separate typed contexts; no business-value ceilings; exact ratios and percentages; reject zero denominators; approximation carries method, tolerance and convergence evidence; no implicit Money conversion |
| 8 | Offline opaque identifiers; random, namespaced, operation, correlation, reference and digest concepts distinct | Reviewed entropy-backed generation when needed; deterministic namespace and canonical input; no clock-only uniqueness or authorization inference; persistence uniqueness outside Common |
| 9 | Checked versions and sequences; typed shared values | Explicit exhaustion and incompatible comparisons; no float versions, timestamp substitution, journal sequence allocation or consumer-specific ABAC decisions |
| 10 | Exact instants, durations, civil dates, offsets and intervals; supplied clock | Validate leap years and month lengths; checked arithmetic; distinguish clock failure from epoch; explicit effective dates; Calendar owns conventions, not duplicate date primitives |
| 11.1–11.4 | Reviewed streaming hash boundary; canonical digest representation; historical compatibility | Preserve digest values; algorithm and representation version; published vectors; no full-input copy requirement; Ledger Core retains commitment schema and verification authority |
| 11.5 (partial) | Authentication, passwords, signing-key lifecycle, tokens, key rotation, access, encrypted storage and incident response excluded | Keep outside Common; deployment-secret compatibility disposition awaits remaining source text |

## Proposed acceptance cases (not executed)

- Ratio 1/0 returns typed error; 5 percent converts exactly to 0.05; approximation cannot silently become Money.
- Same namespace and canonical input yield same deterministic identifier; entropy failure is explicit; no guarantee of collision impossibility.
- Sequence exhaustion returns error; incompatible typed values do not coerce; timestamp cannot stand in for sequence.
- Reject 31 February and 1900-02-29; accept 2000-02-29 under Gregorian rules; supplied clock produces reproducible results; epoch and clock failure differ.
- SHA-256 one-shot and arbitrary chunk partition results agree with published vectors; historical commitment bytes unchanged; no Ledger Core modification authorized.

## Controls

Consumer-independent interfaces; no new graph edges, canonical contract changes, implementation admission or Accounting/Ledger Core changes. Hash provider selection and exact signatures remain pending. All seven implementation gates remain open. Next source offset 36001. Cumulative inspected 36000/77963 characters (46.18%).


#### Evidence: `assurance/COMMON-ORIGINAL-MASTER-RECOVERY-04.md`

SHA-256: `3ebd517d4669cfe8dce929a70b61777e47ee8cbd2701d1cd2ddb066b465bd275`

# Batch 253 — original master recovery 04

Source: rust/crates/common/COMMON-DESIGN.md; repository Benwellonedge28/Vimbai; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Repository read offset 36001, limit 9000, next offset 45001, total 77963. This is extracted evidence, not a verbatim original or final approval.

## Reconciliation dispositions
- Deployment signing-secret helpers: preserve compatibility pending approved Runtime/Identity configuration relocation; no new secret management in Common.
- Canonical encoding: distinguish numerical equivalence from historical bytes; exact decimals, integers, identifiers, digests and timestamps. Wire owns transport schemas and protocol validation. Strict extraction distinguishes absent, null, incorrect type and malformed input; payload_text empty fallback remains legacy only.
- Accumulation: validated generic keys and signed movements, exact sum, deterministic order, incremental processing, typed invalid-input errors and mathematically valid partial merges. No debtor_id, creditor_id or transaction_type in new generic API. Domain semantics, ledger replay verification and persistence remain external. Preserve legacy facade until migration approved.
- Errors: structured invalid representation, missing, incompatible, arithmetic, precision, resource, temporal, unsupported and compatibility categories. Redact sensitive context; separate machine categories from translated messages. Foundational validation does not confer business authorization.
- Specialist designs retain detailed ownership; master defines boundaries, not duplicate specifications. Currency owns definitions, denominations, lifecycle and historical metadata, not Money or posting rate selection. Market Data owns observations; Banking owns approved Book rate records; Accounting owns recognition. Preserve ADR-012 and compatible fx.rs pending approved relocation.
- Units owns dimensions, conversion, compound units and quantities using shared arithmetic, not inventory or operations. Calendar owns systems, holidays, adjustment, recurrence descriptions and day-count; basic dates and durations remain root; no scheduling or period closure. Jurisdiction owns effective-dated identities, hierarchies and relationships, not legal enforcement; no country branches in unrelated modules. Classification owns schemes, hierarchies and crosswalks, not transaction classification decisions. Standards section begins with identifiers, editions, effective dates, references, applicability metadata and relationships; remaining text pending next read.

## Proposed acceptance cases (not executed)
Canonical equality of 1.0 and 1.00 does not authorize rewriting historical bytes; missing/null/empty/zero/type mismatch remain distinct; signed accumulation 100+60-40=120; compatible partition merge equals whole sum; invalid movement never becomes zero; machine error category independent of locale; currency reference revision does not select posting rate; no consumer registry or reverse dependency.

## Status
45000/77963 characters inspected cumulatively (57.72%); next offset 45001. No canonical contract edits, new dependency edges, source edits, Accounting or Ledger Core changes. All seven implementation gates remain open. Original full bytes, signatures, physical ownership and normative precedence remain pending.


#### Evidence: `assurance/COMMON-ORIGINAL-MASTER-RECOVERY-05.md`

SHA-256: `63e274bd175aac8228fd8a62895988f7f8a4cbdc8625224e66448b75723ba876`

# Common original master recovery 05 — Batch 254

Source: rust/crates/common/COMMON-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Repository response offset 45001, next offset 54001, total 77963. Extracted requirements, not verbatim recovery.

## Source-derived ownership and exclusions
- Standards: IFRS, IFRS for SMEs, IPSAS, national and other approved frameworks; metadata only, not accounting recognition, compliance evaluation or computational workflow.
- Commodities: identifiers, grades, specifications, quality and measurement references; market observations, inventory and trading remain external.
- Contracts: terms, rights, obligations, effective dates, settlement descriptions; no workflow execution, disputes, revenue recognition or journal entries. Coordinate instrument-specific semantics with Financial Instruments.
- Economic Events: occurrence vocabulary and descriptions; no broker, queue, scheduling, recognition or recording.
- Financial Instruments: equity, debt, derivatives, loans, deposits and other instrument terms and cash-flow descriptions; no portfolio administration, origination, recognition or duplicated pricing.
- Financial Mathematics: discounting, compounding, annuities, interest transformations and cash-flow mathematics; one algorithm owner, reconcile existing Calculations implementations before relocation.
- Statistics: distributions, estimation, sampling, correlation, covariance; standard normal functions in normal.rs candidate for reconciliation; no risk policy, business forecasting workflow or actuarial assumptions.
- Market Data: observations, timestamps, provenance, quote conventions, quality, historical references; no external fetching or official rate selection.
- Valuation: reusable inputs, methods and results; Black–Scholes in normal.rs requires reconciliation with existing calculation engines; no accounting measurement policy or posting.
- Actuarial: survival, mortality, contingencies, present values and shared assumptions; reuse statistics and financial mathematics; no product administration or recognition.
- Internationalisation: locale, language, numbering and formatting metadata; no screens, translation services, user preferences or recognition. Display does not change canonical values.

## Original conceptual prerequisites (not approved imports)
| Specialist | Potential prerequisites |
|---|---|
| Currency | Root Common |
| Units | Root Common |
| Calendar | Root Common |
| Jurisdiction | Root Common |
| Classification | Root Common |
| Statistics | Root Common |
| Internationalisation | Root Common, Currency, Calendar |
| Standards | Root Common, Jurisdiction |
| Commodities | Units, Classification |
| Contracts | Calendar, Currency, Jurisdiction |
| Economic Events | Classification, Contracts, Currency, Units |
| Financial Instruments | Contracts, Currency, Classification |
| Financial Mathematics | Root Common, Calendar |
| Market Data | Currency, Units, Financial Instruments, Calendar |
| Valuation | Financial Mathematics, Statistics, Market Data, Financial Instruments |
| Actuarial | Statistics, Financial Mathematics, Calendar |

## Proposed freeze disposition
Each relationship requires an actual reusable contract and ADR-003/R1 verification. Do not admit new edges or Cargo packages. Keep consumer independence; named external owners are boundary evidence, not registrations. Preserve existing interfaces until approved migration. Distinguish generic statistical forecasting methods from business forecasting workflows. Distinguish generic contract terms from instrument-specific payoff semantics. Physical algorithm ownership remains pending inspection of existing Calculations and approval. No modifications to Accounting, Ledger Core or Rust source. Preserve FC-001–487 and all existing routes. All seven implementation gates remain open. No Rust tests executed. Next offset 54001.


#### Evidence: `assurance/COMMON-ORIGINAL-MASTER-RECOVERY-06.md`

SHA-256: `a87e0c183e3f5ab1f6bbaa8b2c7f419b89e9fc8220c91bcb3a5198b8566d660b`

# Common original master recovery 06 — Batch 255

Source: rust/crates/common/COMMON-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Repository offset 54001, next offset 63001, total 77963 characters. Sections 32.1–43.1 (partial). Extracted requirements, not verbatim recovery.

## Reconciliation dispositions (proposed)

- Packaging: retain single vimbai_common as default pending owner approval; specialist modules logically isolated. Independent packages require measurable benefit, ADR-003/R1 reconciliation, xtask classification and cycle checks. No graph edges admitted.
- Integration: Common supplies exact values, identifiers, digests, stable encodings and reproducible primitives; transaction atomicity, isolation, durability, journal invariants, idempotency enforcement, audit and recovery remain with authoritative external components. No consumer registration or reverse imports.
- Accounting: arbitrary valid intervals; no period-close prerequisite. Immediate processing and continuous statements remain Accounting responsibilities.
- Database: lossless persistence and cross-backend equivalence are external obligations; no drivers, schemas, locks, transactions or recovery in Common.
- Identity/security: valid representation is not proof of trust, identity or permission.
- Runtime: explicit resource/precision contexts; no internal worker pool, scheduler or distributed execution framework. Cancellation interface must remain generic.
- Concurrency: immutable values where practical, versioned reference snapshots, no hidden mutable calculation state; exact associative merges equivalent to sequential execution; approximate methods declare reproducibility tolerance.
- Scalability: arbitrary precision, incremental iterators, streaming hashing, efficient keyed aggregation, deterministic ordering; evaluate legacy vector-search replay replacement. No arbitrary business cardinality limits.
- Resource protection: explicit input-size, allocation-work, temporary-memory, parsing-depth and iteration budgets. Mathematical, cryptographic and calendar constants are not business limits. Exhaustion is typed failure or explicitly incomplete result, never success.
- Offline sovereignty: all authoritative primitive operations local; pinned offline reference editions; equivalent authoritative results for identical inputs and versions across deployments.
- Resilience: typed invalid amount, division by zero, precision loss, sequence exhaustion, invalid date, clock failure, unsupported encoding, resource exhaustion and invalid reference data. No transaction retries or infrastructure recovery.
- Compatibility: preserve public interfaces; isolate legacy float and payload behavior, delegate to authoritative exact internals where compatible. Original section 43.1 is incomplete; resume at offset 63001 before finalizing file dispositions.

## Proposed independent acceptance checks

Exact partition sums 100.25 + 200.50 - 50.75 = 250.00; partition merge equals sequential result. Exhausted budget yields typed failure, not zero. Identical pinned offline data yields equivalent results without network. Valid identifier alone grants no authority. Arbitrary valid intervals do not require period closure. No consumer-specific imports or registration. No tests executed.

## Status

63000/77963 characters inspected cumulatively (nominal repository offsets). Original specialist full recovery, physical ownership, signatures, normative precedence and owner approval pending. Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes; all seven implementation gates open. Accounting and Ledger Core unchanged. No Rust implementation or dependency admission.


#### Evidence: `assurance/COMMON-ORIGINAL-MASTER-RECOVERY-07.md`

SHA-256: `fad98249789e99d347fbbbe2b6f4c86c38612287a58d77fc28ea2512b3d92339`

# Batch 256: Original master inspection completion
Source: rust/crates/common/COMMON-DESIGN.md at 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Final range 63001–77963; continuation null. Inspection complete; verbatim recovery not established.

## Sections 43–52 dispositions
Preserve historical monetary, identifier, temporal and commitment representations. Isolate legacy float and rounding; Rust verification and published vectors. Retain vimbai_common identity. Review dependencies for correctness, licensing, maintenance, security, portability, safety, resources and offline builds; exclude database, HTTP, domain, ledger service, executor and provider SDK dependencies.
Remaining files: currencies.rs and iso_currencies.rs converge on currency authority; document_money.rs separates generic validation from document interpretation; fx.rs preserves ADR-012; hash.rs delegates to reviewed digest; ledger.rs becomes compatibility facade over generic accumulation; normal.rs reconciles Statistics and Valuation; tests/secret.rs retains regression coverage until approved migration.
Verification: arithmetic, precision, allocation, parsing, identifiers, temporal, cryptography, encoding, compatibility, properties, concurrency, resource protection, cross-platform and integration. Independent expectations, published vectors and datasets. Benchmark parsing, serialization, arithmetic, allocation, accumulation, identifiers and hashing on mobile and server devices; report input size, conditions and memory. No correctness tradeoff.
Regression: exact 9007199254740993; exact 0.1+0.2=0.3; explicit context for 1/3; null not zero; invalid identifier rejected; 2026-02-31 invalid; 2024-02-29 valid; fractional and exhausted sequences rejected; incompatible currencies rejected absent conversion; excess journal precision rejected absent authorized quantization; historical digest preserved; streaming SHA-256 equals one-shot. Exact addition commutativity, associativity, inverse, identity and serialization round trip apply without intermediate quantization.
Original overlap references (mapping verification pending): OVL-058,069,082,088,093,144,145,155,171,174,184,204,205,213,245,255,265. No canonical register changes.
Original twelve-phase implementation sequence remains historical evidence. Proposed refinement: independent Common design and conformance distinct from consumer migration and system-wide D4. Preserve twenty original D4 criteria; none marked passed by this review. No implementation authorization or placeholders. Exclude ledger, accounting, taxation, business administration, identity/security/access policy, books/tenancy, persistence, replication, event delivery, scheduling, network integration and orchestration. Shared usage alone is insufficient ownership justification.
Next: recover and reconcile sixteen original specialist designs; verify canonical mappings, public signatures, physical ownership and normative precedence; owner approval. All seven implementation gates remain open. No source edits, graph edges or Rust tests.


#### Evidence: `assurance/COMMON-CONSUMER-INDEPENDENCE-CONTRACT.md`

SHA-256: `1adc92438302f8352590bdda756cafca54758f825aba60b794967d111bad531e`

# Batch 242 — Common consumer independence and universal assurance

Status: owner-directed assurance scope refinement; design only. Baseline Batch 241, repository evidence pinned to 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. No fresh source fetch or Rust execution in this batch. Preserve frozen architecture, canonical contracts and dependency graph. Accounting independently reconciled; Ledger Core unchanged.

## Authority and scope
Common supplies generic mechanisms, validated values and versioned contracts. It does not identify, register, dispatch on or import consuming domains. A new compatible consumer requires no changes to Common. Business policies are caller-owned; generic algorithms accept explicit validated semantic inputs. Pure calculations do not require consumer databases or runtime services. Reference-data services, where needed, use qualified generic interfaces rather than consumer identities. Safe Rust, typed errors, explicit resource policies, exact arithmetic and deterministic semantics remain mandatory.

## Reconciliation with inherited evidence
PUBLIC-INTERFACE-CONTRACT.md PI-01–08 remains controlling: opaque validated types, exact operations, explicit errors, one Money authority, historical bytes, compatibility and executable tests. G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md previously required cohort cutover; G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md includes complete call-site inventory and cutover. This addendum narrows those conditions for independent Common admission only: preserve public compatibility through generic contract fixtures; complete cohort inventories and approved cutover remain mandatory for affected migration and legacy retirement, not for independent additive Common readiness. Historical gate documents and evidence digests remain unchanged. No gate closed; independent review must ratify this scope distinction before admission.

## Universal conformance matrix
| ID | Requirement | Proposed executable evidence |
|---|---|---|
| CI-01 | No hardcoded consumer identities | Review source and feature/configuration keys for consumer-specific dispatch |
| CI-02 | No reverse dependency | Inspect resolved Cargo graph for each supported feature set and target |
| CI-03 | No consumer registration | External fixture crate constructs and uses primitives without registration |
| CI-04 | Generic interfaces | Two independent synthetic consumers compile against same public API |
| CI-05 | Business policy external | Vary valid policy inputs without changing provider code |
| CI-06 | Validated policy inputs | Reject invalid scale, currency, rate, date and budget |
| CI-07 | Extensibility | Add third synthetic consumer; Common source digest unchanged |
| CI-08 | Independent tests | Build and test Common without domain crates |
| CI-09 | Pure computation | Run deterministic arithmetic without network, database or service credentials |
| CI-10 | Typed errors | Distinguish zero, missing, malformed, undefined and resource exhausted |
| CI-11 | Version evolution | Compile legacy public API fixtures and test historical wire editions |
| CI-12 | Separate readiness | Record provider, migration and integration decisions independently |

Fixtures are test-only proposals, not new canonical source paths or production dependency edges. Tests must include allocation conservation and termination, zero division, exact lexical decoding, historical six-decimal wire boundary, calendar validity, dimensional consistency, approximation bounds, cancellation and resource exhaustion. Use independent expected values; no self-referential oracle. Legacy wrappers cannot silently change meaning; retirement requires actual consumer evidence.

## Readiness tracks
G1 numerical ownership; G2 exact Money/wire; G3 generic interface binding (retain all 126 prerequisite routes); G4 specialist conformance; G5 provider independence and compatibility; G6 operational assurance; G7 independent admission. All open. Existing 487 canonical contracts, 15 unadmitted numerical candidates, and historical prerequisite assessments preserved. Consumer migration track retains all prior findings, including Costing, Store and Invoicing; unfinished invoice inspection is deferred to domain reconciliation. Integration track requires actual deployed compatibility and authoritative posting verification. No release claim follows from provider-only readiness.

## Next
Qualify the existing public facade and manifest against CI-01–12 at the pinned repository revision, then derive executable generic conformance requirements from existing canonical contracts. Do not restart consumer-by-consumer review. No implementation authorization, source modification, dependency admission, or Rust test execution in this batch.


#### Evidence: `assurance/MONEY-SOURCE-CORRECTIVE-CONTRACTS.md`

SHA-256: `2a96f88ab4fee1929516e7d11f859452a06ece1dc00a68d0d43a0153bf725c95`

# Batch 144 — Fresh Money source audit and corrective implementation contracts

Complete `rust/crates/common/src/money.rs` fetched at pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`. Source inspection only; no Rust execution. Existing `Money(BigDecimal)` remains authoritative. Preserve public identity and historical serialization; do not introduce Money V2. This audit refines existing findings without renumbering or admitting dependencies.

## Individual corrective contracts

### allocate

Canonical references: FC-035 `src/monetary/allocation/proportional.rs`, FC-036 `src/monetary/allocation/weighted.rs`, FC-037 `src/monetary/allocation/remainder.rs`, FC-038 `src/monetary/allocation/reconciliation.rs`.

Observed: Rounded shares can exceed target; negative residual decreases forever.

Required correction: Use absolute integer target, exact rational quotas, floor and bounded largest remainder; restore sign.

Acceptance (proposed): 2 minor units / three equal weights -> [1,1,0]; -2 -> [-1,-1,0].

### split_evenly

Canonical references: FC-035 `src/monetary/allocation/proportional.rs`, FC-037 `src/monetary/allocation/remainder.rs`, FC-038 `src/monetary/allocation/reconciliation.rs`.

Observed: 3 units / 2 rounds base to 2, spare -1; loop adds twice, yielding 6.

Required correction: Use integer quotient and remainder; explicit all-zero policy.

Acceptance (proposed): 3 / 2 -> [2,1] when even policy selected.

### from_json

Canonical references: FC-032 `src/monetary/conversion/exact.rs`, FC-033 `src/monetary/conversion/loss_detection.rs`, FC-039 `src/monetary/validation/amount.rs`.

Observed: Number as_f64 fallback zero; null zero.

Required correction: Strict decimal strings or preserved numeric lexemes; reject null for required amount.

Acceptance (proposed): 9007199254740993 must remain exact or be rejected.

### amount_of

Canonical references: FC-032 `src/monetary/conversion/exact.rs`, FC-039 `src/monetary/validation/amount.rs`.

Observed: Missing/null zero and numeric f64 bridge.

Required correction: Distinguish missing/null/invalid/zero; optionality belongs to schema.

Acceptance (proposed): None, null, malformed, zero distinct.

### over; ratio_pct; Div

Canonical references: FC-031 `src/monetary/arithmetic/division.rs`, FC-009 `src/numeric/fractions/ratio.rs`, FC-010 `src/numeric/fractions/percentage.rs`, FC-011 `src/numeric/precision/context.rs`.

Observed: Zero guards return zero; Div delegates unchecked; over rounds to 34 decimal places.

Required correction: Checked division with explicit precision or exact rational result; legacy callers migrate before retirement.

Acceptance (proposed): 5/0 and 0/0 typed errors; 1/3 exact rational or qualified approximation.

### round; to_fixed; pow10

Canonical references: FC-014 `src/numeric/precision/scale.rs`, FC-015 `src/numeric/rounding/modes.rs`, FC-016 `src/numeric/rounding/quantization.rs`, FC-017 `src/numeric/rounding/residual.rs`, FC-041 `src/monetary/validation/scale.rs`.

Observed: Negative scale clamped; unchecked formatting and linear scale loop.

Required correction: Explicit scale policy; checked conversions and caller budget before allocation.

Acceptance (proposed): Negative scale rejected or explicitly supported; exhaustion typed.

### MoneyError; parse

Canonical references: FC-002 `src/numeric/decimal/parsing.rs`, FC-024 `src/monetary/representation/amount.rs`, FC-039 `src/monetary/validation/amount.rs`.

Observed: String error includes raw input.

Required correction: Typed cause with sanitized diagnostic; preserve legacy adapter.

Acceptance (proposed): Malformed input error without raw sensitive payload in default display.

### Deserialize; Serialize

Canonical references: FC-005 `src/numeric/decimal/canonical.rs`, FC-032 `src/monetary/conversion/exact.rs`, FC-033 `src/monetary/conversion/loss_detection.rs`.

Observed: Numeric deserialization uses Number.to_string unlike from_json; strings serialized via Display.

Required correction: Unify strict decoding; preserve historical encoding until versioned canonical format qualified.

Acceptance (proposed): Exact large integer across supported paths; historical bytes unchanged.

### to_f64_lossy; from_f64_shortest

Canonical references: FC-019 `src/numeric/approximation/finite.rs`, FC-032 `src/monetary/conversion/exact.rs`, FC-033 `src/monetary/conversion/loss_detection.rs`.

Observed: Lossy bridge can return nonfinite; shortest float cannot restore original lexeme.

Required correction: Explicit approximate boundary and checked finite conversion; prohibit authoritative use.

Acceptance (proposed): 1e400 returns typed out-of-range in checked bridge.

### plus; minus; times; pow; sum

Canonical references: FC-024 `src/monetary/representation/amount.rs`, FC-027 `src/monetary/arithmetic/addition.rs`, FC-028 `src/monetary/arithmetic/subtraction.rs`, FC-030 `src/monetary/arithmetic/multiplication.rs`.

Observed: BigDecimal operations preserve decimal arithmetic subject to representation/resources; pow has no budget.

Required correction: Preserve Money identity; qualify checked scale and budget for expensive operations.

Acceptance (proposed): Large exact sum; exponent work exhaustion without partial result.

### allocate input policy

Canonical references: FC-035 `src/monetary/allocation/proportional.rs`, FC-036 `src/monetary/allocation/weighted.rs`, FC-039 `src/monetary/validation/amount.rs`, FC-041 `src/monetary/validation/scale.rs`.

Observed: Empty weights return empty; negative weights clamped.

Required correction: Strict API rejects negative and empty nonzero targets; explicit legacy policy adapter.

Acceptance (proposed): Nonzero target with empty recipients rejected; negative weight rejected.

## Implementation boundary and order

1. Capture current fixtures and actual callers, including ledger commitment bytes and wire schemas. Add bounded regression harnesses; never run known nonterminating cases without timeout.
2. Implement exact allocation internally in existing Money authority; qualify signed conservation and deterministic tie policy. Existing positional tie policy is preserved for legacy adapters; stable recipient IDs require explicit new contract.
3. Add checked division and strict parsing interfaces with typed failures; do not silently change legacy infallible signatures. Migrate consumers before retiring compatibility wrappers. No duplicate Money type.
4. Qualify precision, resource and scale policies. Arbitrary precision is not infinite physical capacity; check representability and budget before expensive operations.
5. Verify Rust tests, independent oracle, serialization fixtures, consumer builds and historical replay. Do not promote G2 until evidence exists. Ledger Core owns postings, not Common. No source changes authorised here.

## Existing test gaps

Embedded tests cover positive allocation, selected all-zero splits, legacy negative-weight clamping, zero ratio fallback, string roundtrip and large values. They do not establish signed conservation for all inputs, negative residual termination, strict missingness, exact numeric lexeme parsing or resource exhaustion. Existing tests asserting legacy fallback must be retained as compatibility evidence, not adopted as normative strict semantics. The existing large allocation fixture should be executed under timeout before claiming it passes.


#### Evidence: `assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md`

SHA-256: `06dbb5f63d0d3053e3a1b780d5ae9483a5f17b76ac40648463b265bab2e89d34`

# Batch 145 — Exact signed allocation regression specification

Evidence: inherited complete money.rs audit, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob b16044469561c837cd6dde8ab67bf3f6600dca05. No fresh fetch in this batch. Existing Money remains authoritative.

## Normative algorithm

Validate unique recipient identifiers, nonnegative exact weights, supported quantum and caller budget. Reject nonzero target with no recipients; zero target with no recipients returns empty. Reject all-zero weights unless explicit equal-weight policy is selected. Quantise target once under explicit rounding policy and preserve original minus quantised target as signed residual. Convert quantised target to signed integer quantum count T. Let N=abs(T), W=sum(weights)>0. For each recipient compute exact rational quota q=N*w/W, floor f and remainder q-f. R=N-sum(f) is an integer with 0<=R<n. Sort by descending exact remainder and ascending stable recipient identifier; increment first R floors once. Restore sign and multiply by quantum exactly. Return results in documented input order with recipient IDs, policy edition and residual. Legacy positional tie rule requires separate compatibility adapter, not a second engine.

## Proof and complexity

Sum quotas=N, so R=sum fractional remainders; each lies in [0,1), hence R<n. Incrementing R distinct floors yields exact conservation and terminates; each result differs from quota by less than one quantum (zero-remainder recipients cannot be selected when R>0 because positive remainder count exceeds R). Sign restoration gives symmetry. Exact comparisons avoid approximate ties. O(n log n) comparisons and O(n) records, excluding arbitrary integer bit complexity; charge weight normalization, multiplication, division, comparison, allocation and sorting to shared budget. No loop proportional to monetary magnitude. Cancellation/exhaustion returns typed failure without successful partial output. No posting, storage or retry ownership in Common.

## Canonical mapping

- FC-035 `src/monetary/allocation/proportional.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-036 `src/monetary/allocation/weighted.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-037 `src/monetary/allocation/remainder.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-038 `src/monetary/allocation/reconciliation.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-039 `src/monetary/validation/amount.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-041 `src/monetary/validation/scale.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-016 `src/numeric/rounding/quantization.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-017 `src/numeric/rounding/residual.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

## Executed reference checks

Python Fraction model: 13776 cases, 1–4 recipients, weights 0–3 excluding all-zero, targets -20 through 20 integer quanta. Four assertions per case: conservation, sign symmetry, quota deviation <1, zero-weight exclusion. Residual bound also checked in model. All passed. Not Rust tests; positional IDs used in oracle. No claim of resource or cancellation verification.

## Required Rust regression vectors (not executed)

| Target in quanta | Weights | Expected |
|---|---|---|
| 2 | 1,1,1 | 1,1,0 |
| -2 | 1,1,1 | -1,-1,0 |
| 3 | 0,0 | 2,1 under explicit even policy; otherwise error |
| 0 | empty | empty |
| 1 | empty | error |
| 1 | -1,2 | error |
| 1 | 0,1 | 0,1 |
| 1 | 1,1 with duplicate IDs | error |

Test arbitrary magnitudes, scales 0/2/6 and other supported scales, non-power-of-ten quantum, fractional weights, permutation invariance by stable ID, quantisation residual, budget exhaustion and cancellation. Run old nontermination reproductions only under process timeout. Verify legacy adapters and actual consumers before retirement. G2 remains open; no new identifiers or dependencies admitted.


#### Evidence: `assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md`

SHA-256: `9947fa27fdff47f83b6c0e52d8db1fbc42f972d1bfceec55ae0cf20246a2a390`

# Batch 147 — Undefined arithmetic and fallback elimination

Fresh complete currencies.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 13388348dddf5744e8a45cab3c223aea784210bc. currency validates normalized codes; decimal_places uses map_or(2); written inherits it; same compares strings only; converted validates both identities and positive rate, preserves same-currency amount. Existing tests do not cover unknown decimal_places or same unknown code. Other source findings below are inherited from earlier batches, not fresh reads.

| FC identifiers | Interface | Evidence | Proposed corrective contract | Acceptance vector (not executed) |
|---|---|---|---|---|
| FC-031, FC-153 | Money::over / Div | Zero denominator returns zero in over; Div delegates unchecked | Checked division returns typed undefined arithmetic; no implicit precision | 5/0 and 0/0 fail; 0/5 succeeds |
| FC-009, FC-153 | ratio_pct | Zero denominator returns zero | Checked ratio with explicit precision | 0/0 fails; 0/5 is zero |
| FC-032, FC-039, FC-153 | from_json / amount_of | f64 fallback zero; null or missing zero | Strict decoding; optional absence separate | missing, null, false and zero distinct |
| FC-157, FC-164, FC-166 | decimal_places / written | Unknown code defaults to two | Resolve validated currency identity before denomination or formatting | unknown code fails; known zero-minor-unit currency succeeds |
| FC-157, FC-166 | same | Text equality without registry validation | Compare resolved identities; lexical comparison only in legacy adapter | same unknown strings cannot establish identity |
| FC-148 | exchange_rate | Malformed values become absent; numeric f64 conversion | Strict optional decoding; positive exact rate | false fails; absent optional is None; zero fails |
| FC-149, FC-160 | FX selection | Historical evidence: missing recorded-time cutoff and input-order ties | Explicit unavailable or ambiguous observation; no fabricated rate | conflicting equal-ranked observations fail |
| FC-144, FC-083 | clock | Historical evidence: clock failure returns zero | Typed clock failure; epoch zero valid | clock failure differs from epoch |
| FC-147 | dates | Historical evidence: invalid components default zero | Validate civil date and offset before conversion | invalid date fails |
| FC-152 | ledger projection | Historical evidence: malformed amount defaults zero | Reject malformed projection input; no ledger authority | invalid amount fails |
| FC-154, FC-019 | normal / finite | Historical evidence: tail cancellation and approximation limitations | Qualified finite result or explicit uncertainty; no silent convergence | nonfinite input fails |
| FC-155, FC-019 | numbers | Historical evidence: nonfinite passthrough and parse fallback | Strict numerical path; legacy presentation isolated | invalid parse fails |

## Propagation and migration

Use existing error owners FC-046 arithmetic, FC-048 conversion, FC-049 representation, FC-050 resource, FC-051 temporal and FC-052 validation. Names and signatures remain proposed until binding. A required value returns Result<T,E>; an optional value returns Result<Option<T>,E>; absence is not failure or zero. Ambiguous observations and policy decisions must retain their distinct evidence. Charge caller budget before work; cancellation and exhaustion cannot report success. Never catch errors and substitute zero or one in authoritative paths. Legacy adapters retain explicit edition and cannot be used for new authoritative calculations until qualified. Do not change existing signatures without consumer inventory, migration and compatibility evidence. Preserve historical committed bytes. Common does not post, retry distributed operations or decide accounting policy.

## Release acceptance

Compile strict interfaces, run listed negative and positive vectors, inspect every call site for fallback suppression, test propagation through Wire and domain consumers, verify historical fixtures and no reverse dependency into Ledger Core. No tests executed in this batch; no closure claimed.


#### Evidence: `specifications/CANONICAL-ENCODING.md`

SHA-256: `48945aaa7fb2d2fe0161ecc1a6a645632f380c7f50e38934980797c648d775c4`

# Canonical primitive encoding — Common

Status: proposed normative design; implementation and historical compatibility qualification pending. Controls CO-20, DA-35 and FC-084–FC-110. Scope: generic primitive bytes, not ledger commitment schemas.

## 1. Versioned encoding contract
Every caller selects an explicit schema and encoding version. The encoder accepts validated typed values and returns bytes or a typed failure. The decoder accepts bytes and the selected version and returns a validated value or failure. For supported canonical values, decode(encode(x)) = x under declared semantic equality; strict canonical decoding additionally requires encode(decode(b)) = b. Historical decoding is separate and retains original bytes. Unknown versions are rejected, never mapped to the latest version.

## 2. Proposed decimal and integer grammar
For a new value-canonical decimal format, use ASCII digits, optional leading minus, optional decimal point followed by digits; no exponent, plus sign, grouping, whitespace or locale substitution. Zero is `0`; remove redundant leading integer zeros and trailing fractional zeros; negative zero canonicalizes to zero. Integers use the same grammar without a decimal point. These choices are proposals for a new format only, not amendments to existing wire or ledger formats. Scale-sensitive evidence must be separately encoded under an explicit scale-preserving schema. No float conversion or rounding is permitted. Expansion of exponent-form source values, if supported by a separate parser, must obey explicit resource budgets and preserve exact value.

## 3. Text and structure
Use validated UTF-8 with exact code point preservation by default; normalization requires a named versioned policy. Binary fields use explicit base64 or hexadecimal variants; leading zero bytes survive. Structured schemas distinguish missing, null and present; reject duplicate keys before ordering. A new canonical map schema may sort unique UTF-8 key bytes lexicographically; this is not authority to change existing JSON or commitment ordering. Field framing must be unambiguous: a schema must specify length framing or an unambiguous grammar before activation. No generic concatenation of variable-length fields is a valid commitment schema.

## 4. Digest boundary
A digest binds algorithm identity and bytes. SHA-256 uses a reviewed implementation and standard output; incremental hashing must equal one-shot hashing for every partition. An interrupted stream is a failure. A matching digest establishes byte equality evidence under the selected algorithm, not signer identity, authorization or financial validity. Ledger-core owns commitment framing, history and proof semantics; Common must not recreate them.

## 5. Failure and resource model
Reject malformed encoding, unsupported versions, duplicate fields, invalid UTF-8, invalid padding and exhausted budgets with distinct typed failures. Do not emit successful partial bytes or substitute default zero. Streaming output must be staged or explicitly marked incomplete until finalization. Diagnostics identify field category and safe position without disclosing sensitive values.

## 6. Historical compatibility
Keep original bytes, format identifier and provenance together. Re-encoding is a new representation, never a substitute for historical digest verification. Historical rounding or numeric ambiguity must be explicitly reported. Existing six-decimal journal interchange and historical ledger schemas remain unchanged until approved migration. No new grammar is activated merely by this specification.

## 7. Conformance vectors
| Case | Expected result |
|---|---|
| Decimal 001.2300 via permissive exact parser | New value-canonical bytes `1.23`; strict canonical decoder rejects original lexeme |
| Decimal -0.00 | Canonical `0`; historical bytes retained if applicable |
| Decimal 0.0000001 | Exact canonical bytes, no truncation |
| Integer -1 | Distinct from `1` |
| Hex 00ff | Bytes 0x00, 0xff |
| Duplicate structured amount key | Rejection |
| Missing vs null vs zero | Three distinct states |
| SHA-256 empty input | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
| Interrupted stream | No successful digest |
| Unknown version | Unsupported-format failure |

Independent conformance must verify exact byte vectors, partition invariance, malformed inputs, bounded resource failure and cross-platform reproducibility. Actual test execution and source-level verification remain pending.


## Batch 53 — Foundational integrity

FI-01 and FI-07 require streaming digest compatibility, explicit encoding version and historical golden vectors; encoding and digest ownership remain distinct.


## Batch 68 — Interoperability
IC-01/03/05/09/11 add explicit schema tuple negotiation, critical extension handling and original-byte digest preservation. No historical grammar change. See `assurance/INTEROPERABILITY-QUALIFICATION.md` (relative to Common root).

## Batch 123 — Lossless Wire representation qualification

Fresh complete source: `rust/crates/common/src/document_money.rs`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`. Numeric exchange rates pass through as_f64 and to_string; unsupported types and empty strings become absent. Null and missing are also absent. Positive-rate validation exists and must be preserved. Currency normalization is trim/uppercase, not identity validation. This is a Common boundary helper, not a fresh inspection of Wire itself. Batch 122 money.rs evidence remains applicable.

### Normative proposal

Wire owns schema-specific decoding and canonical external bytes; Common owns reusable decimal/integer/text primitives and Money semantics. Preserve exact numeric lexemes before generic JSON conversion, or require decimal strings on new authoritative schemas. Reject malformed types, duplicate object keys, nonfinite tokens and unsupported schema editions. Distinguish missing, null, invalid and explicit zero; optional null policy must be schema-defined. Preserve six-place boundary where explicitly required, never silently truncate higher precision: reject or explicitly quantise under approved policy with residual evidence. Rate precision is independently specified. Preserve original committed bytes and schema edition; canonicalization of new records must not rewrite historical commitments. Canonical decimal rules must define sign, zero, exponent, trailing zeros and scale semantics; numeric equality does not imply byte equality. Require explicit field ordering, UTF-8 and normalization policy, framing and version binding. Never normalize identifiers merely because presentation text can be normalized. Unknown fields must follow edition-specific reject/preserve rules. Bound input bytes, nesting, exponent and coefficient work through caller budgets before expansion; return typed failure without partial authoritative result. Offline replay uses original schema and reference editions. No reverse dependency from Common to Wire or Ledger Core. No new graph edges or status promotion.

### Acceptance gates

Exact large integer and fractional input; tiny and huge exponents under qualified budgets; negative zero policy; malformed and absent fields distinct; duplicate keys rejected before map collapse; unknown edition rejected; stable canonical bytes across targets; historical commitment unchanged; interrupted decoding no partial posting; resource exhaustion typed; compatibility adapters preserve original evidence. Actual Rust parser features, Wire call sites, canonical byte vectors and offline migration remain unverified.

| Contract | Registered path | Required qualification |
|---|---|---|
| FC-005 | `src/numeric/decimal/canonical.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-032 | `src/monetary/conversion/exact.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-092 | `src/encoding/canonical/decimal.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-093 | `src/encoding/canonical/integer.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-094 | `src/encoding/canonical/ordering.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-095 | `src/encoding/canonical/text.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-096 | `src/encoding/structured/extraction.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-097 | `src/encoding/structured/presence.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-098 | `src/encoding/structured/validation.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-117 | `src/encoding/canonical/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-118 | `src/encoding/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-119 | `src/encoding/structured/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-431 | `tests/encoding/cases.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |

Executed 1210 Python Decimal/JSON assertions: 201 signed values × three scales × two decoding routes, plus four large/exponent lexemes. All passed. This is a restricted reference model, not Rust or canonical byte conformance.


## Batch 146 — Monetary Wire boundary

See `assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md` for fresh document_money.rs evidence, exact decoding, schema-specific quantisation, canonical encoding proposal and 1210 Python reference assertions plus two negative checks. Wire implementation and historical compatibility remain unverified; G2 open.


#### Evidence: `specifications/EXACT-NUMERIC-SEMANTICS.md`

SHA-256: `d0d4d49c75f317de7abebd4509dd3e71fb7798daa2726ab3477b311a0e13e511`

# Exact numerical semantics

Proposed normative design. Controls FC-001–023, CO-01/05 and DA-02–08. No floating-point operations or conversions in the numerical implementation.

## Representation and equality
Represent finite decimals by signed arbitrary precision integer coefficient c and checked scale s, with value c × 10^(-s). Numeric equality ignores redundant trailing zeros; original scale and lexeme are separate evidence when required. Zero has one value identity. Exact rationals use reduced numerator and positive nonzero denominator. Integer and scale operations must detect representation exhaustion. Resource limits are supplied by execution policy, not fixed financial ceilings.

## Arithmetic
Addition aligns scales exactly, multiplication multiplies coefficients and adds scales with checked arithmetic. Division returns an exact rational unless a terminating decimal is representable under the requested representation. A reduced denominator containing only factors 2 and 5 terminates in base ten. Reject division by zero. No implicit quantization. Comparisons use exact arithmetic and must not rely on approximate conversion. A failed operation leaves caller state unchanged.

## Approximation and quantization
An approximation request declares domain, target error, rounding mode, resource budget and algorithm version. Return a decimal estimate and certified enclosing interval, or a typed failure. For a root solver, a sign-changing bracket alone is insufficient without continuity evidence; termination requires a justified enclosure and requested tolerance. Transcendental algorithms require domain checks and rigorous remainder bounds. Quantization to positive quantum q returns rounded value r and exact residual x-r; tie policy is explicit, including negative inputs. No NaN, infinity or default zero sentinel.

## Resource and reproducibility
Check scale alignment and coefficient growth before allocation. Exhaustion, cancellation and nonconvergence are distinct outcomes. Partitioned exact aggregation must equal sequential aggregation. Approximate aggregation must propagate error bounds; order dependence must be documented and controlled. Version algorithms and preserve historical evidence. Do not replace historical wire formats by this specification.

## Acceptance vectors
| Input | Required result |
|---|---|
| 0.1 + 0.2 | 0.3 exactly |
| 1/8 | 0.125 exactly |
| 1/3 | rational 1/3 or explicitly bounded approximation |
| 0/0 | undefined operation |
| -2.5, quantum 1, half-even | -2, residual -0.5 |
| -2.5, quantum 1, half-away | -3, residual 0.5 |
| log(0) | domain failure |
| exp(0) | 1 exactly |
| exhausted budget | failure, no successful partial result |

Independent verification must cover algebraic identities, scale extremes, negative ties, malformed inputs, enclosure validity, deterministic replay and cross-platform exact vectors. Tests and proofs are not yet executed.


## Batch 65 — collective numerical qualification
NC-01–12 in `assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md` extend existing exact numerical and monetary contracts with checked division, precision propagation, resource admission, specialist ownership and independent acceptance vectors. Existing Money remains canonical; legacy zero and float fallbacks require explicit migration. No implementation or D4 evidence; no new dependency edges.


## Batch 69 scalability reconciliation

Exact arithmetic must preflight coefficient and scale growth; approximate reductions require a declared merge topology and error bound. See SP-01,05,09.


## Batch 116 — Generic numerical ownership

Differentiation request binds function/model revision, ordered variables, domain, derivative order, method, precision, step policy and budget. Return value or enclosure, error estimate qualification and evaluation count. Exact symbolic/automatic differentiation where supported; finite differences are approximations, not proof. Reject undefined or nonsmooth points unless a separately typed directional/subgradient contract is requested. Gradient length n; Jacobian m by n; Hessian n by n with symmetry only under appropriate smoothness. Never infer a zero derivative from failed evaluation.

Matrix request binds shape, scalar representation, layout, precision and units supplied by consumer. Checked shape products and allocation; zero-sized shapes explicitly specified. Solve Ax=b with rank, residual, conditioning evidence and method version; distinguish inconsistent, underdetermined, singular, ill-conditioned and exhausted. Do not form inverse by default. LU with pivoting for general square systems, QR for least squares, SVD/rank-revealing methods for rank deficiency, Cholesky only for verified positive definite matrices. Deterministic tie rules and reduction order; no silent regularisation. Regression owns model assumptions and inference, not generic decomposition.

Optimisation request binds objective, feasible domain, constraints, starting point, tolerance and budget. Return feasible candidate with residual and termination reason; distinguish local convergence, global certificate, infeasible, unbounded, invalid and budget exhausted. No claim of global optimality from local stationarity. Preserve exact money at domain boundaries; approximations require explicit quantisation and uncertainty.

## Existing contract refinements
- FC-004 `src/numeric/decimal/arithmetic.rs`: Checked scalar arithmetic; no matrix-specific duplicate arithmetic.
- FC-008 `src/numeric/fractions/rational.rs`: Exact rational reference arithmetic; not mandatory production matrix scalar.
- FC-011 `src/numeric/precision/context.rs`: Precision context includes derivative step and conditioning policy references.
- FC-018 `src/numeric/approximation/error_bounds.rs`: Error bounds distinguish certified enclosure from heuristic estimate.
- FC-019 `src/numeric/approximation/finite.rs`: Reject nonfinite intermediate results explicitly.
- FC-020 `src/numeric/approximation/tolerance.rs`: Separate residual, step, feasibility and conditioning tolerances.
- FC-022 `src/numeric/approximation/solvers.rs`: Scalar root solving remains distinct from linear systems and optimisation.
- FC-320 `src/financial_math/sensitivity/derivatives.rs`: Financial derivative semantics consume proposed generic derivative mechanism; provider unresolved.
- FC-334 `src/statistics/estimation/regression.rs`: Regression consumes proposed matrix mechanisms; inference and model diagnostics remain Statistics-owned.


See assurance/GENERIC-NUMERICAL-OWNERSHIP-QUALIFICATION.md for evidence, proposed unregistered paths and reference checks. No status promotion or new edges.


## Batch 137 — Precision and resource propagation

Indexed 15 candidate tokens from the lexical type inventory; proposed shared precision, enclosure, quantization and budget rules in `assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md`. 18225 Python reference assertions passed; no Rust execution or readiness promotion.


#### Evidence: `specifications/MONETARY-SEMANTICS.md`

SHA-256: `0af494921bef1c3dbdfae8e35a8d2db675d76290a80cbabd79ed1c3d99c6813b`

# Monetary semantics

Proposed normative design. Controls FC-024–041, CO-02/03 and DA-01/04/05/09–11. Common owns the single Money representation and exact monetary primitives; ledger-core owns journal invariants and commitment semantics.

## Value and identity
Money is the canonical exact decimal amount representation. A currency-tagged amount binds that value to a stable currency identity, not merely a display code. Currency reference data includes version, validity, denomination and subdivision evidence. Historical, current, future, non-ISO and nondecimal subdivision systems must be representable without a fixed internal scale. Nonterminating subdivision values use exact rational intermediates until explicit conversion is possible. Do not infer an unknown currency or silently substitute another.

## Operations
Addition, subtraction and comparison require compatible currency identities. Scalar multiplication and division preserve currency; division of compatible amounts yields a dimensionless ratio. Negative values are valid generic Money; ledger-side restrictions belong to ledger-core. Cross-currency conversion requires supplied oriented rate, effective date, source and applicable policy; rate selection and posting authority remain external. Exact conversion precedes explicit quantization; retain original amount, rate, result and residual evidence.

## Allocation
Given amount A and nonnegative weights with positive sum, compute exact shares A*w_i/sum(w). For a quantized allocation, require A to be representable in the declared quantum or return an explicit unallocated residual under an approved policy. Distribute remaining quantum units using deterministic residual ranking and stable unique recipient keys. Negative allocations use sign-symmetric treatment under the declared policy. Zero weights receive zero. Verify exact sum of allocated amounts plus any explicitly retained residual equals A. Reject duplicate keys, invalid weights and infeasible quantum; no silent write-off.

## Boundaries and historical compatibility
Internal values have no fixed two- or six-place scale. The existing six-decimal journal interchange rule remains controlling until formally amended: reject nonzero excess fractional digits at that boundary; lossless trailing-zero normalization is permitted only by the applicable format. Quantization is a separate authorized operation, not automatic posting repair. Preserve original historical bytes, identity, denomination, rounding policy and version. No float fallback, silent truncation or default zero. Resource exhaustion is a typed failure, not a monetary ceiling.

## Acceptance vectors
| Case | Required result |
|---|---|
| USD 1 + EUR 1 | incompatible currency failure |
| 0.0000001 internally | exact value retained |
| 0.0000001 at six-place journal boundary | rejection |
| 0.01 split among three equal weights, quantum 0.01 | one stable recipient gets 0.01; others zero |
| -0.01 same allocation | sign-symmetric conserved result |
| 1/3 monetary scalar division | exact rational intermediate |
| all weights zero | invalid allocation |
| reused historical currency code | distinct identities |
| missing exchange rate | explicit failure |

Conformance requires permutation invariance by recipient key, exact conservation, historical replay, currency incompatibility rejection and boundary tests. No ledger posting, authorization, database writes or market observation selection is implemented by this specification.


## Batch 65 — collective numerical qualification
NC-01–12 in `assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md` extend existing exact numerical and monetary contracts with checked division, precision propagation, resource admission, specialist ownership and independent acceptance vectors. Existing Money remains canonical; legacy zero and float fallbacks require explicit migration. No implementation or D4 evidence; no new dependency edges.


## Batch 68 — Interoperability
IC-02 requires exact decimal interchange, distinct scale evidence and rejection at the six-place journal boundary rather than implicit rounding. See `assurance/INTEROPERABILITY-QUALIFICATION.md` (relative to Common root).


## Batch 72 policy qualification
CP-02 separates display, calculation and journal precision; unknown currency must not default. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.

## Batch 122 — Exact Money correctness qualification

Fresh source: `rust/crates/common/src/money.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`, opening 23,000 characters including all arithmetic implementations and most tests. Preserve BigDecimal-backed Money and exact string serialization. Existing tests were read, not run.

### Concrete counterexamples

- Weighted allocation of 2 minor units across three equal weights: each share 2/3 rounds to 1; sum 3, leftover -1. The loop adds 1 to a part and subtracts 1 from leftover, moving away from zero indefinitely. Do not execute this unbounded loop. Negative 1 across three equal weights similarly starts with leftover -1.
- All-zero weights: 3 minor units across two recipients yields rounded base 2, spare -1; the bounded loop increments both parts, yielding 3+3=6 instead of 3. Negative weights are silently clamped and empty weights return empty even for nonzero amount.
- `over` and `ratio_pct` return zero on zero denominator; `Div` directly delegates to BigDecimal with no local guard. Exact dependency failure behaviour not tested. `over` rounds to 34 decimal places, not 34 significant digits; upstream division precision must also be qualified.
- `from_json` and `amount_of` use `as_f64().unwrap_or(0.0)`; null and missing become zero. Deserialize takes a different numeric path; exact lexical preservation depends on parser configuration. Preserve strict strings, isolate legacy input, do not silently reinterpret persisted records.
- `round` clamps negative scale to zero; `pow10` loops by scale; exponent and precision resource limits require explicit caller budgets, checked arithmetic and typed failure. Arbitrary precision is not infinite memory.

### Proposed checked allocation contract

Quantise once under explicit currency quantum and rounding policy, return quantisation residual separately. Convert target to integer quantum count. Reject negative weights, duplicate recipient IDs, empty nonzero allocation and all-zero weights unless an explicit equal-weight policy is selected. Use absolute target, exact rational quotas, integer floors, and distribute the bounded remainder by descending fractional remainder with stable recipient identity tie-break. Restore sign. Zero-weight recipients receive zero. Complexity O(n log n) comparisons, O(n) storage, subject to operand size and budget. No loop proportional to monetary magnitude. Require exact sum, sign symmetry, quota error less than one quantum and deterministic ordering. Reference test uses positional keys only; stable-ID permutation and resource failures remain pending.

### Interface and failure semantics

Checked arithmetic returns typed errors for invalid scale, undefined operation, budget exhaustion and incompatible currency context. Nonterminating division returns exact rational or explicitly rounded result with residual/enclosure; no implicit 34-place policy. Currency owns denomination, numerical foundation owns generic arithmetic, Money owns amount semantics, Wire owns lexical decoding, Accounting owns recognition, Ledger Core owns commitment. Preserve historical encoding and migrate call sites before retiring unchecked operators. No new edges or status promotions.

### Registered Money contract scope

| ID | Path | Qualification |
|---|---|---|
| FC-024 | `src/monetary/representation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-031 | `src/monetary/arithmetic/division.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-032 | `src/monetary/conversion/exact.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-035 | `src/monetary/allocation/proportional.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-036 | `src/monetary/allocation/weighted.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-037 | `src/monetary/allocation/remainder.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-039 | `src/monetary/validation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-041 | `src/monetary/validation/scale.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |

Executed 13776 exact Fraction allocation cases (1–4 recipients, weights 0–3 excluding all-zero, targets −20…20), four invariant assertions per case plus internal remainder bound. All passed. This is a synthetic reference algorithm, not a Rust test or proof of arbitrary resource behaviour. All 187 incomplete contracts retain status.


## Batch 145 — Signed allocation

See `assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md` for exact quota algorithm, proof, policy, complexity and 13776 executed Python reference cases. Rust and consumer qualification pending; G2 open.


#### Evidence: `specifications/RESOURCE-AND-FAILURE-MODEL.md`

SHA-256: `a3067dc7770bf53667fe36371516d3efcdaec9a85983bd166a784bc2c4be6c22`

# Resource and failure model

Status: proposed normative design; no implementation evidence. Applies to every Common component and FC-001–487. Common supplies local computational controls, not runtime scheduling, database rollback or ledger finality.

## RFM-01 — Budget contract
A caller supplies a versioned budget of work units, maximum live bytes, maximum input bytes, precision/scale growth and cancellation capability. Units and accounting method are explicit per algorithm. No universal business amount, currency count or transaction cap is introduced. Reject negative or unrepresentable budgets. Check before allocation, expansion, parsing or iteration; checked counters cannot wrap. A zero budget permits only explicitly zero-cost operations. Host allocation failure may be unrecoverable; never promise recovery from process termination.

## RFM-02 — Numerical growth
Estimate coefficient and exponent growth conservatively before multiplication, exponentiation, alignment or rational denominator expansion. A small encoded exponent can imply huge expanded storage. Reject expansion exceeding supplied budget without converting to binary floats or rounding silently. Exact results are exact; approximations carry method edition, interval and termination reason. No result is certified merely because successive iterates agree.

## RFM-03 — Streaming and cancellation
A streaming operation consumes bounded chunks with explicit framing and cumulative accounting. Check cancellation at deterministic work boundaries; cancellation is distinct from invalid input and exhaustion. Do not publish a digest, aggregate or complete parse until finalization validates the entire input. A resumable checkpoint binds algorithm edition, input prefix digest, cursor, state and consumed budget; resume rejects mismatched inputs. A checkpoint is not a financial commitment receipt.

## RFM-04 — Failure atomicity
Pure operations return a value or typed failure. Mutable accumulators stage changes and publish only after validation; failed update leaves prior state unchanged. Partial results are separately typed, explicitly incomplete, and cannot be converted to successful financial values without completion. External durable rollback and uncertain transaction resolution belong to Database and application orchestration.

## RFM-05 — Concurrency and isolation
Immutable inputs may be shared; mutable state has explicit exclusive ownership or reviewed synchronization. Partitioned work must preserve exact mathematical result and stable reduction order where approximation is order-sensitive. Child budgets cannot collectively exceed parent budget; reservations and release are checked. No hidden global mutable precision, random seed or locale. Runtime owns scheduling and admission.

## RFM-06 — Failure taxonomy
Distinguish invalid input, incompatible identity, unsupported version, missing evidence, ambiguity, domain error, nonconvergence, precision insufficiency, resource exhaustion, cancellation and internal invariant violation. Preserve safe context and causal category without exposing monetary payloads, secrets or identifiers in diagnostics. Retry only with explicit changed conditions; no automatic downgrade to a weaker algorithm.

## RFM-07 — Acceptance matrix
| Case | Expected |
|---|---|
| Huge exponent under small budget | Exhaustion before expansion |
| Failed accumulator update | Prior value unchanged |
| Cancelled digest | No final digest |
| Resume with different prefix | Reject |
| Child budget sum exceeds parent | Reject reservation |
| Solver reaches work limit | Nonconvergence/exhaustion, no certified root |
| Exact result beyond wire scale | Preserve internally; explicit boundary rejection |
| Unknown algorithm edition | Unsupported, no fallback |

## RFM-08 — Qualification
Exercise boundary budgets, injected allocation refusal where recoverable, cancellation at each work boundary, malformed streams, adversarial exponents and parallel partitioning. Record peak resource use and deterministic work counts independently of wall-clock timing. No production readiness claim until executable tests and target-platform measurements pass. Preserve historical semantics and all existing Common contracts.


## Batch 69 scalability reconciliation

Budget estimates cover input, scratch and output independently; cancellation is cooperative and exhaustion never returns a fabricated result. See SP-01,02,09,10.


## Batch 70 — concurrency reconciliation

Partition failure must not publish a complete result. Checkpoint state binds input digest and algorithm version; runtime owns retry and cancellation.

See `assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` for acceptance and evidence.


## Batch 71 — Operational diagnostics
Budget exhaustion and nonfinite results must be explicit typed outcomes. Diagnostic payload budgets must be independently configurable; never truncate financial values to fit telemetry. See `OBSERVABILITY-DIAGNOSTICS-QUALIFICATION.md`.


## Batch 72 policy qualification
CP-07 requires caller budgets and typed exhaustion without silent precision reduction. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.


## Batch 136 — Shared error propagation

Indexed 27 extracted error-family tokens with their referencing contracts and proposed ownership; see `assurance/SHARED-ERROR-PROPAGATION-QUALIFICATION.md`. Typed causes, explicit mathematical outcomes, resource exhaustion and compatibility mapping required. No semantic admission or compilation.


## Batch 137 — Precision and resource propagation

Indexed 15 candidate tokens from the lexical type inventory; proposed shared precision, enclosure, quantization and budget rules in `assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md`. 18225 Python reference assertions passed; no Rust execution or readiness promotion.


## Batch 147 — Undefined arithmetic and fallback elimination

Twelve interface groups reconciled in `assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md`; fresh currencies.rs evidence and inherited source findings separated. Strict failure and optional absence contracts, migration and acceptance vectors proposed. No implementation or readiness promotion.


## Batch 150 — Shared error and resource contracts

Ten canonical anchors refined in `assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md`; proposed single budget owner FC-102, checked reservations and joins, explicit cancellation and typed causes. Python integer model: 1771 conservation cases and 105 refusal predicate checks passed. No Rust or fresh source verification; no gate closure or new edges.


## Batch 176 — G6 operational assurance

See `common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md`. Ten existing contracts qualified for proposed Rust acceptance; fresh pinned hash.rs confirms full input copying and unchecked bit length. Reuse FC-102 and RFM-01–08. No execution, dependency admission or gate closure.

