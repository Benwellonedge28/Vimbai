# Batch 189 — Collective implementation handover

Design-only handover. Source baseline inherited; refresh repository HEAD and obtain implementation approval before editing. All seven gates remain open. The following index was mechanically matched to the 487 canonical paths and 15 disjoint candidates; it does not certify semantic completeness.

## Digest-bound work-package documents

| Document | Count | SHA-256 |
|---|---:|---|
| `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 60 | `fc1e13178bfc5ca4943719eee246ef6bf27953ac356c025d4082a0580c1137d3` |
| `common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 53 | `f0783ad92da399a03f63e60ec6f5fdac36a92baab5c75f0bc0e728f0a7e3e0f9` |
| `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 54 | `de98e8f1c305192b3b586f2864df726008c694db13b8f3ba21b13935f9308ea4` |
| `common/rust/crates/common/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 62 | `972de2775b45420badebcc8956037a3d3d2fdd89758418ad15dfe55c4ed03f4a` |
| `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 41 | `c91ff25429a0489ba357eaf9aa5d2eb0514101636722952e1fe71123661c858a` |
| `common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 38 | `422d0292b4af79fd648fc6865d10ebc1b5d9ac5a939f4fa3e970d5bc6b46f400` |
| `common/rust/crates/common/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 41 | `88ea27344ecede43ae20549cf6909a75beca2c8703585f5c537b2d06a6485067` |
| `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 51 | `c8b627686d0cfd409d39ff3c61a105b787f237a41159c1a57f2ba9871b2ce695` |
| `common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 87 | `175ca850e9308eb9bf5a2ae903443c16b62ee1f204e75e4815a6c7cb4520158c` |
| `common/rust/crates/common/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md` | 15 | `84255dbc1b9482cf85c0cccf25a8ff91bc85ae5ad0787f39791b818d75947895` |

## Provider qualification and handover

| Stage | Required deliverable | Blocker |
|---|---|---|
| Entry | Approved scope, refreshed commit, actual workspace graph and existing consumer inventory | Stale baseline or unapproved edit |
| Shared foundations | Single type identity, typed errors, exact numeric and resource contracts | Conflicting signatures or unqualified provider |
| Money and wire | Existing Money identity, signed allocation, lossless parsing and explicit quantisation | Silent defaults, residual loss or historical byte mutation |
| Reference foundations | Edition-qualified identities, calendar and unit semantics | Missing reference evidence |
| Quantitative specialists | Qualified methods and independent conformance vectors | Unbounded error or fabricated result |
| Compatibility | Consumer-specific migration and historical replay | Unverified imports or cutover |
| Operational assurance | Rust tests, discovery, benchmarks and cancellation evidence | Unexecuted or missing evidence |
| Admission | Independent reviewer and digest-bound G1–G7 decisions | Any open mandatory gate |

Stages are proposed review checkpoints, not a replacement for the actual dependency graph. G6 applies throughout. Candidate extensions require G1 admission before source integration.

## Cross-foundation blockers

Money remains the existing authoritative type; CurrencyAmount composes it. Resolve Enclosure versus Bounded and ScalarFunction ownership before specialist signatures freeze. Six decimal wire boundaries do not constrain internal precision. Separate the 573 provisional and 135 candidate edges from actual Cargo, module, semantic, verification and runtime graphs. All 312 assessed prerequisites remain open until individually evidenced. Preserve historical bytes and require explicit migration editions. No Common-to-Ledger-Core reverse dependency.

## Canonical handover index

| Contract | Path | Work-package document | Baseline wave | Hypothetical wave |
|---|---|---|---:|---:|
| FC-001 | `src/numeric/decimal/representation.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-002 | `src/numeric/decimal/parsing.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-003 | `src/numeric/decimal/comparison.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-005 | `src/numeric/decimal/canonical.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-006 | `src/numeric/integer/checked.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-007 | `src/numeric/integer/conversion.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-008 | `src/numeric/fractions/rational.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-009 | `src/numeric/fractions/ratio.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-010 | `src/numeric/fractions/percentage.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-011 | `src/numeric/precision/context.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-012 | `src/numeric/precision/exactness.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-013 | `src/numeric/precision/representability.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-014 | `src/numeric/precision/scale.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-015 | `src/numeric/rounding/modes.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-016 | `src/numeric/rounding/quantization.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-017 | `src/numeric/rounding/residual.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-019 | `src/numeric/approximation/finite.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-020 | `src/numeric/approximation/tolerance.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-021 | `src/numeric/approximation/interpolation.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-022 | `src/numeric/approximation/solvers.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-023 | `src/numeric/approximation/transcendental.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-024 | `src/monetary/representation/amount.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-025 | `src/monetary/representation/currency_amount.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-026 | `src/monetary/representation/signed_amount.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-027 | `src/monetary/arithmetic/addition.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-031 | `src/monetary/arithmetic/division.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-032 | `src/monetary/conversion/exact.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 7 |
| FC-034 | `src/monetary/conversion/quantized.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-035 | `src/monetary/allocation/proportional.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-036 | `src/monetary/allocation/weighted.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-037 | `src/monetary/allocation/remainder.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 7 |
| FC-039 | `src/monetary/validation/amount.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-041 | `src/monetary/validation/scale.rs` | `NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-042 | `src/foundation/types.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 3 |
| FC-043 | `src/foundation/semantics.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 3 |
| FC-044 | `src/foundation/invariants.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-045 | `src/foundation/capabilities.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 4 |
| FC-046 | `src/errors/arithmetic.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-047 | `src/errors/compatibility.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-048 | `src/errors/conversion.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-049 | `src/errors/representation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-050 | `src/errors/resource.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-051 | `src/errors/temporal.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-052 | `src/errors/validation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-053 | `src/primitives/identifiers/representation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-054 | `src/primitives/identifiers/namespace.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-055 | `src/primitives/identifiers/parsing.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-056 | `src/primitives/identifiers/validation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-057 | `src/primitives/identifiers/generation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-058 | `src/primitives/versions/representation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-059 | `src/primitives/versions/comparison.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-060 | `src/primitives/versions/progression.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-061 | `src/primitives/sequences/representation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-062 | `src/primitives/sequences/progression.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-064 | `src/primitives/ranges/bounds.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-065 | `src/primitives/ranges/intervals.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-066 | `src/primitives/values/comparison.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 5 |
| FC-067 | `src/primitives/values/presence.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-068 | `src/primitives/values/typed_value.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 4 |
| FC-069 | `src/accumulation/sum.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 4 |
| FC-070 | `src/accumulation/incremental.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 5 |
| FC-071 | `src/accumulation/keyed.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 6 |
| FC-072 | `src/accumulation/merge.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 5 |
| FC-073 | `src/accumulation/ordered.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-074 | `src/accumulation/signed_movement.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 5 |
| FC-075 | `src/temporal/civil_date.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-076 | `src/temporal/instant.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-077 | `src/temporal/duration.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 3 |
| FC-078 | `src/temporal/offset.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-079 | `src/temporal/interval.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-080 | `src/temporal/parsing.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-081 | `src/temporal/clocks/contract.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 4 |
| FC-082 | `src/temporal/clocks/supplied.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 5 |
| FC-083 | `src/temporal/clocks/system.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 5 |
| FC-084 | `src/cryptography/digest/algorithm.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-085 | `src/cryptography/digest/representation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-086 | `src/cryptography/digest/validation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-087 | `src/cryptography/hashing/sha256.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-088 | `src/cryptography/hashing/streaming.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-089 | `src/cryptography/hashing/verification.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-090 | `src/encoding/binary/base64.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-092 | `src/encoding/canonical/decimal.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-093 | `src/encoding/canonical/integer.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-094 | `src/encoding/canonical/ordering.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-095 | `src/encoding/canonical/text.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-096 | `src/encoding/structured/extraction.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-097 | `src/encoding/structured/presence.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-098 | `src/encoding/structured/validation.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-099 | `src/validation/numeric.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-100 | `src/validation/presence.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-101 | `src/validation/range.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-102 | `src/validation/resource_budget.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-103 | `src/validation/text.rs` | `FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-104 | `src/compatibility/deprecated_exports.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-105 | `src/compatibility/legacy_decimal.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-107 | `src/compatibility/legacy_identifier.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-108 | `src/compatibility/legacy_payload.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-109 | `src/compatibility/legacy_rounding.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-111 | `src/accumulation/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 7 |
| FC-112 | `src/compatibility/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 7 |
| FC-113 | `src/cryptography/digest/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-114 | `src/cryptography/hashing/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 7 |
| FC-115 | `src/cryptography/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 8 | 8 |
| FC-116 | `src/encoding/binary/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-117 | `src/encoding/canonical/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-118 | `src/encoding/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 7 |
| FC-119 | `src/encoding/structured/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-120 | `src/errors/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-121 | `src/foundation/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 5 |
| FC-122 | `src/monetary/allocation/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 8 | 8 |
| FC-123 | `src/monetary/arithmetic/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 7 |
| FC-124 | `src/monetary/conversion/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 8 | 8 |
| FC-125 | `src/monetary/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 9 | 9 |
| FC-126 | `src/monetary/representation/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-127 | `src/monetary/validation/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-128 | `src/numeric/approximation/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 7 |
| FC-129 | `src/numeric/decimal/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-130 | `src/numeric/fractions/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-131 | `src/numeric/integer/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-132 | `src/numeric/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 8 | 8 |
| FC-133 | `src/numeric/precision/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-134 | `src/numeric/rounding/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-135 | `src/primitives/identifiers/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-136 | `src/primitives/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 7 |
| FC-137 | `src/primitives/ranges/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-138 | `src/primitives/sequences/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-139 | `src/primitives/values/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 6 |
| FC-140 | `src/primitives/versions/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-141 | `src/temporal/clocks/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 6 |
| FC-142 | `src/temporal/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 7 |
| FC-143 | `src/validation/mod.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-144 | `src/clock.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 7 |
| FC-145 | `src/currencies.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 13 |
| FC-146 | `src/iso_currencies.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 13 |
| FC-147 | `src/dates.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 12 |
| FC-148 | `src/document_money.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-149 | `src/fx.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 13 |
| FC-150 | `src/hash.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 9 |
| FC-151 | `src/ids.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-152 | `src/ledger.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-153 | `src/money.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-154 | `src/normal.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-155 | `src/numbers.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-156 | `src/lib.rs` | `COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-157 | `src/currency/compatibility/legacy.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-158 | `src/currency/compatibility/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 11 |
| FC-159 | `src/currency/conversion/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-160 | `src/currency/conversion/rates.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-161 | `src/currency/conversion/redenomination.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-162 | `src/currency/conversion/rounding.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 9 |
| FC-163 | `src/currency/denomination/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-164 | `src/currency/denomination/subdivision.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-165 | `src/currency/identity/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-166 | `src/currency/identity/registry.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-167 | `src/currency/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 12 |
| FC-168 | `src/units/conversion/affine.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-169 | `src/units/conversion/contextual.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-170 | `src/units/conversion/linear.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-171 | `src/units/conversion/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 11 |
| FC-172 | `src/units/dimensions/algebra.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-173 | `src/units/dimensions/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-174 | `src/units/identity/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-175 | `src/units/identity/registry.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-176 | `src/units/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 12 |
| FC-177 | `src/units/quantities/allocation.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-178 | `src/units/quantities/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-179 | `src/calendar/business/adjustment.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 9 |
| FC-180 | `src/calendar/business/editions.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-181 | `src/calendar/business/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 10 |
| FC-182 | `src/calendar/civil/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-183 | `src/calendar/civil/validation.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-184 | `src/calendar/compatibility/legacy.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-185 | `src/calendar/compatibility/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-186 | `src/calendar/day_count/conventions.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 6 |
| FC-187 | `src/calendar/day_count/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 7 |
| FC-188 | `src/calendar/intervals/boundaries.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 5 |
| FC-189 | `src/calendar/intervals/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 6 |
| FC-190 | `src/calendar/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 11 |
| FC-191 | `src/calendar/temporal/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 4 |
| FC-192 | `src/calendar/temporal/zones.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 3 |
| FC-193 | `src/jurisdiction/applicability/context.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 11 |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-196 | `src/jurisdiction/authority/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 11 |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 12 |
| FC-199 | `src/jurisdiction/identity/authority.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-200 | `src/jurisdiction/identity/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-201 | `src/jurisdiction/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 13 |
| FC-202 | `src/jurisdiction/registry/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 11 |
| FC-203 | `src/jurisdiction/registry/validation.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-204 | `src/jurisdiction/territory/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-207 | `src/jurisdiction/validity/mod.rs` | `REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-208 | `src/classification/codes/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 8 |
| FC-209 | `src/classification/codes/validation.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-210 | `src/classification/concepts/hierarchy.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-211 | `src/classification/concepts/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-212 | `src/classification/extensions/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-213 | `src/classification/extensions/namespaces.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-214 | `src/classification/history/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-215 | `src/classification/history/retirement.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-216 | `src/classification/labels/localisation.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-217 | `src/classification/labels/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-218 | `src/classification/mappings/crosswalk.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-219 | `src/classification/mappings/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-220 | `src/classification/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 9 |
| FC-221 | `src/classification/schemes/identity.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-222 | `src/classification/schemes/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 9 |
| FC-224 | `src/standards/adoption/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 10 |
| FC-225 | `src/standards/editions/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 9 |
| FC-226 | `src/standards/editions/validity.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 8 |
| FC-227 | `src/standards/identity/issuers.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-228 | `src/standards/identity/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-229 | `src/standards/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 12 |
| FC-230 | `src/standards/policy/evidence.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 10 |
| FC-231 | `src/standards/policy/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 11 |
| FC-232 | `src/standards/provisions/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 10 |
| FC-233 | `src/standards/provisions/references.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 9 |
| FC-234 | `src/standards/registry/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 11 |
| FC-235 | `src/standards/registry/validation.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 10 |
| FC-236 | `src/standards/relationships/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 10 |
| FC-237 | `src/standards/relationships/supersession.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 9 |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-240 | `src/internationalisation/currency/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 10 |
| FC-241 | `src/internationalisation/currency/presentation.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 9 |
| FC-242 | `src/internationalisation/dates/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-243 | `src/internationalisation/dates/presentation.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-244 | `src/internationalisation/locale/identity.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-245 | `src/internationalisation/locale/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-246 | `src/internationalisation/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 11 |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-248 | `src/internationalisation/numbers/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-250 | `src/internationalisation/text/direction.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-251 | `src/internationalisation/text/messages.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-252 | `src/internationalisation/text/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 8 |
| FC-253 | `src/commodities/delivery/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-254 | `src/commodities/delivery/reference.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-255 | `src/commodities/grades/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-256 | `src/commodities/grades/specifications.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-257 | `src/commodities/history/mapping.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-258 | `src/commodities/history/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-259 | `src/commodities/identity/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-260 | `src/commodities/identity/registry.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-261 | `src/commodities/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 16 |
| FC-262 | `src/commodities/pricing/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 15 |
| FC-263 | `src/commodities/pricing/reference.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-264 | `src/commodities/quality/evidence.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-265 | `src/commodities/quality/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 15 |
| FC-266 | `src/commodities/quantity/basis.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 13 |
| FC-267 | `src/commodities/quantity/mod.rs` | `CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 14 |
| FC-268 | `src/contracts/amendments/lineage.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-269 | `src/contracts/amendments/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-270 | `src/contracts/evidence/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-271 | `src/contracts/evidence/validation.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-272 | `src/contracts/identity/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-273 | `src/contracts/identity/revisions.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-274 | `src/contracts/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 15 |
| FC-275 | `src/contracts/terms/consideration.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 13 |
| FC-276 | `src/contracts/terms/contingencies.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-277 | `src/contracts/terms/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-278 | `src/contracts/terms/rights.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-279 | `src/contracts/terms/schedules.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 12 |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 10 |
| FC-281 | `src/financial_instruments/classification/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 11 |
| FC-282 | `src/financial_instruments/history/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-283 | `src/financial_instruments/history/revisions.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-284 | `src/financial_instruments/identity/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-285 | `src/financial_instruments/identity/registry.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-286 | `src/financial_instruments/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 18 |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 16 |
| FC-288 | `src/financial_instruments/terms/collective.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 16 |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 16 |
| FC-290 | `src/financial_instruments/terms/debt.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 16 |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 16 |
| FC-292 | `src/financial_instruments/terms/equity.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 16 |
| FC-293 | `src/financial_instruments/terms/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 17 |
| FC-294 | `src/economic_events/effects/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-295 | `src/economic_events/effects/references.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-296 | `src/economic_events/evidence/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 10 |
| FC-297 | `src/economic_events/evidence/provenance.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 9 |
| FC-298 | `src/economic_events/facts/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-299 | `src/economic_events/facts/resources.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-300 | `src/economic_events/identity/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-301 | `src/economic_events/identity/occurrence.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 5 |
| FC-302 | `src/economic_events/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 15 |
| FC-303 | `src/economic_events/relationships/causality.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 6 |
| FC-304 | `src/economic_events/relationships/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 7 |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 10 |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 11 |
| FC-307 | `src/economic_events/temporal/mod.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | `INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 15 |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-311 | `src/financial_math/curves/interpolation.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-312 | `src/financial_math/curves/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-313 | `src/financial_math/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 17 |
| FC-314 | `src/financial_math/rates/conventions.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 12 |
| FC-315 | `src/financial_math/rates/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-316 | `src/financial_math/results/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 10 |
| FC-317 | `src/financial_math/results/quantisation.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 9 |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-319 | `src/financial_math/schedules/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-322 | `src/financial_math/solvers/irr.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 15 |
| FC-323 | `src/financial_math/solvers/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 16 |
| FC-324 | `src/financial_math/time_value/discounting.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-325 | `src/financial_math/time_value/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-326 | `src/statistics/aggregation/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 9 |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 8 |
| FC-328 | `src/statistics/descriptive/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-329 | `src/statistics/descriptive/moments.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-330 | `src/statistics/distributions/continuous.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 8 |
| FC-331 | `src/statistics/distributions/discrete.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 4 |
| FC-332 | `src/statistics/distributions/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 9 |
| FC-333 | `src/statistics/estimation/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 10 |
| FC-334 | `src/statistics/estimation/regression.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-335 | `src/statistics/forecasting/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 13 |
| FC-336 | `src/statistics/forecasting/time_series.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 12 |
| FC-337 | `src/statistics/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 14 |
| FC-338 | `src/statistics/probability/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 4 |
| FC-339 | `src/statistics/probability/weights.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 3 |
| FC-340 | `src/statistics/ranking/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 5 |
| FC-341 | `src/statistics/ranking/quantiles.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 4 |
| FC-342 | `src/statistics/sampling/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 5 |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 4 |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 8 |
| FC-345 | `src/statistics/uncertainty/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 9 |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 15 |
| FC-347 | `src/actuarial/annuities/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 16 |
| FC-348 | `src/actuarial/assumptions/editions.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 12 |
| FC-349 | `src/actuarial/assumptions/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 16 |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 17 |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 15 |
| FC-353 | `src/actuarial/experience/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 16 |
| FC-354 | `src/actuarial/life_tables/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-355 | `src/actuarial/life_tables/validation.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-356 | `src/actuarial/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 8 | 20 |
| FC-357 | `src/actuarial/models/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 18 |
| FC-358 | `src/actuarial/models/projection.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 17 |
| FC-359 | `src/actuarial/results/assurance.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 6 | 18 |
| FC-360 | `src/actuarial/results/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 7 | 19 |
| FC-361 | `src/actuarial/survival/mod.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 15 |
| FC-362 | `src/actuarial/survival/transitions.rs` | `FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-363 | `src/market_data/curves/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 21 |
| FC-364 | `src/market_data/curves/observations.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 20 |
| FC-365 | `src/market_data/datasets/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 22 |
| FC-366 | `src/market_data/datasets/portability.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 21 |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 13 |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 14 |
| FC-369 | `src/market_data/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 23 |
| FC-370 | `src/market_data/observations/identity.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 19 |
| FC-371 | `src/market_data/observations/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 20 |
| FC-372 | `src/market_data/observations/time.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 12 |
| FC-373 | `src/market_data/quality/eligibility.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 14 |
| FC-374 | `src/market_data/quality/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 15 |
| FC-375 | `src/market_data/quotes/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 14 |
| FC-376 | `src/market_data/quotes/normalisation.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 13 |
| FC-377 | `src/market_data/selection/evidence.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 21 |
| FC-378 | `src/market_data/selection/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 22 |
| FC-379 | `src/market_data/series/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 21 |
| FC-380 | `src/market_data/series/revisions.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 20 |
| FC-381 | `src/valuation/approaches/cost.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 25 |
| FC-382 | `src/valuation/approaches/income.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 25 |
| FC-383 | `src/valuation/approaches/market.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 25 |
| FC-384 | `src/valuation/approaches/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 26 |
| FC-385 | `src/valuation/history/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 26 |
| FC-386 | `src/valuation/history/reproduction.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 25 |
| FC-387 | `src/valuation/inputs/evidence.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 24 |
| FC-388 | `src/valuation/inputs/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 25 |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 25 |
| FC-390 | `src/valuation/measurement/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 4 | 27 |
| FC-391 | `src/valuation/measurement/recoverable.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 26 |
| FC-392 | `src/valuation/methods/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 14 |
| FC-393 | `src/valuation/methods/registry.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 13 |
| FC-394 | `src/valuation/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 5 | 28 |
| FC-395 | `src/valuation/pricing/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 26 |
| FC-396 | `src/valuation/pricing/options.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 25 |
| FC-397 | `src/valuation/results/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 11 |
| FC-398 | `src/valuation/results/quantisation.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 10 |
| FC-399 | `src/valuation/uncertainty/mod.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 3 | 16 |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | `MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 15 |
| FC-401 | `COMMON-DESIGN.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-402 | `Cargo.toml` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-403 | `benches/accumulation.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-404 | `benches/allocation.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-405 | `benches/encoding.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-406 | `benches/hashing.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-407 | `benches/identifiers.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-408 | `benches/monetary.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-409 | `benches/numerical.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-411 | `examples/exact_money.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-416 | `test_vectors/arithmetic/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-417 | `test_vectors/compatibility/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-418 | `test_vectors/cryptographic/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-419 | `test_vectors/manifest.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-420 | `test_vectors/monetary/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-421 | `test_vectors/temporal/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-422 | `tests/allocation/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-423 | `tests/arithmetic/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-424 | `tests/compatibility/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-425 | `tests/concurrency/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-426 | `tests/conformance.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-427 | `tests/conformance/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-428 | `tests/cross_component.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-429 | `tests/cryptography/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-430 | `tests/determinism/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-431 | `tests/encoding/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-432 | `tests/identifiers/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-433 | `tests/monetary/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-434 | `tests/precision/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-435 | `tests/properties/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-436 | `tests/resource_limits/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-437 | `tests/secret.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-438 | `tests/specialists.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 2 | 2 |
| FC-439 | `tests/temporal/cases.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-441 | `test_vectors/currency/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-442 | `tests/currency/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-445 | `tests/financial_instruments/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-447 | `test_vectors/units/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-448 | `tests/units/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-450 | `test_vectors/commodities/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-451 | `tests/commodities/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-454 | `tests/jurisdiction/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-456 | `test_vectors/calendar/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-457 | `tests/calendar/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-459 | `test_vectors/classification/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-460 | `tests/classification/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-462 | `test_vectors/standards/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-463 | `tests/standards/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-465 | `test_vectors/market_data/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-466 | `tests/market_data/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-468 | `test_vectors/valuation/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-469 | `tests/valuation/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-471 | `test_vectors/financial_math/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-472 | `tests/financial_math/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-474 | `test_vectors/actuarial/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-475 | `tests/actuarial/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-477 | `test_vectors/economic_events/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-478 | `tests/economic_events/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-480 | `test_vectors/contracts/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-481 | `tests/contracts/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-483 | `test_vectors/statistics/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-484 | `tests/statistics/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-486 | `test_vectors/internationalisation/vectors.json` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |
| FC-487 | `tests/internationalisation/contracts.rs` | `SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` | 1 | 1 |

## Conditional paths (not admitted)

- `src/numeric/differentiation/scalar.rs`
- `src/numeric/differentiation/gradient.rs`
- `src/numeric/differentiation/jacobian.rs`
- `src/numeric/differentiation/hessian.rs`
- `src/numeric/linear_algebra/shape.rs`
- `src/numeric/linear_algebra/matrix.rs`
- `src/numeric/linear_algebra/solve.rs`
- `src/numeric/linear_algebra/decomposition.rs`
- `src/numeric/optimisation/objective.rs`
- `src/numeric/optimisation/constraints.rs`
- `src/numeric/optimisation/termination.rs`
- `src/numeric/differentiation/mod.rs`
- `src/numeric/linear_algebra/mod.rs`
- `src/numeric/optimisation/mod.rs`
- `src/numeric/optimisation/search.rs`

## Evidence record

For each path record actual source commit and blob, approved contract edition, provider symbols and dependency evidence, Rust toolchain/target/features/lockfile digest, fixture digest, commands and discovered/executed/ignored counts, result and log digest, reviewer and decision. Any relevant change invalidates dependent evidence. No source edits or Rust execution occurred in this batch.


## Batch 190 — Repository baseline

See `common/rust/crates/common/assurance/REPOSITORY-BASELINE-IMPLEMENTATION-ENTRY.md`. Refreshed HEAD 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; Common manifest and root blobs unchanged from prior pinned baseline. Complete tree, resolved graph, consumer inventory and Rust baseline execution remain outstanding. No admission or source edits.


## Batch 191 — Tree reconciliation

See `assurance/COMPLETE-REPOSITORY-TREE-RECONCILIATION.md` under Common. Complete pinned tree: 32 files, 18 directories; 16/487 canonical paths present, 471 absent; 16 additional existing specialist design documents preserved by proposed policy. All 15 numerical candidates absent and conditional. Tree evidence supersedes Batch 190 path-presence uncertainty, not source or readiness qualification. No source edits or gate closure.
