# Batch 120 — Common architectural readiness decision

Archive-based reassessment of Batch 119; no fresh repository fetch or Rust execution. The review cycle is complete, not the architecture. D4 is not demonstrated. 487 matching canonical paths; 187 incomplete contracts with 312 anchors; remaining 300 are provisional/root, not certified. All 300 OVL, 20 CO and 36 DA identifiers occur in Common documents (occurrence is not closure). Batch 118 records 573 provisional edges; no new edge admitted. Batch 116 proposes 14 additional paths, not approved. Batch 119 records nine consumer cohorts, zero qualified for cutover.

## Release decision and ordered gates
| Gate | Blocking issue | Required evidence | Decision |
|---|---|---|---|
| G1 | Canonical numerical ownership and package layout | Approve or reject 14 proposed paths; exact signatures and package/feature graph | Open |
| G2 | Money and wire correctness | Signed allocation termination and conservation; exact decoding; explicit undefined arithmetic; Rust regression tests | Open |
| G3 | Prerequisite closure | Bind all 312 anchors; approve owners; qualify actual imports and collective graph | Open |
| G4 | Specialist conformance | Versioned reference data, typed failures, independent positive/negative vectors for each of sixteen foundations | Open |
| G5 | Consumer migration | Full call-site inventory, supported builds, historical byte and statement comparisons, offline compatibility | Open |
| G6 | Operational assurance | Reproducible builds, security review, resource budgets, concurrency and recovery evidence | Open |
| G7 | Independent admission | Evidence indexed by commit, toolchain, target, features, fixture digest and reviewer; explicit approval | Open |

G1 and G2 may proceed in parallel where interfaces are stable. G3 precedes dependent implementation admission; G4 and G5 may proceed cohort by cohort after prerequisites qualify. G6 applies throughout; G7 requires all applicable gates. Do not rewrite Ledger Core or committed financial facts. No implementation permission inferred from this review.

## Individual canonical readiness disposition
| Contract | Path | Prerequisite status | Admission evidence |
|---|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-002 | `src/numeric/decimal/parsing.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-003 | `src/numeric/decimal/comparison.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-005 | `src/numeric/decimal/canonical.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-006 | `src/numeric/integer/checked.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-007 | `src/numeric/integer/conversion.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-008 | `src/numeric/fractions/rational.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-009 | `src/numeric/fractions/ratio.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-010 | `src/numeric/fractions/percentage.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-011 | `src/numeric/precision/context.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-012 | `src/numeric/precision/exactness.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-013 | `src/numeric/precision/representability.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-014 | `src/numeric/precision/scale.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-015 | `src/numeric/rounding/modes.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-016 | `src/numeric/rounding/quantization.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-017 | `src/numeric/rounding/residual.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-019 | `src/numeric/approximation/finite.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-020 | `src/numeric/approximation/tolerance.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-021 | `src/numeric/approximation/interpolation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-022 | `src/numeric/approximation/solvers.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-023 | `src/numeric/approximation/transcendental.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-024 | `src/monetary/representation/amount.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-031 | `src/monetary/arithmetic/division.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-032 | `src/monetary/conversion/exact.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-034 | `src/monetary/conversion/quantized.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-035 | `src/monetary/allocation/proportional.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-036 | `src/monetary/allocation/weighted.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-037 | `src/monetary/allocation/remainder.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-039 | `src/monetary/validation/amount.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-041 | `src/monetary/validation/scale.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-042 | `src/foundation/types.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-043 | `src/foundation/semantics.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-044 | `src/foundation/invariants.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-045 | `src/foundation/capabilities.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-046 | `src/errors/arithmetic.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-047 | `src/errors/compatibility.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-048 | `src/errors/conversion.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-049 | `src/errors/representation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-050 | `src/errors/resource.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-051 | `src/errors/temporal.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-052 | `src/errors/validation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-053 | `src/primitives/identifiers/representation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-054 | `src/primitives/identifiers/namespace.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-055 | `src/primitives/identifiers/parsing.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-056 | `src/primitives/identifiers/validation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-057 | `src/primitives/identifiers/generation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-058 | `src/primitives/versions/representation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-059 | `src/primitives/versions/comparison.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-060 | `src/primitives/versions/progression.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-061 | `src/primitives/sequences/representation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-062 | `src/primitives/sequences/progression.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-064 | `src/primitives/ranges/bounds.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-065 | `src/primitives/ranges/intervals.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-066 | `src/primitives/values/comparison.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-067 | `src/primitives/values/presence.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-068 | `src/primitives/values/typed_value.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-069 | `src/accumulation/sum.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-070 | `src/accumulation/incremental.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-071 | `src/accumulation/keyed.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-072 | `src/accumulation/merge.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-073 | `src/accumulation/ordered.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-074 | `src/accumulation/signed_movement.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-075 | `src/temporal/civil_date.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-076 | `src/temporal/instant.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-077 | `src/temporal/duration.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-078 | `src/temporal/offset.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-079 | `src/temporal/interval.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-080 | `src/temporal/parsing.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-081 | `src/temporal/clocks/contract.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-082 | `src/temporal/clocks/supplied.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-083 | `src/temporal/clocks/system.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-084 | `src/cryptography/digest/algorithm.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-085 | `src/cryptography/digest/representation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-086 | `src/cryptography/digest/validation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-087 | `src/cryptography/hashing/sha256.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-088 | `src/cryptography/hashing/streaming.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-089 | `src/cryptography/hashing/verification.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-090 | `src/encoding/binary/base64.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-092 | `src/encoding/canonical/decimal.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-093 | `src/encoding/canonical/integer.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-094 | `src/encoding/canonical/ordering.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-095 | `src/encoding/canonical/text.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-096 | `src/encoding/structured/extraction.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-097 | `src/encoding/structured/presence.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-098 | `src/encoding/structured/validation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-099 | `src/validation/numeric.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-100 | `src/validation/presence.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-101 | `src/validation/range.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-102 | `src/validation/resource_budget.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-103 | `src/validation/text.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-104 | `src/compatibility/deprecated_exports.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-105 | `src/compatibility/legacy_decimal.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-107 | `src/compatibility/legacy_identifier.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-108 | `src/compatibility/legacy_payload.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-109 | `src/compatibility/legacy_rounding.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-111 | `src/accumulation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-112 | `src/compatibility/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-113 | `src/cryptography/digest/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-114 | `src/cryptography/hashing/mod.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-115 | `src/cryptography/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-116 | `src/encoding/binary/mod.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-117 | `src/encoding/canonical/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-118 | `src/encoding/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-119 | `src/encoding/structured/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-120 | `src/errors/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-121 | `src/foundation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-122 | `src/monetary/allocation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-123 | `src/monetary/arithmetic/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-124 | `src/monetary/conversion/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-125 | `src/monetary/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-126 | `src/monetary/representation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-127 | `src/monetary/validation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-128 | `src/numeric/approximation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-129 | `src/numeric/decimal/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-130 | `src/numeric/fractions/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-131 | `src/numeric/integer/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-132 | `src/numeric/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-133 | `src/numeric/precision/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-134 | `src/numeric/rounding/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-135 | `src/primitives/identifiers/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-136 | `src/primitives/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-137 | `src/primitives/ranges/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-138 | `src/primitives/sequences/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-139 | `src/primitives/values/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-140 | `src/primitives/versions/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-141 | `src/temporal/clocks/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-142 | `src/temporal/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-143 | `src/validation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-144 | `src/clock.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-145 | `src/currencies.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-146 | `src/iso_currencies.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-147 | `src/dates.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-148 | `src/document_money.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-149 | `src/fx.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-150 | `src/hash.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-151 | `src/ids.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-152 | `src/ledger.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-153 | `src/money.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-154 | `src/normal.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-155 | `src/numbers.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-156 | `src/lib.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-157 | `src/currency/compatibility/legacy.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-158 | `src/currency/compatibility/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-159 | `src/currency/conversion/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-160 | `src/currency/conversion/rates.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-161 | `src/currency/conversion/redenomination.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-162 | `src/currency/conversion/rounding.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-163 | `src/currency/denomination/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-164 | `src/currency/denomination/subdivision.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-165 | `src/currency/identity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-166 | `src/currency/identity/registry.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-167 | `src/currency/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-168 | `src/units/conversion/affine.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-169 | `src/units/conversion/contextual.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-170 | `src/units/conversion/linear.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-171 | `src/units/conversion/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-172 | `src/units/dimensions/algebra.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-173 | `src/units/dimensions/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-174 | `src/units/identity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-175 | `src/units/identity/registry.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-176 | `src/units/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-177 | `src/units/quantities/allocation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-178 | `src/units/quantities/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-179 | `src/calendar/business/adjustment.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-180 | `src/calendar/business/editions.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-181 | `src/calendar/business/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-182 | `src/calendar/civil/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-183 | `src/calendar/civil/validation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-184 | `src/calendar/compatibility/legacy.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-185 | `src/calendar/compatibility/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-186 | `src/calendar/day_count/conventions.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-187 | `src/calendar/day_count/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-188 | `src/calendar/intervals/boundaries.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-189 | `src/calendar/intervals/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-190 | `src/calendar/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-191 | `src/calendar/temporal/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-192 | `src/calendar/temporal/zones.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-193 | `src/jurisdiction/applicability/context.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-196 | `src/jurisdiction/authority/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-199 | `src/jurisdiction/identity/authority.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-200 | `src/jurisdiction/identity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-201 | `src/jurisdiction/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-202 | `src/jurisdiction/registry/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-203 | `src/jurisdiction/registry/validation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-204 | `src/jurisdiction/territory/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-207 | `src/jurisdiction/validity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-208 | `src/classification/codes/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-209 | `src/classification/codes/validation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-211 | `src/classification/concepts/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-212 | `src/classification/extensions/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-213 | `src/classification/extensions/namespaces.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-214 | `src/classification/history/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-215 | `src/classification/history/retirement.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-216 | `src/classification/labels/localisation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-217 | `src/classification/labels/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-219 | `src/classification/mappings/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-220 | `src/classification/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-221 | `src/classification/schemes/identity.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-222 | `src/classification/schemes/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-224 | `src/standards/adoption/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-225 | `src/standards/editions/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-226 | `src/standards/editions/validity.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-227 | `src/standards/identity/issuers.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-228 | `src/standards/identity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-229 | `src/standards/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-230 | `src/standards/policy/evidence.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-231 | `src/standards/policy/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-232 | `src/standards/provisions/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-233 | `src/standards/provisions/references.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-234 | `src/standards/registry/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-235 | `src/standards/registry/validation.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-236 | `src/standards/relationships/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-237 | `src/standards/relationships/supersession.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-240 | `src/internationalisation/currency/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-241 | `src/internationalisation/currency/presentation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-242 | `src/internationalisation/dates/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-243 | `src/internationalisation/dates/presentation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-244 | `src/internationalisation/locale/identity.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-245 | `src/internationalisation/locale/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-246 | `src/internationalisation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-248 | `src/internationalisation/numbers/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-250 | `src/internationalisation/text/direction.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-251 | `src/internationalisation/text/messages.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-252 | `src/internationalisation/text/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-253 | `src/commodities/delivery/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-254 | `src/commodities/delivery/reference.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-255 | `src/commodities/grades/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-256 | `src/commodities/grades/specifications.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-257 | `src/commodities/history/mapping.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-258 | `src/commodities/history/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-259 | `src/commodities/identity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-260 | `src/commodities/identity/registry.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-261 | `src/commodities/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-262 | `src/commodities/pricing/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-263 | `src/commodities/pricing/reference.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-264 | `src/commodities/quality/evidence.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-265 | `src/commodities/quality/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-266 | `src/commodities/quantity/basis.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-267 | `src/commodities/quantity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-268 | `src/contracts/amendments/lineage.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-269 | `src/contracts/amendments/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-270 | `src/contracts/evidence/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-271 | `src/contracts/evidence/validation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-272 | `src/contracts/identity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-273 | `src/contracts/identity/revisions.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-274 | `src/contracts/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-275 | `src/contracts/terms/consideration.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-276 | `src/contracts/terms/contingencies.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-277 | `src/contracts/terms/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-278 | `src/contracts/terms/rights.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-279 | `src/contracts/terms/schedules.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-281 | `src/financial_instruments/classification/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-282 | `src/financial_instruments/history/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-283 | `src/financial_instruments/history/revisions.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-284 | `src/financial_instruments/identity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-285 | `src/financial_instruments/identity/registry.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-286 | `src/financial_instruments/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-288 | `src/financial_instruments/terms/collective.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-290 | `src/financial_instruments/terms/debt.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-292 | `src/financial_instruments/terms/equity.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-293 | `src/financial_instruments/terms/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-294 | `src/economic_events/effects/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-295 | `src/economic_events/effects/references.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-296 | `src/economic_events/evidence/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-297 | `src/economic_events/evidence/provenance.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-298 | `src/economic_events/facts/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-299 | `src/economic_events/facts/resources.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-300 | `src/economic_events/identity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-301 | `src/economic_events/identity/occurrence.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-302 | `src/economic_events/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-303 | `src/economic_events/relationships/causality.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-304 | `src/economic_events/relationships/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-307 | `src/economic_events/temporal/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-311 | `src/financial_math/curves/interpolation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-312 | `src/financial_math/curves/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-313 | `src/financial_math/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-314 | `src/financial_math/rates/conventions.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-315 | `src/financial_math/rates/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-316 | `src/financial_math/results/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-317 | `src/financial_math/results/quantisation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-319 | `src/financial_math/schedules/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-322 | `src/financial_math/solvers/irr.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-323 | `src/financial_math/solvers/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-324 | `src/financial_math/time_value/discounting.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-325 | `src/financial_math/time_value/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-326 | `src/statistics/aggregation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-328 | `src/statistics/descriptive/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-329 | `src/statistics/descriptive/moments.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-330 | `src/statistics/distributions/continuous.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-331 | `src/statistics/distributions/discrete.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-332 | `src/statistics/distributions/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-333 | `src/statistics/estimation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-334 | `src/statistics/estimation/regression.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-335 | `src/statistics/forecasting/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-336 | `src/statistics/forecasting/time_series.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-337 | `src/statistics/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-338 | `src/statistics/probability/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-339 | `src/statistics/probability/weights.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-340 | `src/statistics/ranking/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-341 | `src/statistics/ranking/quantiles.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-342 | `src/statistics/sampling/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-345 | `src/statistics/uncertainty/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-347 | `src/actuarial/annuities/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-348 | `src/actuarial/assumptions/editions.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-349 | `src/actuarial/assumptions/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-353 | `src/actuarial/experience/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-354 | `src/actuarial/life_tables/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-355 | `src/actuarial/life_tables/validation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-356 | `src/actuarial/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-357 | `src/actuarial/models/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-358 | `src/actuarial/models/projection.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-359 | `src/actuarial/results/assurance.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-360 | `src/actuarial/results/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-361 | `src/actuarial/survival/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-362 | `src/actuarial/survival/transitions.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-363 | `src/market_data/curves/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-364 | `src/market_data/curves/observations.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-365 | `src/market_data/datasets/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-366 | `src/market_data/datasets/portability.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-369 | `src/market_data/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-370 | `src/market_data/observations/identity.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-371 | `src/market_data/observations/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-372 | `src/market_data/observations/time.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-373 | `src/market_data/quality/eligibility.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-374 | `src/market_data/quality/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-375 | `src/market_data/quotes/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-377 | `src/market_data/selection/evidence.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-378 | `src/market_data/selection/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-379 | `src/market_data/series/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-380 | `src/market_data/series/revisions.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-381 | `src/valuation/approaches/cost.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-382 | `src/valuation/approaches/income.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-383 | `src/valuation/approaches/market.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-384 | `src/valuation/approaches/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-385 | `src/valuation/history/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-386 | `src/valuation/history/reproduction.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-387 | `src/valuation/inputs/evidence.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-388 | `src/valuation/inputs/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-390 | `src/valuation/measurement/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-392 | `src/valuation/methods/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-393 | `src/valuation/methods/registry.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-394 | `src/valuation/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-395 | `src/valuation/pricing/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-396 | `src/valuation/pricing/options.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-397 | `src/valuation/results/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-398 | `src/valuation/results/quantisation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-399 | `src/valuation/uncertainty/mod.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-401 | `COMMON-DESIGN.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-402 | `Cargo.toml` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-403 | `benches/accumulation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-404 | `benches/allocation.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-405 | `benches/encoding.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-406 | `benches/hashing.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-407 | `benches/identifiers.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-408 | `benches/monetary.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-409 | `benches/numerical.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-411 | `examples/exact_money.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-416 | `test_vectors/arithmetic/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-417 | `test_vectors/compatibility/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-418 | `test_vectors/cryptographic/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-419 | `test_vectors/manifest.json` | Provisional/root | Confirm root or provider qualification; validate artifact against normative requirement |
| FC-420 | `test_vectors/monetary/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-421 | `test_vectors/temporal/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-422 | `tests/allocation/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-423 | `tests/arithmetic/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-424 | `tests/compatibility/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-425 | `tests/concurrency/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-426 | `tests/conformance.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-427 | `tests/conformance/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-428 | `tests/cross_component.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-429 | `tests/cryptography/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-430 | `tests/determinism/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-431 | `tests/encoding/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-432 | `tests/identifiers/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-433 | `tests/monetary/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-434 | `tests/precision/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-435 | `tests/properties/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-436 | `tests/resource_limits/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-437 | `tests/secret.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-438 | `tests/specialists.rs` | Provisional/root | Confirm root or provider qualification; execute and record conformance evidence |
| FC-439 | `tests/temporal/cases.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-441 | `test_vectors/currency/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-442 | `tests/currency/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-445 | `tests/financial_instruments/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-447 | `test_vectors/units/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-448 | `tests/units/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-450 | `test_vectors/commodities/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-451 | `tests/commodities/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-454 | `tests/jurisdiction/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-456 | `test_vectors/calendar/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-457 | `tests/calendar/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-459 | `test_vectors/classification/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-460 | `tests/classification/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-462 | `test_vectors/standards/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-463 | `tests/standards/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-465 | `test_vectors/market_data/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-466 | `tests/market_data/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-468 | `test_vectors/valuation/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-469 | `tests/valuation/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-471 | `test_vectors/financial_math/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-472 | `tests/financial_math/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-474 | `test_vectors/actuarial/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-475 | `tests/actuarial/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-477 | `test_vectors/economic_events/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-478 | `tests/economic_events/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-480 | `test_vectors/contracts/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-481 | `tests/contracts/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-483 | `test_vectors/statistics/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-484 | `tests/statistics/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-486 | `test_vectors/internationalisation/vectors.json` | Incomplete | Resolve indexed anchors; bind exact interface; validate artifact against normative requirement |
| FC-487 | `tests/internationalisation/contracts.rs` | Incomplete | Resolve indexed anchors; bind exact interface; execute and record conformance evidence |

## Next work
Proposed Batch 121: resolve package allocation and numerical ownership with explicit approval; then qualify exact Money and Wire regression evidence. No D4 promotion, no source change, no new canonical identifiers.


## Batch 143 — Collective readiness reassessment

See `assurance/COLLECTIVE-READINESS-REASSESSMENT.md` for seven open gates, sixteen specialist release blockers and 487 individual inherited dispositions. No production readiness or implementation admission promoted. Archive-only review; no fresh source or Rust tests.


## Batch 170 — Collective consistency

See `assurance/COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md` for twelve proposed precedence decisions, implementation entry sequence and evidence record contract. Exact original row coverage 312/312; no closure, dependency admission or source changes. All seven gates remain open.


## Batch 174 — G4 specialist qualification

See `assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md`: 16 specialist triplets (48 canonical paths), 96 original prerequisite rows and 48 proposed positive/negative/metamorphic cases. All not run; G4 open. No fresh source inspection or dependency admission.


## Batch 177 — G7 handover
See `common/rust/crates/common/assurance/G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md` for the digest-bound six-gate evidence index, rejection criteria and implementation handover. All seven gates remain open. Independent review and explicit implementation authorisation are outstanding. No source or dependency admission; 487 canonical paths and 312 assessed prerequisites retain prior status.
