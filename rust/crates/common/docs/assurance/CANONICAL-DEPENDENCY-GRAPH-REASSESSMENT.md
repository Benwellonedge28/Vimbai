# Batch 118 — Canonical dependency graph reassessment

Archive-based reconstruction from Batch 60 and 61, independently matched to Batch 97. No fresh repository fetch or Cargo metadata. All 573 edges provisional; classifications below are path-based screening, not verified import types.

## Results

487 nodes; 573 edges; layer sizes [144, 120, 97, 60, 35, 16, 9, 5, 1]; zero cycles by dependency-first elimination and DFS. 135 distinct candidate pairs from Batch 117, 135 absent from baseline, 0 individually cycle-forming if added. Combined additions not qualified.

- Direct module assembly: 232
- Non-Rust consumer evidence: 1
- Non-Rust provider evidence: 5
- Semantic candidate: 335

## Individual edge register

| Consumer | Provider | Source batch | Screening class | Admission gate |
|---|---|---|---|---|
| FC-001 `src/numeric/decimal/representation.rs` | FC-006 `src/numeric/integer/checked.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-002 `src/numeric/decimal/parsing.rs` | FC-001 `src/numeric/decimal/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-003 `src/numeric/decimal/comparison.rs` | FC-001 `src/numeric/decimal/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-004 `src/numeric/decimal/arithmetic.rs` | FC-008 `src/numeric/fractions/rational.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-005 `src/numeric/decimal/canonical.rs` | FC-001 `src/numeric/decimal/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-007 `src/numeric/integer/conversion.rs` | FC-006 `src/numeric/integer/checked.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-008 `src/numeric/fractions/rational.rs` | FC-006 `src/numeric/integer/checked.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-009 `src/numeric/fractions/ratio.rs` | FC-008 `src/numeric/fractions/rational.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-010 `src/numeric/fractions/percentage.rs` | FC-009 `src/numeric/fractions/ratio.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-011 `src/numeric/precision/context.rs` | FC-015 `src/numeric/rounding/modes.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-012 `src/numeric/precision/exactness.rs` | FC-011 `src/numeric/precision/context.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-013 `src/numeric/precision/representability.rs` | FC-008 `src/numeric/fractions/rational.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-014 `src/numeric/precision/scale.rs` | FC-006 `src/numeric/integer/checked.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-016 `src/numeric/rounding/quantization.rs` | FC-015 `src/numeric/rounding/modes.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-017 `src/numeric/rounding/residual.rs` | FC-008 `src/numeric/fractions/rational.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-018 `src/numeric/approximation/error_bounds.rs` | FC-003 `src/numeric/decimal/comparison.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-019 `src/numeric/approximation/finite.rs` | FC-018 `src/numeric/approximation/error_bounds.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-020 `src/numeric/approximation/tolerance.rs` | FC-018 `src/numeric/approximation/error_bounds.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-021 `src/numeric/approximation/interpolation.rs` | FC-008 `src/numeric/fractions/rational.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-022 `src/numeric/approximation/solvers.rs` | FC-020 `src/numeric/approximation/tolerance.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-023 `src/numeric/approximation/transcendental.rs` | FC-018 `src/numeric/approximation/error_bounds.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-024 `src/monetary/representation/amount.rs` | FC-001 `src/numeric/decimal/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-025 `src/monetary/representation/currency_amount.rs` | FC-024 `src/monetary/representation/amount.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-026 `src/monetary/representation/signed_amount.rs` | FC-024 `src/monetary/representation/amount.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-027 `src/monetary/arithmetic/addition.rs` | FC-040 `src/monetary/validation/currency_compatibility.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-028 `src/monetary/arithmetic/subtraction.rs` | FC-040 `src/monetary/validation/currency_compatibility.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-029 `src/monetary/arithmetic/comparison.rs` | FC-040 `src/monetary/validation/currency_compatibility.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-030 `src/monetary/arithmetic/multiplication.rs` | FC-008 `src/numeric/fractions/rational.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-031 `src/monetary/arithmetic/division.rs` | FC-008 `src/numeric/fractions/rational.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-032 `src/monetary/conversion/exact.rs` | FC-013 `src/numeric/precision/representability.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-033 `src/monetary/conversion/loss_detection.rs` | FC-028 `src/monetary/arithmetic/subtraction.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-034 `src/monetary/conversion/quantized.rs` | FC-016 `src/numeric/rounding/quantization.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-035 `src/monetary/allocation/proportional.rs` | FC-037 `src/monetary/allocation/remainder.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-036 `src/monetary/allocation/weighted.rs` | FC-035 `src/monetary/allocation/proportional.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-037 `src/monetary/allocation/remainder.rs` | FC-017 `src/numeric/rounding/residual.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-038 `src/monetary/allocation/reconciliation.rs` | FC-027 `src/monetary/arithmetic/addition.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-039 `src/monetary/validation/amount.rs` | FC-024 `src/monetary/representation/amount.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-040 `src/monetary/validation/currency_compatibility.rs` | FC-025 `src/monetary/representation/currency_amount.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-041 `src/monetary/validation/scale.rs` | FC-014 `src/numeric/precision/scale.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-044 `src/foundation/invariants.rs` | FC-052 `src/errors/validation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-045 `src/foundation/capabilities.rs` | FC-043 `src/foundation/semantics.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-053 `src/primitives/identifiers/representation.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-054 `src/primitives/identifiers/namespace.rs` | FC-052 `src/errors/validation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-055 `src/primitives/identifiers/parsing.rs` | FC-053 `src/primitives/identifiers/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-056 `src/primitives/identifiers/validation.rs` | FC-054 `src/primitives/identifiers/namespace.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-057 `src/primitives/identifiers/generation.rs` | FC-053 `src/primitives/identifiers/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-058 `src/primitives/versions/representation.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-059 `src/primitives/versions/comparison.rs` | FC-058 `src/primitives/versions/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-060 `src/primitives/versions/progression.rs` | FC-058 `src/primitives/versions/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-061 `src/primitives/sequences/representation.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-062 `src/primitives/sequences/progression.rs` | FC-061 `src/primitives/sequences/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-063 `src/primitives/sequences/exhaustion.rs` | FC-061 `src/primitives/sequences/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-064 `src/primitives/ranges/bounds.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-065 `src/primitives/ranges/intervals.rs` | FC-064 `src/primitives/ranges/bounds.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-066 `src/primitives/values/comparison.rs` | FC-068 `src/primitives/values/typed_value.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-067 `src/primitives/values/presence.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-068 `src/primitives/values/typed_value.rs` | FC-042 `src/foundation/types.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-070 `src/accumulation/incremental.rs` | FC-069 `src/accumulation/sum.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-071 `src/accumulation/keyed.rs` | FC-070 `src/accumulation/incremental.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-072 `src/accumulation/merge.rs` | FC-069 `src/accumulation/sum.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-074 `src/accumulation/signed_movement.rs` | FC-069 `src/accumulation/sum.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-075 `src/temporal/civil_date.rs` | FC-051 `src/errors/temporal.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-076 `src/temporal/instant.rs` | FC-051 `src/errors/temporal.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-078 `src/temporal/offset.rs` | FC-051 `src/errors/temporal.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-079 `src/temporal/interval.rs` | FC-065 `src/primitives/ranges/intervals.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-080 `src/temporal/parsing.rs` | FC-076 `src/temporal/instant.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-081 `src/temporal/clocks/contract.rs` | FC-076 `src/temporal/instant.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-082 `src/temporal/clocks/supplied.rs` | FC-081 `src/temporal/clocks/contract.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-083 `src/temporal/clocks/system.rs` | FC-081 `src/temporal/clocks/contract.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-084 `src/cryptography/digest/algorithm.rs` | FC-047 `src/errors/compatibility.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-085 `src/cryptography/digest/representation.rs` | FC-084 `src/cryptography/digest/algorithm.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-086 `src/cryptography/digest/validation.rs` | FC-085 `src/cryptography/digest/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-087 `src/cryptography/hashing/sha256.rs` | FC-085 `src/cryptography/digest/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-088 `src/cryptography/hashing/streaming.rs` | FC-087 `src/cryptography/hashing/sha256.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-089 `src/cryptography/hashing/verification.rs` | FC-088 `src/cryptography/hashing/streaming.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-090 `src/encoding/binary/base64.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-091 `src/encoding/binary/hexadecimal.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-092 `src/encoding/canonical/decimal.rs` | FC-005 `src/numeric/decimal/canonical.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-093 `src/encoding/canonical/integer.rs` | FC-007 `src/numeric/integer/conversion.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-094 `src/encoding/canonical/ordering.rs` | FC-052 `src/errors/validation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-095 `src/encoding/canonical/text.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-096 `src/encoding/structured/extraction.rs` | FC-097 `src/encoding/structured/presence.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-097 `src/encoding/structured/presence.rs` | FC-067 `src/primitives/values/presence.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-098 `src/encoding/structured/validation.rs` | FC-096 `src/encoding/structured/extraction.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-099 `src/validation/numeric.rs` | FC-013 `src/numeric/precision/representability.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-100 `src/validation/presence.rs` | FC-067 `src/primitives/values/presence.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-101 `src/validation/range.rs` | FC-065 `src/primitives/ranges/intervals.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-102 `src/validation/resource_budget.rs` | FC-050 `src/errors/resource.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-103 `src/validation/text.rs` | FC-049 `src/errors/representation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-105 `src/compatibility/legacy_decimal.rs` | FC-002 `src/numeric/decimal/parsing.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-106 `src/compatibility/legacy_decimal_text.rs` | FC-092 `src/encoding/canonical/decimal.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-107 `src/compatibility/legacy_identifier.rs` | FC-055 `src/primitives/identifiers/parsing.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-108 `src/compatibility/legacy_payload.rs` | FC-098 `src/encoding/structured/validation.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-109 `src/compatibility/legacy_rounding.rs` | FC-016 `src/numeric/rounding/quantization.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-110 `src/compatibility/legacy_timestamp.rs` | FC-080 `src/temporal/parsing.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-111 `src/accumulation/mod.rs` | FC-069 `src/accumulation/sum.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-111 `src/accumulation/mod.rs` | FC-070 `src/accumulation/incremental.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-111 `src/accumulation/mod.rs` | FC-071 `src/accumulation/keyed.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-111 `src/accumulation/mod.rs` | FC-072 `src/accumulation/merge.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-111 `src/accumulation/mod.rs` | FC-073 `src/accumulation/ordered.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-111 `src/accumulation/mod.rs` | FC-074 `src/accumulation/signed_movement.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-112 `src/compatibility/mod.rs` | FC-104 `src/compatibility/deprecated_exports.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-112 `src/compatibility/mod.rs` | FC-105 `src/compatibility/legacy_decimal.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-112 `src/compatibility/mod.rs` | FC-106 `src/compatibility/legacy_decimal_text.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-112 `src/compatibility/mod.rs` | FC-107 `src/compatibility/legacy_identifier.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-112 `src/compatibility/mod.rs` | FC-108 `src/compatibility/legacy_payload.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-112 `src/compatibility/mod.rs` | FC-109 `src/compatibility/legacy_rounding.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-112 `src/compatibility/mod.rs` | FC-110 `src/compatibility/legacy_timestamp.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-113 `src/cryptography/digest/mod.rs` | FC-084 `src/cryptography/digest/algorithm.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-113 `src/cryptography/digest/mod.rs` | FC-085 `src/cryptography/digest/representation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-113 `src/cryptography/digest/mod.rs` | FC-086 `src/cryptography/digest/validation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-114 `src/cryptography/hashing/mod.rs` | FC-088 `src/cryptography/hashing/streaming.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-114 `src/cryptography/hashing/mod.rs` | FC-089 `src/cryptography/hashing/verification.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-115 `src/cryptography/mod.rs` | FC-113 `src/cryptography/digest/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-115 `src/cryptography/mod.rs` | FC-114 `src/cryptography/hashing/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-116 `src/encoding/binary/mod.rs` | FC-091 `src/encoding/binary/hexadecimal.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-117 `src/encoding/canonical/mod.rs` | FC-092 `src/encoding/canonical/decimal.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-117 `src/encoding/canonical/mod.rs` | FC-093 `src/encoding/canonical/integer.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-117 `src/encoding/canonical/mod.rs` | FC-094 `src/encoding/canonical/ordering.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-117 `src/encoding/canonical/mod.rs` | FC-095 `src/encoding/canonical/text.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-118 `src/encoding/mod.rs` | FC-116 `src/encoding/binary/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-118 `src/encoding/mod.rs` | FC-117 `src/encoding/canonical/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-118 `src/encoding/mod.rs` | FC-119 `src/encoding/structured/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-119 `src/encoding/structured/mod.rs` | FC-096 `src/encoding/structured/extraction.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-119 `src/encoding/structured/mod.rs` | FC-097 `src/encoding/structured/presence.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-119 `src/encoding/structured/mod.rs` | FC-098 `src/encoding/structured/validation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-120 `src/errors/mod.rs` | FC-046 `src/errors/arithmetic.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-120 `src/errors/mod.rs` | FC-047 `src/errors/compatibility.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-120 `src/errors/mod.rs` | FC-048 `src/errors/conversion.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-120 `src/errors/mod.rs` | FC-049 `src/errors/representation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-120 `src/errors/mod.rs` | FC-050 `src/errors/resource.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-120 `src/errors/mod.rs` | FC-051 `src/errors/temporal.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-120 `src/errors/mod.rs` | FC-052 `src/errors/validation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-121 `src/foundation/mod.rs` | FC-042 `src/foundation/types.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-121 `src/foundation/mod.rs` | FC-043 `src/foundation/semantics.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-121 `src/foundation/mod.rs` | FC-044 `src/foundation/invariants.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-121 `src/foundation/mod.rs` | FC-045 `src/foundation/capabilities.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-122 `src/monetary/allocation/mod.rs` | FC-035 `src/monetary/allocation/proportional.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-122 `src/monetary/allocation/mod.rs` | FC-036 `src/monetary/allocation/weighted.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-122 `src/monetary/allocation/mod.rs` | FC-037 `src/monetary/allocation/remainder.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-122 `src/monetary/allocation/mod.rs` | FC-038 `src/monetary/allocation/reconciliation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-123 `src/monetary/arithmetic/mod.rs` | FC-027 `src/monetary/arithmetic/addition.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-123 `src/monetary/arithmetic/mod.rs` | FC-028 `src/monetary/arithmetic/subtraction.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-123 `src/monetary/arithmetic/mod.rs` | FC-029 `src/monetary/arithmetic/comparison.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-123 `src/monetary/arithmetic/mod.rs` | FC-030 `src/monetary/arithmetic/multiplication.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-123 `src/monetary/arithmetic/mod.rs` | FC-031 `src/monetary/arithmetic/division.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-124 `src/monetary/conversion/mod.rs` | FC-032 `src/monetary/conversion/exact.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-124 `src/monetary/conversion/mod.rs` | FC-033 `src/monetary/conversion/loss_detection.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-124 `src/monetary/conversion/mod.rs` | FC-034 `src/monetary/conversion/quantized.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-125 `src/monetary/mod.rs` | FC-122 `src/monetary/allocation/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-125 `src/monetary/mod.rs` | FC-123 `src/monetary/arithmetic/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-125 `src/monetary/mod.rs` | FC-124 `src/monetary/conversion/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-125 `src/monetary/mod.rs` | FC-126 `src/monetary/representation/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-125 `src/monetary/mod.rs` | FC-127 `src/monetary/validation/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-126 `src/monetary/representation/mod.rs` | FC-024 `src/monetary/representation/amount.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-126 `src/monetary/representation/mod.rs` | FC-025 `src/monetary/representation/currency_amount.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-126 `src/monetary/representation/mod.rs` | FC-026 `src/monetary/representation/signed_amount.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-127 `src/monetary/validation/mod.rs` | FC-039 `src/monetary/validation/amount.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-127 `src/monetary/validation/mod.rs` | FC-040 `src/monetary/validation/currency_compatibility.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-127 `src/monetary/validation/mod.rs` | FC-041 `src/monetary/validation/scale.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-128 `src/numeric/approximation/mod.rs` | FC-018 `src/numeric/approximation/error_bounds.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-128 `src/numeric/approximation/mod.rs` | FC-019 `src/numeric/approximation/finite.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-128 `src/numeric/approximation/mod.rs` | FC-020 `src/numeric/approximation/tolerance.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-128 `src/numeric/approximation/mod.rs` | FC-021 `src/numeric/approximation/interpolation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-128 `src/numeric/approximation/mod.rs` | FC-022 `src/numeric/approximation/solvers.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-128 `src/numeric/approximation/mod.rs` | FC-023 `src/numeric/approximation/transcendental.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-129 `src/numeric/decimal/mod.rs` | FC-001 `src/numeric/decimal/representation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-129 `src/numeric/decimal/mod.rs` | FC-002 `src/numeric/decimal/parsing.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-129 `src/numeric/decimal/mod.rs` | FC-003 `src/numeric/decimal/comparison.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-129 `src/numeric/decimal/mod.rs` | FC-004 `src/numeric/decimal/arithmetic.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-129 `src/numeric/decimal/mod.rs` | FC-005 `src/numeric/decimal/canonical.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-130 `src/numeric/fractions/mod.rs` | FC-008 `src/numeric/fractions/rational.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-130 `src/numeric/fractions/mod.rs` | FC-009 `src/numeric/fractions/ratio.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-130 `src/numeric/fractions/mod.rs` | FC-010 `src/numeric/fractions/percentage.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-131 `src/numeric/integer/mod.rs` | FC-006 `src/numeric/integer/checked.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-131 `src/numeric/integer/mod.rs` | FC-007 `src/numeric/integer/conversion.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-132 `src/numeric/mod.rs` | FC-128 `src/numeric/approximation/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-132 `src/numeric/mod.rs` | FC-129 `src/numeric/decimal/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-132 `src/numeric/mod.rs` | FC-130 `src/numeric/fractions/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-132 `src/numeric/mod.rs` | FC-131 `src/numeric/integer/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-132 `src/numeric/mod.rs` | FC-133 `src/numeric/precision/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-132 `src/numeric/mod.rs` | FC-134 `src/numeric/rounding/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-133 `src/numeric/precision/mod.rs` | FC-011 `src/numeric/precision/context.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-133 `src/numeric/precision/mod.rs` | FC-012 `src/numeric/precision/exactness.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-133 `src/numeric/precision/mod.rs` | FC-013 `src/numeric/precision/representability.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-133 `src/numeric/precision/mod.rs` | FC-014 `src/numeric/precision/scale.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-134 `src/numeric/rounding/mod.rs` | FC-015 `src/numeric/rounding/modes.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-134 `src/numeric/rounding/mod.rs` | FC-016 `src/numeric/rounding/quantization.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-134 `src/numeric/rounding/mod.rs` | FC-017 `src/numeric/rounding/residual.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-135 `src/primitives/identifiers/mod.rs` | FC-053 `src/primitives/identifiers/representation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-135 `src/primitives/identifiers/mod.rs` | FC-054 `src/primitives/identifiers/namespace.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-135 `src/primitives/identifiers/mod.rs` | FC-055 `src/primitives/identifiers/parsing.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-135 `src/primitives/identifiers/mod.rs` | FC-056 `src/primitives/identifiers/validation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-135 `src/primitives/identifiers/mod.rs` | FC-057 `src/primitives/identifiers/generation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-136 `src/primitives/mod.rs` | FC-135 `src/primitives/identifiers/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-136 `src/primitives/mod.rs` | FC-137 `src/primitives/ranges/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-136 `src/primitives/mod.rs` | FC-138 `src/primitives/sequences/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-136 `src/primitives/mod.rs` | FC-139 `src/primitives/values/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-136 `src/primitives/mod.rs` | FC-140 `src/primitives/versions/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-137 `src/primitives/ranges/mod.rs` | FC-064 `src/primitives/ranges/bounds.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-137 `src/primitives/ranges/mod.rs` | FC-065 `src/primitives/ranges/intervals.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-138 `src/primitives/sequences/mod.rs` | FC-061 `src/primitives/sequences/representation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-138 `src/primitives/sequences/mod.rs` | FC-062 `src/primitives/sequences/progression.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-138 `src/primitives/sequences/mod.rs` | FC-063 `src/primitives/sequences/exhaustion.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-139 `src/primitives/values/mod.rs` | FC-066 `src/primitives/values/comparison.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-139 `src/primitives/values/mod.rs` | FC-067 `src/primitives/values/presence.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-139 `src/primitives/values/mod.rs` | FC-068 `src/primitives/values/typed_value.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-140 `src/primitives/versions/mod.rs` | FC-058 `src/primitives/versions/representation.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-140 `src/primitives/versions/mod.rs` | FC-059 `src/primitives/versions/comparison.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-140 `src/primitives/versions/mod.rs` | FC-060 `src/primitives/versions/progression.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-141 `src/temporal/clocks/mod.rs` | FC-081 `src/temporal/clocks/contract.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-141 `src/temporal/clocks/mod.rs` | FC-082 `src/temporal/clocks/supplied.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-141 `src/temporal/clocks/mod.rs` | FC-083 `src/temporal/clocks/system.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-142 `src/temporal/mod.rs` | FC-075 `src/temporal/civil_date.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-142 `src/temporal/mod.rs` | FC-076 `src/temporal/instant.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-142 `src/temporal/mod.rs` | FC-077 `src/temporal/duration.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-142 `src/temporal/mod.rs` | FC-078 `src/temporal/offset.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-142 `src/temporal/mod.rs` | FC-079 `src/temporal/interval.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-142 `src/temporal/mod.rs` | FC-080 `src/temporal/parsing.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-142 `src/temporal/mod.rs` | FC-141 `src/temporal/clocks/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-143 `src/validation/mod.rs` | FC-099 `src/validation/numeric.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-143 `src/validation/mod.rs` | FC-100 `src/validation/presence.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-143 `src/validation/mod.rs` | FC-101 `src/validation/range.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-143 `src/validation/mod.rs` | FC-102 `src/validation/resource_budget.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-143 `src/validation/mod.rs` | FC-103 `src/validation/text.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-148 `src/document_money.rs` | FC-408 `benches/monetary.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-153 `src/money.rs` | FC-408 `benches/monetary.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-155 `src/numbers.rs` | FC-099 `src/validation/numeric.rs` | 60 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-157 `src/currency/compatibility/legacy.rs` | FC-160 `src/currency/conversion/rates.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-157 `src/currency/compatibility/legacy.rs` | FC-166 `src/currency/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-158 `src/currency/compatibility/mod.rs` | FC-157 `src/currency/compatibility/legacy.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-159 `src/currency/conversion/mod.rs` | FC-160 `src/currency/conversion/rates.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-159 `src/currency/conversion/mod.rs` | FC-161 `src/currency/conversion/redenomination.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-159 `src/currency/conversion/mod.rs` | FC-162 `src/currency/conversion/rounding.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-160 `src/currency/conversion/rates.rs` | FC-166 `src/currency/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-161 `src/currency/conversion/redenomination.rs` | FC-166 `src/currency/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-163 `src/currency/denomination/mod.rs` | FC-164 `src/currency/denomination/subdivision.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-164 `src/currency/denomination/subdivision.rs` | FC-166 `src/currency/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-165 `src/currency/identity/mod.rs` | FC-166 `src/currency/identity/registry.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-167 `src/currency/mod.rs` | FC-158 `src/currency/compatibility/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-167 `src/currency/mod.rs` | FC-159 `src/currency/conversion/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-167 `src/currency/mod.rs` | FC-163 `src/currency/denomination/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-167 `src/currency/mod.rs` | FC-165 `src/currency/identity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-168 `src/units/conversion/affine.rs` | FC-175 `src/units/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-169 `src/units/conversion/contextual.rs` | FC-172 `src/units/dimensions/algebra.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-170 `src/units/conversion/linear.rs` | FC-175 `src/units/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-171 `src/units/conversion/mod.rs` | FC-168 `src/units/conversion/affine.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-171 `src/units/conversion/mod.rs` | FC-169 `src/units/conversion/contextual.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-171 `src/units/conversion/mod.rs` | FC-170 `src/units/conversion/linear.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-173 `src/units/dimensions/mod.rs` | FC-172 `src/units/dimensions/algebra.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-174 `src/units/identity/mod.rs` | FC-175 `src/units/identity/registry.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-175 `src/units/identity/registry.rs` | FC-172 `src/units/dimensions/algebra.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-176 `src/units/mod.rs` | FC-171 `src/units/conversion/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-176 `src/units/mod.rs` | FC-173 `src/units/dimensions/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-176 `src/units/mod.rs` | FC-174 `src/units/identity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-176 `src/units/mod.rs` | FC-178 `src/units/quantities/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-177 `src/units/quantities/allocation.rs` | FC-172 `src/units/dimensions/algebra.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-178 `src/units/quantities/mod.rs` | FC-177 `src/units/quantities/allocation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-179 `src/calendar/business/adjustment.rs` | FC-180 `src/calendar/business/editions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-179 `src/calendar/business/adjustment.rs` | FC-183 `src/calendar/civil/validation.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-181 `src/calendar/business/mod.rs` | FC-179 `src/calendar/business/adjustment.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-181 `src/calendar/business/mod.rs` | FC-180 `src/calendar/business/editions.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-182 `src/calendar/civil/mod.rs` | FC-183 `src/calendar/civil/validation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-183 `src/calendar/civil/validation.rs` | FC-075 `src/temporal/civil_date.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-184 `src/calendar/compatibility/legacy.rs` | FC-080 `src/temporal/parsing.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-184 `src/calendar/compatibility/legacy.rs` | FC-183 `src/calendar/civil/validation.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-185 `src/calendar/compatibility/mod.rs` | FC-184 `src/calendar/compatibility/legacy.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-186 `src/calendar/day_count/conventions.rs` | FC-183 `src/calendar/civil/validation.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-187 `src/calendar/day_count/mod.rs` | FC-186 `src/calendar/day_count/conventions.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-188 `src/calendar/intervals/boundaries.rs` | FC-079 `src/temporal/interval.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-188 `src/calendar/intervals/boundaries.rs` | FC-183 `src/calendar/civil/validation.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-189 `src/calendar/intervals/mod.rs` | FC-188 `src/calendar/intervals/boundaries.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-190 `src/calendar/mod.rs` | FC-181 `src/calendar/business/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-190 `src/calendar/mod.rs` | FC-182 `src/calendar/civil/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-190 `src/calendar/mod.rs` | FC-185 `src/calendar/compatibility/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-190 `src/calendar/mod.rs` | FC-187 `src/calendar/day_count/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-190 `src/calendar/mod.rs` | FC-189 `src/calendar/intervals/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-190 `src/calendar/mod.rs` | FC-191 `src/calendar/temporal/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-191 `src/calendar/temporal/mod.rs` | FC-192 `src/calendar/temporal/zones.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-192 `src/calendar/temporal/zones.rs` | FC-076 `src/temporal/instant.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-192 `src/calendar/temporal/zones.rs` | FC-078 `src/temporal/offset.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-193 `src/jurisdiction/applicability/context.rs` | FC-205 `src/jurisdiction/territory/relationships.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-193 `src/jurisdiction/applicability/context.rs` | FC-206 `src/jurisdiction/validity/bitemporal.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-194 `src/jurisdiction/applicability/mod.rs` | FC-193 `src/jurisdiction/applicability/context.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-195 `src/jurisdiction/authority/instruments.rs` | FC-199 `src/jurisdiction/identity/authority.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-195 `src/jurisdiction/authority/instruments.rs` | FC-206 `src/jurisdiction/validity/bitemporal.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-196 `src/jurisdiction/authority/mod.rs` | FC-195 `src/jurisdiction/authority/instruments.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-197 `src/jurisdiction/compatibility/mapping.rs` | FC-203 `src/jurisdiction/registry/validation.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-198 `src/jurisdiction/compatibility/mod.rs` | FC-197 `src/jurisdiction/compatibility/mapping.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-200 `src/jurisdiction/identity/mod.rs` | FC-199 `src/jurisdiction/identity/authority.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-201 `src/jurisdiction/mod.rs` | FC-194 `src/jurisdiction/applicability/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-201 `src/jurisdiction/mod.rs` | FC-196 `src/jurisdiction/authority/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-201 `src/jurisdiction/mod.rs` | FC-198 `src/jurisdiction/compatibility/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-201 `src/jurisdiction/mod.rs` | FC-200 `src/jurisdiction/identity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-201 `src/jurisdiction/mod.rs` | FC-202 `src/jurisdiction/registry/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-201 `src/jurisdiction/mod.rs` | FC-204 `src/jurisdiction/territory/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-201 `src/jurisdiction/mod.rs` | FC-207 `src/jurisdiction/validity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-202 `src/jurisdiction/registry/mod.rs` | FC-203 `src/jurisdiction/registry/validation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-203 `src/jurisdiction/registry/validation.rs` | FC-199 `src/jurisdiction/identity/authority.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-203 `src/jurisdiction/registry/validation.rs` | FC-205 `src/jurisdiction/territory/relationships.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-204 `src/jurisdiction/territory/mod.rs` | FC-205 `src/jurisdiction/territory/relationships.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-205 `src/jurisdiction/territory/relationships.rs` | FC-206 `src/jurisdiction/validity/bitemporal.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-207 `src/jurisdiction/validity/mod.rs` | FC-206 `src/jurisdiction/validity/bitemporal.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-208 `src/classification/codes/mod.rs` | FC-209 `src/classification/codes/validation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-209 `src/classification/codes/validation.rs` | FC-215 `src/classification/history/retirement.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-209 `src/classification/codes/validation.rs` | FC-221 `src/classification/schemes/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-210 `src/classification/concepts/hierarchy.rs` | FC-221 `src/classification/schemes/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-211 `src/classification/concepts/mod.rs` | FC-210 `src/classification/concepts/hierarchy.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-212 `src/classification/extensions/mod.rs` | FC-213 `src/classification/extensions/namespaces.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-213 `src/classification/extensions/namespaces.rs` | FC-221 `src/classification/schemes/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-214 `src/classification/history/mod.rs` | FC-215 `src/classification/history/retirement.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-215 `src/classification/history/retirement.rs` | FC-221 `src/classification/schemes/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-216 `src/classification/labels/localisation.rs` | FC-221 `src/classification/schemes/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-216 `src/classification/labels/localisation.rs` | FC-244 `src/internationalisation/locale/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-217 `src/classification/labels/mod.rs` | FC-216 `src/classification/labels/localisation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-218 `src/classification/mappings/crosswalk.rs` | FC-221 `src/classification/schemes/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-219 `src/classification/mappings/mod.rs` | FC-218 `src/classification/mappings/crosswalk.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-220 `src/classification/mod.rs` | FC-208 `src/classification/codes/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-220 `src/classification/mod.rs` | FC-211 `src/classification/concepts/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-220 `src/classification/mod.rs` | FC-212 `src/classification/extensions/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-220 `src/classification/mod.rs` | FC-214 `src/classification/history/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-220 `src/classification/mod.rs` | FC-217 `src/classification/labels/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-220 `src/classification/mod.rs` | FC-219 `src/classification/mappings/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-220 `src/classification/mod.rs` | FC-222 `src/classification/schemes/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-222 `src/classification/schemes/mod.rs` | FC-221 `src/classification/schemes/identity.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-223 `src/standards/adoption/jurisdiction.rs` | FC-199 `src/jurisdiction/identity/authority.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-223 `src/standards/adoption/jurisdiction.rs` | FC-226 `src/standards/editions/validity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-224 `src/standards/adoption/mod.rs` | FC-223 `src/standards/adoption/jurisdiction.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-225 `src/standards/editions/mod.rs` | FC-226 `src/standards/editions/validity.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-226 `src/standards/editions/validity.rs` | FC-227 `src/standards/identity/issuers.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-228 `src/standards/identity/mod.rs` | FC-227 `src/standards/identity/issuers.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-229 `src/standards/mod.rs` | FC-224 `src/standards/adoption/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-229 `src/standards/mod.rs` | FC-225 `src/standards/editions/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-229 `src/standards/mod.rs` | FC-228 `src/standards/identity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-229 `src/standards/mod.rs` | FC-231 `src/standards/policy/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-229 `src/standards/mod.rs` | FC-232 `src/standards/provisions/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-229 `src/standards/mod.rs` | FC-234 `src/standards/registry/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-229 `src/standards/mod.rs` | FC-236 `src/standards/relationships/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-230 `src/standards/policy/evidence.rs` | FC-223 `src/standards/adoption/jurisdiction.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-230 `src/standards/policy/evidence.rs` | FC-233 `src/standards/provisions/references.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-231 `src/standards/policy/mod.rs` | FC-230 `src/standards/policy/evidence.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-232 `src/standards/provisions/mod.rs` | FC-233 `src/standards/provisions/references.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-233 `src/standards/provisions/references.rs` | FC-226 `src/standards/editions/validity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-234 `src/standards/registry/mod.rs` | FC-235 `src/standards/registry/validation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-235 `src/standards/registry/validation.rs` | FC-227 `src/standards/identity/issuers.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-235 `src/standards/registry/validation.rs` | FC-233 `src/standards/provisions/references.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-236 `src/standards/relationships/mod.rs` | FC-237 `src/standards/relationships/supersession.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-237 `src/standards/relationships/supersession.rs` | FC-226 `src/standards/editions/validity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-238 `src/internationalisation/compatibility/mod.rs` | FC-239 `src/internationalisation/compatibility/versions.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-239 `src/internationalisation/compatibility/versions.rs` | FC-244 `src/internationalisation/locale/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-240 `src/internationalisation/currency/mod.rs` | FC-241 `src/internationalisation/currency/presentation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-241 `src/internationalisation/currency/presentation.rs` | FC-247 `src/internationalisation/numbers/formatting.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-242 `src/internationalisation/dates/mod.rs` | FC-243 `src/internationalisation/dates/presentation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-243 `src/internationalisation/dates/presentation.rs` | FC-244 `src/internationalisation/locale/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-245 `src/internationalisation/locale/mod.rs` | FC-244 `src/internationalisation/locale/identity.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-246 `src/internationalisation/mod.rs` | FC-238 `src/internationalisation/compatibility/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-246 `src/internationalisation/mod.rs` | FC-240 `src/internationalisation/currency/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-246 `src/internationalisation/mod.rs` | FC-242 `src/internationalisation/dates/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-246 `src/internationalisation/mod.rs` | FC-245 `src/internationalisation/locale/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-246 `src/internationalisation/mod.rs` | FC-248 `src/internationalisation/numbers/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-246 `src/internationalisation/mod.rs` | FC-252 `src/internationalisation/text/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-247 `src/internationalisation/numbers/formatting.rs` | FC-244 `src/internationalisation/locale/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-248 `src/internationalisation/numbers/mod.rs` | FC-247 `src/internationalisation/numbers/formatting.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-248 `src/internationalisation/numbers/mod.rs` | FC-249 `src/internationalisation/numbers/parsing.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-249 `src/internationalisation/numbers/parsing.rs` | FC-244 `src/internationalisation/locale/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-250 `src/internationalisation/text/direction.rs` | FC-244 `src/internationalisation/locale/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-251 `src/internationalisation/text/messages.rs` | FC-244 `src/internationalisation/locale/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-251 `src/internationalisation/text/messages.rs` | FC-247 `src/internationalisation/numbers/formatting.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-252 `src/internationalisation/text/mod.rs` | FC-250 `src/internationalisation/text/direction.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-252 `src/internationalisation/text/mod.rs` | FC-251 `src/internationalisation/text/messages.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-253 `src/commodities/delivery/mod.rs` | FC-254 `src/commodities/delivery/reference.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-255 `src/commodities/grades/mod.rs` | FC-256 `src/commodities/grades/specifications.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-256 `src/commodities/grades/specifications.rs` | FC-260 `src/commodities/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-257 `src/commodities/history/mapping.rs` | FC-260 `src/commodities/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-258 `src/commodities/history/mod.rs` | FC-257 `src/commodities/history/mapping.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-259 `src/commodities/identity/mod.rs` | FC-260 `src/commodities/identity/registry.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-261 `src/commodities/mod.rs` | FC-253 `src/commodities/delivery/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-261 `src/commodities/mod.rs` | FC-255 `src/commodities/grades/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-261 `src/commodities/mod.rs` | FC-258 `src/commodities/history/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-261 `src/commodities/mod.rs` | FC-259 `src/commodities/identity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-261 `src/commodities/mod.rs` | FC-262 `src/commodities/pricing/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-261 `src/commodities/mod.rs` | FC-265 `src/commodities/quality/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-261 `src/commodities/mod.rs` | FC-267 `src/commodities/quantity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-262 `src/commodities/pricing/mod.rs` | FC-263 `src/commodities/pricing/reference.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-263 `src/commodities/pricing/reference.rs` | FC-254 `src/commodities/delivery/reference.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-263 `src/commodities/pricing/reference.rs` | FC-256 `src/commodities/grades/specifications.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-263 `src/commodities/pricing/reference.rs` | FC-266 `src/commodities/quantity/basis.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-264 `src/commodities/quality/evidence.rs` | FC-256 `src/commodities/grades/specifications.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-265 `src/commodities/quality/mod.rs` | FC-264 `src/commodities/quality/evidence.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-267 `src/commodities/quantity/mod.rs` | FC-266 `src/commodities/quantity/basis.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-268 `src/contracts/amendments/lineage.rs` | FC-273 `src/contracts/identity/revisions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-269 `src/contracts/amendments/mod.rs` | FC-268 `src/contracts/amendments/lineage.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-270 `src/contracts/evidence/mod.rs` | FC-271 `src/contracts/evidence/validation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-271 `src/contracts/evidence/validation.rs` | FC-273 `src/contracts/identity/revisions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-272 `src/contracts/identity/mod.rs` | FC-273 `src/contracts/identity/revisions.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-274 `src/contracts/mod.rs` | FC-269 `src/contracts/amendments/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-274 `src/contracts/mod.rs` | FC-270 `src/contracts/evidence/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-274 `src/contracts/mod.rs` | FC-272 `src/contracts/identity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-274 `src/contracts/mod.rs` | FC-277 `src/contracts/terms/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-276 `src/contracts/terms/contingencies.rs` | FC-273 `src/contracts/identity/revisions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-277 `src/contracts/terms/mod.rs` | FC-275 `src/contracts/terms/consideration.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-277 `src/contracts/terms/mod.rs` | FC-276 `src/contracts/terms/contingencies.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-277 `src/contracts/terms/mod.rs` | FC-278 `src/contracts/terms/rights.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-277 `src/contracts/terms/mod.rs` | FC-279 `src/contracts/terms/schedules.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-278 `src/contracts/terms/rights.rs` | FC-273 `src/contracts/identity/revisions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-279 `src/contracts/terms/schedules.rs` | FC-273 `src/contracts/identity/revisions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-280 `src/financial_instruments/classification/evidence.rs` | FC-285 `src/financial_instruments/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-281 `src/financial_instruments/classification/mod.rs` | FC-280 `src/financial_instruments/classification/evidence.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-282 `src/financial_instruments/history/mod.rs` | FC-283 `src/financial_instruments/history/revisions.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-283 `src/financial_instruments/history/revisions.rs` | FC-285 `src/financial_instruments/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-284 `src/financial_instruments/identity/mod.rs` | FC-285 `src/financial_instruments/identity/registry.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-286 `src/financial_instruments/mod.rs` | FC-281 `src/financial_instruments/classification/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-286 `src/financial_instruments/mod.rs` | FC-282 `src/financial_instruments/history/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-286 `src/financial_instruments/mod.rs` | FC-284 `src/financial_instruments/identity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-286 `src/financial_instruments/mod.rs` | FC-293 `src/financial_instruments/terms/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-288 `src/financial_instruments/terms/collective.rs` | FC-285 `src/financial_instruments/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-292 `src/financial_instruments/terms/equity.rs` | FC-285 `src/financial_instruments/identity/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-293 `src/financial_instruments/terms/mod.rs` | FC-287 `src/financial_instruments/terms/cash_flows.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-293 `src/financial_instruments/terms/mod.rs` | FC-288 `src/financial_instruments/terms/collective.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-293 `src/financial_instruments/terms/mod.rs` | FC-289 `src/financial_instruments/terms/contingent.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-293 `src/financial_instruments/terms/mod.rs` | FC-290 `src/financial_instruments/terms/debt.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-293 `src/financial_instruments/terms/mod.rs` | FC-291 `src/financial_instruments/terms/derivatives.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-293 `src/financial_instruments/terms/mod.rs` | FC-292 `src/financial_instruments/terms/equity.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-294 `src/economic_events/effects/mod.rs` | FC-295 `src/economic_events/effects/references.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-295 `src/economic_events/effects/references.rs` | FC-301 `src/economic_events/identity/occurrence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-296 `src/economic_events/evidence/mod.rs` | FC-297 `src/economic_events/evidence/provenance.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-298 `src/economic_events/facts/mod.rs` | FC-299 `src/economic_events/facts/resources.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-299 `src/economic_events/facts/resources.rs` | FC-301 `src/economic_events/identity/occurrence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-300 `src/economic_events/identity/mod.rs` | FC-301 `src/economic_events/identity/occurrence.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-302 `src/economic_events/mod.rs` | FC-294 `src/economic_events/effects/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-302 `src/economic_events/mod.rs` | FC-296 `src/economic_events/evidence/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-302 `src/economic_events/mod.rs` | FC-298 `src/economic_events/facts/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-302 `src/economic_events/mod.rs` | FC-300 `src/economic_events/identity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-302 `src/economic_events/mod.rs` | FC-304 `src/economic_events/relationships/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-302 `src/economic_events/mod.rs` | FC-306 `src/economic_events/taxonomy/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-302 `src/economic_events/mod.rs` | FC-307 `src/economic_events/temporal/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-303 `src/economic_events/relationships/causality.rs` | FC-301 `src/economic_events/identity/occurrence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-304 `src/economic_events/relationships/mod.rs` | FC-303 `src/economic_events/relationships/causality.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-306 `src/economic_events/taxonomy/mod.rs` | FC-305 `src/economic_events/taxonomy/kinds.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-307 `src/economic_events/temporal/mod.rs` | FC-308 `src/economic_events/temporal/occurrence.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-309 `src/financial_math/cash_flows/mod.rs` | FC-310 `src/financial_math/cash_flows/present_value.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-310 `src/financial_math/cash_flows/present_value.rs` | FC-324 `src/financial_math/time_value/discounting.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-311 `src/financial_math/curves/interpolation.rs` | FC-314 `src/financial_math/rates/conventions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-312 `src/financial_math/curves/mod.rs` | FC-311 `src/financial_math/curves/interpolation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-313 `src/financial_math/mod.rs` | FC-309 `src/financial_math/cash_flows/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-313 `src/financial_math/mod.rs` | FC-312 `src/financial_math/curves/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-313 `src/financial_math/mod.rs` | FC-315 `src/financial_math/rates/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-313 `src/financial_math/mod.rs` | FC-316 `src/financial_math/results/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-313 `src/financial_math/mod.rs` | FC-319 `src/financial_math/schedules/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-313 `src/financial_math/mod.rs` | FC-321 `src/financial_math/sensitivity/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-313 `src/financial_math/mod.rs` | FC-323 `src/financial_math/solvers/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-313 `src/financial_math/mod.rs` | FC-325 `src/financial_math/time_value/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-315 `src/financial_math/rates/mod.rs` | FC-314 `src/financial_math/rates/conventions.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-316 `src/financial_math/results/mod.rs` | FC-317 `src/financial_math/results/quantisation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-318 `src/financial_math/schedules/amortisation.rs` | FC-314 `src/financial_math/rates/conventions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-319 `src/financial_math/schedules/mod.rs` | FC-318 `src/financial_math/schedules/amortisation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-321 `src/financial_math/sensitivity/mod.rs` | FC-320 `src/financial_math/sensitivity/derivatives.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-322 `src/financial_math/solvers/irr.rs` | FC-310 `src/financial_math/cash_flows/present_value.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-323 `src/financial_math/solvers/mod.rs` | FC-322 `src/financial_math/solvers/irr.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-324 `src/financial_math/time_value/discounting.rs` | FC-314 `src/financial_math/rates/conventions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-325 `src/financial_math/time_value/mod.rs` | FC-324 `src/financial_math/time_value/discounting.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-326 `src/statistics/aggregation/mod.rs` | FC-327 `src/statistics/aggregation/scenarios.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-327 `src/statistics/aggregation/scenarios.rs` | FC-339 `src/statistics/probability/weights.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-328 `src/statistics/descriptive/mod.rs` | FC-329 `src/statistics/descriptive/moments.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-330 `src/statistics/distributions/continuous.rs` | FC-339 `src/statistics/probability/weights.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-331 `src/statistics/distributions/discrete.rs` | FC-339 `src/statistics/probability/weights.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-332 `src/statistics/distributions/mod.rs` | FC-330 `src/statistics/distributions/continuous.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-332 `src/statistics/distributions/mod.rs` | FC-331 `src/statistics/distributions/discrete.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-333 `src/statistics/estimation/mod.rs` | FC-334 `src/statistics/estimation/regression.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-334 `src/statistics/estimation/regression.rs` | FC-329 `src/statistics/descriptive/moments.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-335 `src/statistics/forecasting/mod.rs` | FC-336 `src/statistics/forecasting/time_series.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-336 `src/statistics/forecasting/time_series.rs` | FC-334 `src/statistics/estimation/regression.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-336 `src/statistics/forecasting/time_series.rs` | FC-344 `src/statistics/uncertainty/intervals.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-326 `src/statistics/aggregation/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-328 `src/statistics/descriptive/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-332 `src/statistics/distributions/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-333 `src/statistics/estimation/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-335 `src/statistics/forecasting/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-338 `src/statistics/probability/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-340 `src/statistics/ranking/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-342 `src/statistics/sampling/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-337 `src/statistics/mod.rs` | FC-345 `src/statistics/uncertainty/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-338 `src/statistics/probability/mod.rs` | FC-339 `src/statistics/probability/weights.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-340 `src/statistics/ranking/mod.rs` | FC-341 `src/statistics/ranking/quantiles.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-342 `src/statistics/sampling/mod.rs` | FC-343 `src/statistics/sampling/reproducibility.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-345 `src/statistics/uncertainty/mod.rs` | FC-344 `src/statistics/uncertainty/intervals.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-346 `src/actuarial/annuities/life_contingent.rs` | FC-362 `src/actuarial/survival/transitions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-347 `src/actuarial/annuities/mod.rs` | FC-346 `src/actuarial/annuities/life_contingent.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-349 `src/actuarial/assumptions/mod.rs` | FC-348 `src/actuarial/assumptions/editions.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-350 `src/actuarial/cash_flows/contingencies.rs` | FC-362 `src/actuarial/survival/transitions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-351 `src/actuarial/cash_flows/mod.rs` | FC-350 `src/actuarial/cash_flows/contingencies.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-352 `src/actuarial/experience/assumption_changes.rs` | FC-348 `src/actuarial/assumptions/editions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-353 `src/actuarial/experience/mod.rs` | FC-352 `src/actuarial/experience/assumption_changes.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-354 `src/actuarial/life_tables/mod.rs` | FC-355 `src/actuarial/life_tables/validation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-355 `src/actuarial/life_tables/validation.rs` | FC-348 `src/actuarial/assumptions/editions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-356 `src/actuarial/mod.rs` | FC-347 `src/actuarial/annuities/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-356 `src/actuarial/mod.rs` | FC-349 `src/actuarial/assumptions/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-356 `src/actuarial/mod.rs` | FC-351 `src/actuarial/cash_flows/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-356 `src/actuarial/mod.rs` | FC-353 `src/actuarial/experience/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-356 `src/actuarial/mod.rs` | FC-354 `src/actuarial/life_tables/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-356 `src/actuarial/mod.rs` | FC-357 `src/actuarial/models/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-356 `src/actuarial/mod.rs` | FC-360 `src/actuarial/results/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-356 `src/actuarial/mod.rs` | FC-361 `src/actuarial/survival/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-357 `src/actuarial/models/mod.rs` | FC-358 `src/actuarial/models/projection.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-358 `src/actuarial/models/projection.rs` | FC-350 `src/actuarial/cash_flows/contingencies.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-358 `src/actuarial/models/projection.rs` | FC-362 `src/actuarial/survival/transitions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-359 `src/actuarial/results/assurance.rs` | FC-348 `src/actuarial/assumptions/editions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-359 `src/actuarial/results/assurance.rs` | FC-358 `src/actuarial/models/projection.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-360 `src/actuarial/results/mod.rs` | FC-359 `src/actuarial/results/assurance.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-361 `src/actuarial/survival/mod.rs` | FC-362 `src/actuarial/survival/transitions.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-362 `src/actuarial/survival/transitions.rs` | FC-355 `src/actuarial/life_tables/validation.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-363 `src/market_data/curves/mod.rs` | FC-364 `src/market_data/curves/observations.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-364 `src/market_data/curves/observations.rs` | FC-370 `src/market_data/observations/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-364 `src/market_data/curves/observations.rs` | FC-376 `src/market_data/quotes/normalisation.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-365 `src/market_data/datasets/mod.rs` | FC-366 `src/market_data/datasets/portability.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-366 `src/market_data/datasets/portability.rs` | FC-380 `src/market_data/series/revisions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-367 `src/market_data/exchange_rates/authority.rs` | FC-372 `src/market_data/observations/time.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-368 `src/market_data/exchange_rates/mod.rs` | FC-367 `src/market_data/exchange_rates/authority.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-369 `src/market_data/mod.rs` | FC-363 `src/market_data/curves/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-369 `src/market_data/mod.rs` | FC-365 `src/market_data/datasets/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-369 `src/market_data/mod.rs` | FC-368 `src/market_data/exchange_rates/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-369 `src/market_data/mod.rs` | FC-371 `src/market_data/observations/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-369 `src/market_data/mod.rs` | FC-374 `src/market_data/quality/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-369 `src/market_data/mod.rs` | FC-375 `src/market_data/quotes/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-369 `src/market_data/mod.rs` | FC-378 `src/market_data/selection/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-369 `src/market_data/mod.rs` | FC-379 `src/market_data/series/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-371 `src/market_data/observations/mod.rs` | FC-370 `src/market_data/observations/identity.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-371 `src/market_data/observations/mod.rs` | FC-372 `src/market_data/observations/time.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-373 `src/market_data/quality/eligibility.rs` | FC-372 `src/market_data/observations/time.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-373 `src/market_data/quality/eligibility.rs` | FC-376 `src/market_data/quotes/normalisation.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-374 `src/market_data/quality/mod.rs` | FC-373 `src/market_data/quality/eligibility.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-375 `src/market_data/quotes/mod.rs` | FC-376 `src/market_data/quotes/normalisation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-377 `src/market_data/selection/evidence.rs` | FC-373 `src/market_data/quality/eligibility.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-377 `src/market_data/selection/evidence.rs` | FC-380 `src/market_data/series/revisions.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-378 `src/market_data/selection/mod.rs` | FC-377 `src/market_data/selection/evidence.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-379 `src/market_data/series/mod.rs` | FC-380 `src/market_data/series/revisions.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-380 `src/market_data/series/revisions.rs` | FC-370 `src/market_data/observations/identity.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-380 `src/market_data/series/revisions.rs` | FC-372 `src/market_data/observations/time.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-381 `src/valuation/approaches/cost.rs` | FC-387 `src/valuation/inputs/evidence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-382 `src/valuation/approaches/income.rs` | FC-387 `src/valuation/inputs/evidence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-383 `src/valuation/approaches/market.rs` | FC-387 `src/valuation/inputs/evidence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-384 `src/valuation/approaches/mod.rs` | FC-381 `src/valuation/approaches/cost.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-384 `src/valuation/approaches/mod.rs` | FC-382 `src/valuation/approaches/income.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-384 `src/valuation/approaches/mod.rs` | FC-383 `src/valuation/approaches/market.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-385 `src/valuation/history/mod.rs` | FC-386 `src/valuation/history/reproduction.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-386 `src/valuation/history/reproduction.rs` | FC-387 `src/valuation/inputs/evidence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-386 `src/valuation/history/reproduction.rs` | FC-393 `src/valuation/methods/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-388 `src/valuation/inputs/mod.rs` | FC-387 `src/valuation/inputs/evidence.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-389 `src/valuation/measurement/hierarchy.rs` | FC-387 `src/valuation/inputs/evidence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-390 `src/valuation/measurement/mod.rs` | FC-389 `src/valuation/measurement/hierarchy.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-390 `src/valuation/measurement/mod.rs` | FC-391 `src/valuation/measurement/recoverable.rs` | 61 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-391 `src/valuation/measurement/recoverable.rs` | FC-382 `src/valuation/approaches/income.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-391 `src/valuation/measurement/recoverable.rs` | FC-383 `src/valuation/approaches/market.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-392 `src/valuation/methods/mod.rs` | FC-393 `src/valuation/methods/registry.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-394 `src/valuation/mod.rs` | FC-384 `src/valuation/approaches/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-394 `src/valuation/mod.rs` | FC-385 `src/valuation/history/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-394 `src/valuation/mod.rs` | FC-388 `src/valuation/inputs/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-394 `src/valuation/mod.rs` | FC-390 `src/valuation/measurement/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-394 `src/valuation/mod.rs` | FC-392 `src/valuation/methods/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-394 `src/valuation/mod.rs` | FC-395 `src/valuation/pricing/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-394 `src/valuation/mod.rs` | FC-397 `src/valuation/results/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-394 `src/valuation/mod.rs` | FC-399 `src/valuation/uncertainty/mod.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-395 `src/valuation/pricing/mod.rs` | FC-396 `src/valuation/pricing/options.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-396 `src/valuation/pricing/options.rs` | FC-387 `src/valuation/inputs/evidence.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-397 `src/valuation/results/mod.rs` | FC-398 `src/valuation/results/quantisation.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-399 `src/valuation/uncertainty/mod.rs` | FC-400 `src/valuation/uncertainty/sensitivity.rs` | 60 | Direct module assembly | Verify declaration and visibility; not a Cargo edge. |
| FC-400 `src/valuation/uncertainty/sensitivity.rs` | FC-393 `src/valuation/methods/registry.rs` | 61 | Semantic candidate | Bind exact export and verify direction; actual import unverified. |
| FC-411 `examples/exact_money.rs` | FC-414 `specifications/MONETARY-SEMANTICS.md` | 60 | Non-Rust provider evidence | Verify artifact binding; no production import. |
| FC-419 `test_vectors/manifest.json` | FC-410 `conformance/PORTABLE-CONFORMANCE.md` | 60 | Non-Rust consumer evidence | Verify normative or fixture reference; no production import. |
| FC-426 `tests/conformance.rs` | FC-410 `conformance/PORTABLE-CONFORMANCE.md` | 60 | Non-Rust provider evidence | Verify artifact binding; no production import. |
| FC-428 `tests/cross_component.rs` | FC-410 `conformance/PORTABLE-CONFORMANCE.md` | 60 | Non-Rust provider evidence | Verify artifact binding; no production import. |
| FC-437 `tests/secret.rs` | FC-415 `specifications/RESOURCE-AND-FAILURE-MODEL.md` | 60 | Non-Rust provider evidence | Verify artifact binding; no production import. |
| FC-438 `tests/specialists.rs` | FC-410 `conformance/PORTABLE-CONFORMANCE.md` | 60 | Non-Rust provider evidence | Verify artifact binding; no production import. |

## Candidate cycle risks

None individually detected.

## Qualification

Keep module assembly, Rust imports, Cargo normal/build/dev, runtime initialization and evidence graphs separate. Verify feature and target-specific Cargo metadata, actual imports and conformance before admission. Common must not import Ledger Core or domains. Fourteen proposed numerical paths remain outside register. All 187 incomplete contracts retain status.


## B402 — Amendment decision package (owner review, not admission)

Baseline graph: 487 nodes, 573 provisional edges, dependency-first layers [144, 120, 97, 60, 35, 16, 9, 5, 1]. A deliberately partial hypothetical overlay adds two candidate nodes and eight proposed edges: [('FC-169', 'Q-candidate'), ('FC-170', 'Q-candidate'), ('FC-177', 'Q-candidate'), ('FC-178', 'Q-candidate'), ('FC-338', 'P-candidate'), ('P-candidate', 'FC-008'), ('P-candidate', 'FC-018'), ('Q-candidate', 'FC-008')]. Result: 489 nodes, 581 edges, layers [144, 117, 96, 62, 36, 18, 10, 5, 1], no cycle in this overlay. This is not a complete import graph: qualified unit identity, edition evidence, budgets, errors, scalar consumers and feature visibility remain unresolved. No edges admitted.

| Decision | Proposed disposition | Approval condition |
|---|---|---|
| AM402-01 | Quantity value leaf, FC-178 reexport | Confirm exact magnitude and unit identity provider, conversion evidence and edition binding |
| AM402-02 | Probability value leaf, FC-338 reexport | Confirm Rational/Enclosure representation and domain validation; preserve FC-339 vector responsibility |
| AM402-03 | FC-002 grammar edition | Bind existing version authority; no new grammar registry by implication |
| AM402-04 | FC-004 arithmetic completeness | Exact rational division and separate approximate path; preserve existing numeric owner |
| AM402-05 | FC-018 budgeted construction | Validate bounds using qualified comparison; no circular dependency on probability |
| AM402-06 | FC-157 historical currency context | Reuse qualified snapshot and cutoff; no ambient current edition |
| AM402-07 | FC-209 temporal classification | Reuse validated edition and effective date; no duplicated calendar engine |
| AM402-08 | NP-01–10 precedence | Ratify interpretation rules without overriding canonical contracts silently |

Approval must distinguish design amendment from implementation admission. If approved, update canonical inventory, selective exports, signature and work-package references, G3 routes and verification obligations atomically; retain all existing IDs and evidence. Reject partial approval that would leave unresolved references in a frozen baseline. All CA401-01–12 remain unexecuted. No consumer-specific dependency, no accounting or ledger change.


## B403 — Candidate binding and approval conditions

The eight B402 edges are extended by eight conditional routes, not admitted imports. Existing public interface contracts provide the following responsibilities.

| Candidate | Provider | Binding requirement |
|---|---|---|
| Quantity | FC-175 | Validated unit identity scoped by system, edition and validity; retain evidence, no ambient lookup |
| Quantity | FC-172 | Checked dimensional algebra and semantic kind; no duplicate dimensional engine |
| Both | FC-102 | Caller-owned resource budget, shared or explicitly reserved; no reset on nested validation |
| Both | FC-050 | Preserve cancellation, exhaustion and incomplete outcomes |
| Both | FC-052 | Typed validation failures; exact error symbols remain to be qualified |

Prefer validated immutable unit references over embedding a registry in Quantity. Historical validity belongs to the supplied FC-175 context, not a new registry. Probability validates rational values or certified enclosures; a bound outside [0,1] is rejected, not clipped. FC-339 retains vector normalization; individual probability validity does not prove normalization. FC-178 and FC-338 declare the candidate child once and selectively reexport the same type only after approval. No blanket exports. FC-169/170 and FC-177 retain conversion/allocation ownership. Scalar consumers require separate symbol-level review; no hardcoded consumer registry.

Expanded hypothetical overlay: 489 nodes, 589 edges, dependency-first layer sizes [144, 117, 96, 62, 36, 18, 10, 5, 1]; no cycles detected. This is a conservative responsibility overlay, not a verified Rust import graph. Direct imports versus validated input references remain to be decided; no edges admitted.

Approval package: AM402-01–08 and CA401-01–12 remain proposed. Owner approval must authorize the two new file contracts, six other amendments and atomic updates to inventory, signatures, work packages, exports and affected prerequisite routes. No existing identifier is renumbered. Approval is not evidence of compiled conformance. Exact type symbols, scalar consumer routes and generic allocation ownership remain open.
