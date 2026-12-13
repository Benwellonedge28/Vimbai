# File-wave traceability — Batch 59

Provisional scheduling index derived from existing FC paths, not a resolved dependency graph. Wave denotes final qualification target; tests and fixtures must be developed alongside their implementation, not deferred until W09. W08 legacy files remain buildable from W00. Module declarations and manifests must be introduced incrementally. No source changes. Existing FC contracts control acceptance; anchors below are not verified imports. Resolve each anchor to an actual symbol and reject cycles before implementation.

## Candidate files

| ID | Path | Wave | Existing prerequisite anchor | Existing acceptance counterexample |
|---|---|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | W01 | numeric/integer/checked | Equal values with different scales compare equal; huge coefficient survives. |
| FC-002 | `src/numeric/decimal/parsing.rs` | W01 | numeric/decimal/representation | Reject NaN, infinity and ambiguous separators. |
| FC-003 | `src/numeric/decimal/comparison.rs` | W01 | numeric/decimal/representation | Compare negative values and unequal scales without rounding. |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | W01 | numeric/fractions/rational | 1/3 remains rational; 0.1+0.2 equals 0.3. |
| FC-005 | `src/numeric/decimal/canonical.rs` | W01 | numeric/decimal/representation | Negative zero and trailing zeros normalize under same version. |
| FC-006 | `src/numeric/integer/checked.rs` | W01 | none | Maximum bounded integer plus one never wraps. |
| FC-007 | `src/numeric/integer/conversion.rs` | W01 | numeric/integer/checked | Negative to unsigned fails. |
| FC-008 | `src/numeric/fractions/rational.rs` | W01 | numeric/integer/checked | 2/6 equals 1/3; zero denominator rejected. |
| FC-009 | `src/numeric/fractions/ratio.rs` | W01 | numeric/fractions/rational | 0/0 is not zero. |
| FC-010 | `src/numeric/fractions/percentage.rs` | W01 | numeric/fractions/ratio | 1/8 converts to 12.5 percent exactly. |
| FC-011 | `src/numeric/precision/context.rs` | W01 | numeric/rounding/modes | Concurrent contexts cannot change each other. |
| FC-012 | `src/numeric/precision/exactness.rs` | W01 | numeric/precision/context | Rounded 1/3 never marked exact. |
| FC-013 | `src/numeric/precision/representability.rs` | W01 | numeric/fractions/rational | 1/8 terminates; 1/3 does not. |
| FC-014 | `src/numeric/precision/scale.rs` | W01 | numeric/integer/checked | Extreme scale difference fails explicitly. |
| FC-015 | `src/numeric/rounding/modes.rs` | W01 | none | Half-even and half-away distinguish 2.5. |
| FC-016 | `src/numeric/rounding/quantization.rs` | W01 | numeric/rounding/modes | Negative ties obey selected mode. |
| FC-017 | `src/numeric/rounding/residual.rs` | W01 | numeric/fractions/rational | Residual reconstructs original 1/3 exactly. |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | W01 | numeric/decimal/comparison | Reject inverted interval. |
| FC-019 | `src/numeric/approximation/finite.rs` | W01 | numeric/approximation/error_bounds | Overflow cannot become infinity. |
| FC-020 | `src/numeric/approximation/tolerance.rs` | W01 | numeric/approximation/error_bounds | Zero tolerance cannot accept nonzero residual. |
| FC-021 | `src/numeric/approximation/interpolation.rs` | W01 | numeric/fractions/rational | Linear midpoint exact; duplicate abscissa rejected. |
| FC-022 | `src/numeric/approximation/solvers.rs` | W01 | numeric/approximation/tolerance | Nonconvergent function returns failure. |
| FC-023 | `src/numeric/approximation/transcendental.rs` | W01 | numeric/approximation/error_bounds | log(1)=0; log(0) rejected. |
| FC-024 | `src/monetary/representation/amount.rs` | W01 | numeric/decimal/representation | More than six fractional places retained internally. |
| FC-025 | `src/monetary/representation/currency_amount.rs` | W01 | monetary/representation/amount | Same code reused historically does not imply same currency. |
| FC-026 | `src/monetary/representation/signed_amount.rs` | W01 | monetary/representation/amount | Negative values retained without imposing ledger side rules. |
| FC-027 | `src/monetary/arithmetic/addition.rs` | W01 | monetary/validation/currency_compatibility | USD plus EUR rejected. |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | W01 | monetary/validation/currency_compatibility | Smaller minus larger yields negative amount. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | W01 | monetary/validation/currency_compatibility | Different historical identities rejected. |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | W01 | numeric/fractions/rational | Multiply 0.01 by 1/3 retains exact intermediate. |
| FC-031 | `src/monetary/arithmetic/division.rs` | W01 | numeric/fractions/rational | Division by zero typed failure. |
| FC-032 | `src/monetary/conversion/exact.rs` | W01 | numeric/precision/representability | Reject lossy fixed-scale conversion. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | W01 | monetary/arithmetic/subtraction | One smallest nonzero residual detected. |
| FC-034 | `src/monetary/conversion/quantized.rs` | W01 | numeric/rounding/quantization | Six-place boundary rejects or explicitly quantizes per version. |
| FC-035 | `src/monetary/allocation/proportional.rs` | W01 | monetary/allocation/remainder | Split 0.01 across three recipients conserves total. |
| FC-036 | `src/monetary/allocation/weighted.rs` | W01 | monetary/allocation/proportional | Zero weight receives no allocation. |
| FC-037 | `src/monetary/allocation/remainder.rs` | W01 | numeric/rounding/residual | Permutation preserves recipient results. |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | W01 | monetary/arithmetic/addition | One-unit shortfall rejected. |
| FC-039 | `src/monetary/validation/amount.rs` | W01 | monetary/representation/amount | Negative amount valid as generic Money. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | W01 | monetary/representation/currency_amount | Reused code does not imply compatibility. |
| FC-041 | `src/monetary/validation/scale.rs` | W01 | numeric/precision/scale | Trailing zero accepted if lossless; nonzero excess rejected. |
| FC-042 | `src/foundation/types.rs` | W01 | numeric representation | Reject constructing a monetary value through a generic unchecked scalar. |
| FC-043 | `src/foundation/semantics.rs` | W01 | version representation | Reject interpreting an unknown precision convention as exact. |
| FC-044 | `src/foundation/invariants.rs` | W01 | errors/validation | One failed predicate cannot yield success. |
| FC-045 | `src/foundation/capabilities.rs` | W01 | foundation/semantics | Reject unsupported exact conversion instead of rounding. |
| FC-046 | `src/errors/arithmetic.rs` | W01 | none | Division by zero distinct from nonconvergence. |
| FC-047 | `src/errors/compatibility.rs` | W01 | none | Unknown format remains unsupported. |
| FC-048 | `src/errors/conversion.rs` | W01 | none | Precision loss distinct from currency mismatch. |
| FC-049 | `src/errors/representation.rs` | W01 | none | Malformed decimal does not leak original sensitive text. |
| FC-050 | `src/errors/resource.rs` | W01 | none | Memory budget failure is not zero result. |
| FC-051 | `src/errors/temporal.rs` | W01 | none | Ambiguous local time not silently resolved. |
| FC-052 | `src/errors/validation.rs` | W01 | none | Missing evidence differs from false predicate. |
| FC-053 | `src/primitives/identifiers/representation.rs` | W02 | errors/representation | Same bytes in two namespaces remain distinct. |
| FC-054 | `src/primitives/identifiers/namespace.rs` | W02 | errors/validation | Book identifier cannot authorize access. |
| FC-055 | `src/primitives/identifiers/parsing.rs` | W02 | identifiers/representation | Reject trailing unexpected bytes. |
| FC-056 | `src/primitives/identifiers/validation.rs` | W02 | identifiers/namespace | Structurally valid unknown account is not verified existent. |
| FC-057 | `src/primitives/identifiers/generation.rs` | W02 | identifiers/representation | Repeated supplied entropy cannot guarantee uniqueness. |
| FC-058 | `src/primitives/versions/representation.rs` | W02 | errors/representation | Reject negative version component where unsigned required. |
| FC-059 | `src/primitives/versions/comparison.rs` | W02 | versions/representation | Opaque revision cannot be compared numerically. |
| FC-060 | `src/primitives/versions/progression.rs` | W02 | versions/representation | Maximum bounded version fails on increment. |
| FC-061 | `src/primitives/sequences/representation.rs` | W02 | errors/representation | Different scopes remain distinct. |
| FC-062 | `src/primitives/sequences/progression.rs` | W02 | sequences/representation | Concurrent callers may propose same successor; DB resolves. |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | W02 | sequences/representation | Maximum bounded sequence never wraps to genesis. |
| FC-064 | `src/primitives/ranges/bounds.rs` | W02 | errors/representation | Unbounded lower endpoint differs from zero. |
| FC-065 | `src/primitives/ranges/intervals.rs` | W02 | ranges/bounds | Adjacent half-open intervals do not overlap. |
| FC-066 | `src/primitives/values/comparison.rs` | W02 | values/typed_value | USD and EUR cannot be ordered as amounts. |
| FC-067 | `src/primitives/values/presence.rs` | W02 | errors/representation | Unknown amount not replaced with zero. |
| FC-068 | `src/primitives/values/typed_value.rs` | W02 | foundation/types | Generic wrapper cannot manufacture validated Money. |
| FC-069 | `src/accumulation/sum.rs` | W01 | numeric/decimal arithmetic | Cancellation of large opposite amounts retains small residual. |
| FC-070 | `src/accumulation/incremental.rs` | W01 | accumulation/sum | Rejected currency input leaves total unchanged. |
| FC-071 | `src/accumulation/keyed.rs` | W01 | accumulation/incremental | Identical account labels in different scopes remain separate. |
| FC-072 | `src/accumulation/merge.rs` | W01 | accumulation/sum | Different partitionings yield identical exact total. |
| FC-073 | `src/accumulation/ordered.rs` | W01 | primitives/sequences | Reordered transport cannot establish ledger order. |
| FC-074 | `src/accumulation/signed_movement.rs` | W01 | accumulation/sum | Net zero does not prove valid double entry. |
| FC-075 | `src/temporal/civil_date.rs` | W02 | errors/temporal | Reject February 30 in Gregorian calendar. |
| FC-076 | `src/temporal/instant.rs` | W02 | errors/temporal | Equal instants do not establish transaction identity. |
| FC-077 | `src/temporal/duration.rs` | W02 | numeric representation | One month cannot silently become 30 days. |
| FC-078 | `src/temporal/offset.rs` | W02 | errors/temporal | Same offset does not imply same zone. |
| FC-079 | `src/temporal/interval.rs` | W02 | primitives/ranges/intervals | Adjacent half-open reporting windows avoid double counting. |
| FC-080 | `src/temporal/parsing.rs` | W02 | temporal/instant and civil_date | Reject ambiguous local timestamp when instant required. |
| FC-081 | `src/temporal/clocks/contract.rs` | W02 | temporal/instant and duration | Wall clock cannot supply monotonic elapsed guarantee. |
| FC-082 | `src/temporal/clocks/supplied.rs` | W02 | clocks/contract | Replay produces identical observations. |
| FC-083 | `src/temporal/clocks/system.rs` | W02 | clocks/contract | Clock rollback does not establish reversed ledger sequence. |
| FC-084 | `src/cryptography/digest/algorithm.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-085 | `src/cryptography/digest/representation.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-086 | `src/cryptography/digest/validation.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-087 | `src/cryptography/hashing/sha256.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-088 | `src/cryptography/hashing/streaming.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-089 | `src/cryptography/hashing/verification.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-090 | `src/encoding/binary/base64.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-092 | `src/encoding/canonical/decimal.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-093 | `src/encoding/canonical/integer.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-094 | `src/encoding/canonical/ordering.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-095 | `src/encoding/canonical/text.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-096 | `src/encoding/structured/extraction.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-097 | `src/encoding/structured/presence.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-098 | `src/encoding/structured/validation.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-099 | `src/validation/numeric.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-100 | `src/validation/presence.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-101 | `src/validation/range.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-102 | `src/validation/resource_budget.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-103 | `src/validation/text.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-104 | `src/compatibility/deprecated_exports.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-105 | `src/compatibility/legacy_decimal.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-107 | `src/compatibility/legacy_identifier.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-108 | `src/compatibility/legacy_payload.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-109 | `src/compatibility/legacy_rounding.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-111 | `src/accumulation/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-112 | `src/compatibility/mod.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-113 | `src/cryptography/digest/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-114 | `src/cryptography/hashing/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-115 | `src/cryptography/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-116 | `src/encoding/binary/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-117 | `src/encoding/canonical/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-118 | `src/encoding/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-119 | `src/encoding/structured/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-120 | `src/errors/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-121 | `src/foundation/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-122 | `src/monetary/allocation/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-123 | `src/monetary/arithmetic/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-124 | `src/monetary/conversion/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-125 | `src/monetary/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-126 | `src/monetary/representation/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-127 | `src/monetary/validation/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-128 | `src/numeric/approximation/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-129 | `src/numeric/decimal/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-130 | `src/numeric/fractions/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-131 | `src/numeric/integer/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-132 | `src/numeric/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-133 | `src/numeric/precision/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-134 | `src/numeric/rounding/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-135 | `src/primitives/identifiers/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-136 | `src/primitives/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-137 | `src/primitives/ranges/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-138 | `src/primitives/sequences/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-139 | `src/primitives/values/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-140 | `src/primitives/versions/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-141 | `src/temporal/clocks/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-142 | `src/temporal/mod.rs` | W02 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-143 | `src/validation/mod.rs` | W01 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-144 | `src/clock.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-145 | `src/currencies.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-146 | `src/iso_currencies.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-147 | `src/dates.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-148 | `src/document_money.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-149 | `src/fx.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-150 | `src/hash.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-151 | `src/ids.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-152 | `src/ledger.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-153 | `src/money.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-154 | `src/normal.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-155 | `src/numbers.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-156 | `src/lib.rs` | W08 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-157 | `src/currency/compatibility/legacy.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-158 | `src/currency/compatibility/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-159 | `src/currency/conversion/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-160 | `src/currency/conversion/rates.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-161 | `src/currency/conversion/redenomination.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-162 | `src/currency/conversion/rounding.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-163 | `src/currency/denomination/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-164 | `src/currency/denomination/subdivision.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-165 | `src/currency/identity/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-166 | `src/currency/identity/registry.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-167 | `src/currency/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-168 | `src/units/conversion/affine.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-169 | `src/units/conversion/contextual.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-170 | `src/units/conversion/linear.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-171 | `src/units/conversion/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-172 | `src/units/dimensions/algebra.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-173 | `src/units/dimensions/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-174 | `src/units/identity/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-175 | `src/units/identity/registry.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-176 | `src/units/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-177 | `src/units/quantities/allocation.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-178 | `src/units/quantities/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-179 | `src/calendar/business/adjustment.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-180 | `src/calendar/business/editions.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-181 | `src/calendar/business/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-182 | `src/calendar/civil/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-183 | `src/calendar/civil/validation.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-184 | `src/calendar/compatibility/legacy.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-185 | `src/calendar/compatibility/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-186 | `src/calendar/day_count/conventions.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-187 | `src/calendar/day_count/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-188 | `src/calendar/intervals/boundaries.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-189 | `src/calendar/intervals/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-190 | `src/calendar/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-191 | `src/calendar/temporal/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-192 | `src/calendar/temporal/zones.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-193 | `src/jurisdiction/applicability/context.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-196 | `src/jurisdiction/authority/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-199 | `src/jurisdiction/identity/authority.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-200 | `src/jurisdiction/identity/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-201 | `src/jurisdiction/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-202 | `src/jurisdiction/registry/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-203 | `src/jurisdiction/registry/validation.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-204 | `src/jurisdiction/territory/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-207 | `src/jurisdiction/validity/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-208 | `src/classification/codes/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-209 | `src/classification/codes/validation.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-210 | `src/classification/concepts/hierarchy.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-211 | `src/classification/concepts/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-212 | `src/classification/extensions/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-213 | `src/classification/extensions/namespaces.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-214 | `src/classification/history/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-215 | `src/classification/history/retirement.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-216 | `src/classification/labels/localisation.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-217 | `src/classification/labels/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-218 | `src/classification/mappings/crosswalk.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-219 | `src/classification/mappings/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-220 | `src/classification/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-221 | `src/classification/schemes/identity.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-222 | `src/classification/schemes/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-224 | `src/standards/adoption/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-225 | `src/standards/editions/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-226 | `src/standards/editions/validity.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-227 | `src/standards/identity/issuers.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-228 | `src/standards/identity/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-229 | `src/standards/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-230 | `src/standards/policy/evidence.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-231 | `src/standards/policy/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-232 | `src/standards/provisions/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-233 | `src/standards/provisions/references.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-234 | `src/standards/registry/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-235 | `src/standards/registry/validation.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-236 | `src/standards/relationships/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-237 | `src/standards/relationships/supersession.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-240 | `src/internationalisation/currency/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-241 | `src/internationalisation/currency/presentation.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-242 | `src/internationalisation/dates/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-243 | `src/internationalisation/dates/presentation.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-244 | `src/internationalisation/locale/identity.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-245 | `src/internationalisation/locale/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-246 | `src/internationalisation/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-248 | `src/internationalisation/numbers/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-250 | `src/internationalisation/text/direction.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-251 | `src/internationalisation/text/messages.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-252 | `src/internationalisation/text/mod.rs` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-253 | `src/commodities/delivery/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-254 | `src/commodities/delivery/reference.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-255 | `src/commodities/grades/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-256 | `src/commodities/grades/specifications.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-257 | `src/commodities/history/mapping.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-258 | `src/commodities/history/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-259 | `src/commodities/identity/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-260 | `src/commodities/identity/registry.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-261 | `src/commodities/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-262 | `src/commodities/pricing/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-263 | `src/commodities/pricing/reference.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-264 | `src/commodities/quality/evidence.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-265 | `src/commodities/quality/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-266 | `src/commodities/quantity/basis.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-267 | `src/commodities/quantity/mod.rs` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-268 | `src/contracts/amendments/lineage.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-269 | `src/contracts/amendments/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-270 | `src/contracts/evidence/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-271 | `src/contracts/evidence/validation.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-272 | `src/contracts/identity/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-273 | `src/contracts/identity/revisions.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-274 | `src/contracts/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-275 | `src/contracts/terms/consideration.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-276 | `src/contracts/terms/contingencies.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-277 | `src/contracts/terms/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-278 | `src/contracts/terms/rights.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-279 | `src/contracts/terms/schedules.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-281 | `src/financial_instruments/classification/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-282 | `src/financial_instruments/history/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-283 | `src/financial_instruments/history/revisions.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-284 | `src/financial_instruments/identity/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-285 | `src/financial_instruments/identity/registry.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-286 | `src/financial_instruments/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-288 | `src/financial_instruments/terms/collective.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-290 | `src/financial_instruments/terms/debt.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-292 | `src/financial_instruments/terms/equity.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-293 | `src/financial_instruments/terms/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-294 | `src/economic_events/effects/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-295 | `src/economic_events/effects/references.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-296 | `src/economic_events/evidence/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-297 | `src/economic_events/evidence/provenance.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-298 | `src/economic_events/facts/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-299 | `src/economic_events/facts/resources.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-300 | `src/economic_events/identity/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-301 | `src/economic_events/identity/occurrence.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-302 | `src/economic_events/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-303 | `src/economic_events/relationships/causality.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-304 | `src/economic_events/relationships/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-307 | `src/economic_events/temporal/mod.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-311 | `src/financial_math/curves/interpolation.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-312 | `src/financial_math/curves/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-313 | `src/financial_math/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-314 | `src/financial_math/rates/conventions.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-315 | `src/financial_math/rates/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-316 | `src/financial_math/results/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-317 | `src/financial_math/results/quantisation.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-319 | `src/financial_math/schedules/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-322 | `src/financial_math/solvers/irr.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-323 | `src/financial_math/solvers/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-324 | `src/financial_math/time_value/discounting.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-325 | `src/financial_math/time_value/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-326 | `src/statistics/aggregation/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-328 | `src/statistics/descriptive/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-329 | `src/statistics/descriptive/moments.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-330 | `src/statistics/distributions/continuous.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-331 | `src/statistics/distributions/discrete.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-332 | `src/statistics/distributions/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-333 | `src/statistics/estimation/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-334 | `src/statistics/estimation/regression.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-335 | `src/statistics/forecasting/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-336 | `src/statistics/forecasting/time_series.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-337 | `src/statistics/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-338 | `src/statistics/probability/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-339 | `src/statistics/probability/weights.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-340 | `src/statistics/ranking/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-341 | `src/statistics/ranking/quantiles.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-342 | `src/statistics/sampling/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-345 | `src/statistics/uncertainty/mod.rs` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-347 | `src/actuarial/annuities/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-348 | `src/actuarial/assumptions/editions.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-349 | `src/actuarial/assumptions/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-353 | `src/actuarial/experience/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-354 | `src/actuarial/life_tables/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-355 | `src/actuarial/life_tables/validation.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-356 | `src/actuarial/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-357 | `src/actuarial/models/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-358 | `src/actuarial/models/projection.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-359 | `src/actuarial/results/assurance.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-360 | `src/actuarial/results/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-361 | `src/actuarial/survival/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-362 | `src/actuarial/survival/transitions.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-363 | `src/market_data/curves/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-364 | `src/market_data/curves/observations.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-365 | `src/market_data/datasets/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-366 | `src/market_data/datasets/portability.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-369 | `src/market_data/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-370 | `src/market_data/observations/identity.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-371 | `src/market_data/observations/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-372 | `src/market_data/observations/time.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-373 | `src/market_data/quality/eligibility.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-374 | `src/market_data/quality/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-375 | `src/market_data/quotes/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-376 | `src/market_data/quotes/normalisation.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-377 | `src/market_data/selection/evidence.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-378 | `src/market_data/selection/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-379 | `src/market_data/series/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-380 | `src/market_data/series/revisions.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-381 | `src/valuation/approaches/cost.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-382 | `src/valuation/approaches/income.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-383 | `src/valuation/approaches/market.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-384 | `src/valuation/approaches/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-385 | `src/valuation/history/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-386 | `src/valuation/history/reproduction.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-387 | `src/valuation/inputs/evidence.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-388 | `src/valuation/inputs/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-390 | `src/valuation/measurement/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-391 | `src/valuation/measurement/recoverable.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-392 | `src/valuation/methods/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-393 | `src/valuation/methods/registry.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-394 | `src/valuation/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-395 | `src/valuation/pricing/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-396 | `src/valuation/pricing/options.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-397 | `src/valuation/results/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-398 | `src/valuation/results/quantisation.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-399 | `src/valuation/uncertainty/mod.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-401 | `COMMON-DESIGN.md` | W00 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-402 | `Cargo.toml` | W00 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-403 | `benches/accumulation.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-404 | `benches/allocation.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-405 | `benches/encoding.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-406 | `benches/hashing.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-407 | `benches/identifiers.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-408 | `benches/monetary.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-409 | `benches/numerical.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-411 | `examples/exact_money.rs` | W00 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | W00 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | W00 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | W00 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | W00 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-416 | `test_vectors/arithmetic/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-417 | `test_vectors/compatibility/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-418 | `test_vectors/cryptographic/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-419 | `test_vectors/manifest.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-420 | `test_vectors/monetary/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-421 | `test_vectors/temporal/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-422 | `tests/allocation/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-423 | `tests/arithmetic/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-424 | `tests/compatibility/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-425 | `tests/concurrency/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-426 | `tests/conformance.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-427 | `tests/conformance/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-428 | `tests/cross_component.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-429 | `tests/cryptography/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-430 | `tests/determinism/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-431 | `tests/encoding/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-432 | `tests/identifiers/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-433 | `tests/monetary/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-434 | `tests/precision/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-435 | `tests/properties/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-436 | `tests/resource_limits/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-437 | `tests/secret.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-438 | `tests/specialists.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-439 | `tests/temporal/cases.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-441 | `test_vectors/currency/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-442 | `tests/currency/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-445 | `tests/financial_instruments/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-447 | `test_vectors/units/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-448 | `tests/units/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-450 | `test_vectors/commodities/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-451 | `tests/commodities/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-454 | `tests/jurisdiction/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-456 | `test_vectors/calendar/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-457 | `tests/calendar/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-459 | `test_vectors/classification/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-460 | `tests/classification/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | W04 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-462 | `test_vectors/standards/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-463 | `tests/standards/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-465 | `test_vectors/market_data/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-466 | `tests/market_data/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-468 | `test_vectors/valuation/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-469 | `tests/valuation/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-471 | `test_vectors/financial_math/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-472 | `tests/financial_math/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | W07 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-474 | `test_vectors/actuarial/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-475 | `tests/actuarial/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-477 | `test_vectors/economic_events/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-478 | `tests/economic_events/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | W06 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-480 | `test_vectors/contracts/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-481 | `tests/contracts/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | W05 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-483 | `test_vectors/statistics/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-484 | `tests/statistics/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | W03 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-486 | `test_vectors/internationalisation/vectors.json` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |
| FC-487 | `tests/internationalisation/contracts.rs` | W09 | See original contract; resolve before implementation | Original contract acceptance; review required |

## Original findings scope triage

This is an index, not a completed OVL-to-FC mapping. External findings are not assigned to Common implementation solely because they consume Common.

| ID | Finding | Original rewrite keys | Disposition |
|---|---|---|---|
| OVL-001 | Identity duplicate designs | `identity`, `platform/identity`. | External or indirect: retain; review boundary |
| OVL-002 | Payroll and HR | `payroll`, `human_resources`, `accounting`. | External or indirect: retain; review boundary |
| OVL-003 | Tax obligations | `accounting`, `taxation`. | External or indirect: retain; review boundary |
| OVL-004 | Procurement and Purchases | `procurement`, `purchases`, `logistics`, `contracts`, `payables`, `inventory`. | External or indirect: retain; review boundary |
| OVL-005 | Transport and Logistics | `transport`, `logistics`, `maintenance`, `assets`. | External or indirect: retain; review boundary |
| OVL-006 | Assets inventory | `assets`, `inventory`, `costing`. | External or indirect: retain; review boundary |
| OVL-007 | Inventory valuation | `assets`, `inventory`, `costing`, `accounting`. | External or indirect: retain; review boundary |
| OVL-008 | Equity and Ownership | `equity`, `ownership`, `accounting`. | External or indirect: retain; review boundary |
| OVL-009 | Partnerships and Ownership | `partnerships`, `contracts`, `ownership`, `accounting`. | External or indirect: retain; review boundary |
| OVL-010 | Finance investment monitoring | `finance`, `investment`. | External or indirect: retain; review boundary |
| OVL-011 | Treasury debt | `treasury`, `liabilities`. | External or indirect: retain; review boundary |
| OVL-012 | Bank reconciliation | `banking`, `accounting`. | External or indirect: retain; review boundary |
| OVL-013 | Debentures | `equity`, `liabilities`, `treasury`, `accounting`. | External or indirect: retain; review boundary |
| OVL-014 | Equity journal preparation | `equity`, `accounting`, `kernel/ledger-services`. | External or indirect: retain; review boundary |
| OVL-015 | Finance and Treasury | `finance`, `treasury`. | External or indirect: retain; review boundary |
| OVL-016 | Insurance and Pensions | `insurance`, `pensions`. | External or indirect: retain; review boundary |
| OVL-017 | Finance insurance claims | `finance`, `insurance`. | External or indirect: retain; review boundary |
| OVL-018 | Pension measurement | `pensions`, `accounting`, `common/actuarial`, `calculations/equity_payroll`, `calculations/group_accounting`. | Common candidate: review FC links |
| OVL-019 | Compliance risk register | `compliance`, `risk`. | External or indirect: retain; review boundary |
| OVL-020 | Audit and Compliance | `audit`, `compliance`. | External or indirect: retain; review boundary |
| OVL-021 | Audit and Security evidence | `audit`, `security`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-022 | Sovereign treasury | `treasury`, `public_finance`, `liabilities`, `budgeting`. | External or indirect: retain; review boundary |
| OVL-023 | Fund accounting | `accounting`, `npo`, `public_finance`. | External or indirect: retain; review boundary |
| OVL-024 | NPO budgets | `npo`, `budgeting`. | External or indirect: retain; review boundary |
| OVL-025 | NPO assurance | `npo`, `audit`, `compliance`. | External or indirect: retain; review boundary |
| OVL-026 | NPO projects | `npo`, `projects`. | External or indirect: retain; review boundary |
| OVL-027 | NPO volunteers | `npo`, `human_resources`. | External or indirect: retain; review boundary |
| OVL-028 | NPO statements and assets | `npo`, `assets`, `accounting`, `reporting`. | External or indirect: retain; review boundary |
| OVL-029 | Forecasting | `analytics`, `finance`, `budgeting`, `treasury`, `risk`, `common/statistics`. | Common candidate: review FC links |
| OVL-030 | Automation and Workflow | `automation`, `workflow`, `platform/events`, `runtime`. | External or indirect: retain; review boundary |
| OVL-031 | Budget profit and loss | `budgeting`, `accounting`, `analytics`, `taxation`. | External or indirect: retain; review boundary |
| OVL-032 | Discounts and pricing | `catalogue`, `sales`, `invoicing`, `costing`. | External or indirect: retain; review boundary |
| OVL-033 | Common and domain Contracts | `contracts`, `common/contracts`. | Common candidate: review FC links |
| OVL-034 | Departmental accounting | `departmental`, `costing`, `accounting`. | External or indirect: retain; review boundary |
| OVL-035 | Department allocation | `departmental`, `costing`, `accounting`, `budgeting`. | External or indirect: retain; review boundary |
| OVL-036 | Backup placeholder | `data`, `adapters`, `infrastructure`, `runtime`. | External or indirect: retain; review boundary |
| OVL-037 | ETL placeholder | `data`, `automation`, `workflow`, `runtime`. | External or indirect: retain; review boundary |
| OVL-038 | Benchmark percentile | `analytics`, `common/statistics`. | Common candidate: review FC links |
| OVL-039 | Environmental financial boundaries | `environmental`, `assets`, `liabilities`, `accounting`. | External or indirect: retain; review boundary |
| OVL-040 | Bad debts | `receivables`, `accounting`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-041 | Doubtful debts | `receivables`, `risk`, `accounting`. | External or indirect: retain; review boundary |
| OVL-042 | Billing and entitlements | `invoicing`, `catalogue`, `platform/monetization`, `receivables`. | External or indirect: retain; review boundary |
| OVL-043 | POS commitment | `payments`, `sales`, `inventory`, `receivables`, `taxation`, `accounting`, `application`. | External or indirect: retain; review boundary |
| OVL-044 | Multimodal and Documents | `multimodal`, `platform/documents`, `data`. | External or indirect: retain; review boundary |
| OVL-045 | Multimodal and Intelligence | `multimodal`, `platform/intelligence`, `runtime`. | External or indirect: retain; review boundary |
| OVL-046 | Trade boundaries | `trade`, `sales`, `purchases`, `procurement`, `logistics`, `taxation`. | External or indirect: retain; review boundary |
| OVL-047 | Trade finance | `finance`, `trade`, `risk`. | External or indirect: retain; review boundary |
| OVL-048 | Time value and DCF | `common/financial_math`, `common/valuation`, `finance`, `calculations/capital_valuation`. | Common candidate: review FC links |
| OVL-049 | IRR | `common/financial_math`, `finance`, `calculations/capital_valuation`. | Common candidate: review FC links |
| OVL-050 | Option valuation | `common/valuation`, `common/statistics`, `common/market_data`, `treasury`, `risk`, `calculations/treasury_fx`, `calculations/market_risk`. | Common candidate: review FC links |
| OVL-051 | Normal distribution | `common/statistics`, `common/valuation`, `calculations/market_risk`. | Common candidate: review FC links |
| OVL-052 | FX and currency | `common/currency`, `common/market_data`, `accounting`, `treasury`, `risk`. | Common candidate: review FC links |
| OVL-053 | Calendar | `common/calendar`, `accounting`, `runtime`. | Common candidate: review FC links |
| OVL-054 | Standards and jurisdiction | `common/standards`, `common/jurisdiction`, `common/classification`. | Common candidate: review FC links |
| OVL-055 | Commodities and units | `common/commodities`, `common/units`, `catalogue`, `inventory`, `costing`. | Common candidate: review FC links |
| OVL-056 | Economic events | `common/economic_events`, `platform/events`, `kernel/ledger-core`, `accounting`. | Common candidate: review FC links |
| OVL-057 | Internationalisation | `common/internationalisation`, `common/currency`, `common/calendar`. | Common candidate: review FC links |
| OVL-058 | Common and Calculations | `common`, `calculations/*`. | Common candidate: review FC links |
| OVL-059 | Consolidation | `accounting`, `ownership`, `reporting`, `calculations/group_accounting`, `calculations/ratios_statements`. | External or indirect: retain; review boundary |
| OVL-060 | Partnership calculations | `partnerships`, `accounting`, `calculations/equity_payroll`, `calculations/group_accounting`. | External or indirect: retain; review boundary |
| OVL-061 | Group tax | `taxation`, `reporting`, `calculations/tax`, `calculations/tax_reporting`. | External or indirect: retain; review boundary |
| OVL-062 | Tax risk | `taxation`, `risk`, `reporting`, `common/statistics`, `calculations/tax`, `calculations/tax_reporting`. | Common candidate: review FC links |
| OVL-063 | Labour variance | `costing`, `human_resources`, `payroll`, `manufacturing`, `calculations/cost_accounting`, `calculations/variance`. | External or indirect: retain; review boundary |
| OVL-064 | Target costing | `costing`, `calculations/cost_accounting`. | External or indirect: retain; review boundary |
| OVL-065 | Foreign operation translation | `accounting`, `treasury`, `calculations/treasury_fx`, `calculations/group_accounting`. | External or indirect: retain; review boundary |
| OVL-066 | Fixed FX table | `common/market_data`, `common/currency`, `calculations/performance_measures`. | Common candidate: review FC links |
| OVL-067 | Forecast model | `budgeting`, `common/statistics`. | Common candidate: review FC links |
| OVL-068 | Cash forecast | `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`. | Common candidate: review FC links |
| OVL-069 | Legacy compatibility | `calculations/*`, `common`, `accounting`. | Common candidate: review FC links |
| OVL-070 | Lease accounting | `contracts`, `liabilities`, `assets`, `accounting`, `calculations/ifrs`, `common/financial_math`. | Common candidate: review FC links |
| OVL-071 | Interim reporting | `accounting`, `reporting`, `calculations/ifrs`, `calculations/ratios_statements`. | External or indirect: retain; review boundary |
| OVL-072 | Segment reporting | `accounting`, `departmental`, `reporting`, `costing`, `calculations/ifrs`, `calculations/ratios_statements`. | External or indirect: retain; review boundary |
| OVL-073 | Financial ratios | `analytics`, `reporting`, `calculations/ratios_statements`. | External or indirect: retain; review boundary |
| OVL-074 | XBRL | `common/standards`, `reporting`, `accounting`, `taxation`, `calculations/reporting`, `calculations/tax_reporting`. | Common candidate: review FC links |
| OVL-075 | Advisory audit | `audit`, `taxation`, `calculations/advisory`, `calculations/ratios_statements`. | External or indirect: retain; review boundary |
| OVL-076 | Assurance evidence | `audit`, `calculations/assurance`. | External or indirect: retain; review boundary |
| OVL-077 | Credit risk and impairment | `risk`, `receivables`, `accounting`, `calculations/market_risk`, `common/statistics`. | Common candidate: review FC links |
| OVL-078 | R&D tax credit | `taxation`, `reporting`, `calculations/tax_reporting`. | External or indirect: retain; review boundary |
| OVL-079 | Inventory costing methods | `inventory`, `assets`, `accounting`, `costing`, `common/units`, `calculations/performance_measures`. | Common candidate: review FC links |
| OVL-080 | Net realisable value | `common/valuation`, `costing`, `accounting`, `inventory`, `calculations/performance_measures`. | Common candidate: review FC links |
| OVL-081 | Account classification | `kernel/ledger-services`, `accounting`, `common/classification`. | Common candidate: review FC links |
| OVL-082 | Ledger precision | `kernel/ledger-core`, `common`. | Common candidate: review FC links |
| OVL-083 | Accounting record authority | `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters`, `application`. | External or indirect: retain; review boundary |
| OVL-084 | Misplaced ledger analytics | `kernel/ledger-core`, `kernel/ledger-services`, `analytics`, `payables`, `receivables`, `reporting`. | External or indirect: retain; review boundary |
| OVL-085 | Ageing duplication | `kernel/ledger-core`, `accounting`, `payables`, `receivables`. | External or indirect: retain; review boundary |
| OVL-086 | Integrity checks | `kernel/ledger-services`, `kernel/ledger-core`, `audit`. | External or indirect: retain; review boundary |
| OVL-087 | Financial lifecycle | `kernel/ledger-services`, `workflow`, `security`, `platform/identity`, `accounting`, `application`. | External or indirect: retain; review boundary |
| OVL-088 | SHA-256 paths | `common`, `kernel/ledger-core`, `security`, `platform/identity`. | Common candidate: review FC links |
| OVL-089 | Hash-chain trust | `kernel/ledger-core`, `kernel/ledger-services`, `security`, `adapters`. | External or indirect: retain; review boundary |
| OVL-090 | Reversal interfaces | `kernel/ledger-core`, `adapters`. | External or indirect: retain; review boundary |
| OVL-091 | Account resolution | `kernel/ledger-services`, `accounting`, `adapters`. | External or indirect: retain; review boundary |
| OVL-092 | Control reconciliation | `kernel/ledger-services`, `accounting`, `payables`, `receivables`, `payroll`, `taxation`, `inventory`. | External or indirect: retain; review boundary |
| OVL-093 | Balance replay | `common`, `receivables`, `payables`, `kernel/ledger-services`. | Common candidate: review FC links |
| OVL-094 | Authorisation semantics | `platform/access-control`, `platform/identity`, `platform/tenancy`, `security`, `application`. | External or indirect: retain; review boundary |
| OVL-095 | Tenancy role authority | `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `platform/books`. | External or indirect: retain; review boundary |
| OVL-096 | Event and webhook subscriptions | `platform/events`, `platform/webhooks`, `platform/integrations`. | External or indirect: retain; review boundary |
| OVL-097 | Durable events | `platform/events`, `adapters`, `runtime`, `application`. | External or indirect: retain; review boundary |
| OVL-098 | Socket scalability | `platform/events`, `runtime`, `platform/tenancy`. | External or indirect: retain; review boundary |
| OVL-099 | Alert rules | `platform/alerts`, `automation`, `workflow`, `runtime`. | External or indirect: retain; review boundary |
| OVL-100 | Notification semantics | `platform/notifications`, `platform/events`, `platform/alerts`, `workflow`, `risk`, `budgeting`. | External or indirect: retain; review boundary |
| OVL-101 | Cache consistency | `platform/cache`, `accounting`, `security`, `runtime`. | External or indirect: retain; review boundary |
| OVL-102 | Books migration | `platform/books`, `platform/offline-sync`, `platform/tenancy`, `platform/identity`, `platform/access-control`. | External or indirect: retain; review boundary |
| OVL-103 | Encrypted financial operations | `platform/offline-sync`, `kernel/ledger-core`, `security`, `application`. | External or indirect: retain; review boundary |
| OVL-104 | Placeholder OCR | `platform/documents`, `multimodal`, `data`, `security`, `adapters`. | External or indirect: retain; review boundary |
| OVL-105 | GraphQL facade | `platform/integrations`, `application`, `accounting`, `common/market_data`. | Common candidate: review FC links |
| OVL-106 | Feature availability | `platform/admin`, `platform/capabilities`, `platform/monetization`, `platform/books`, `platform/access-control`. | External or indirect: retain; review boundary |
| OVL-107 | Reference Data semantics | `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`. | Common candidate: review FC links |
| OVL-108 | Runtime extraction and composition roots | `runtime`, `apps/local-runtime`, `apps/api-server`, `apps/sync-server`, `apps/worker`. | External or indirect: retain; review boundary |
| OVL-109 | Admission deadline and cancellation semantics | `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `kernel/ledger-services`. | External or indirect: retain; review boundary |
| OVL-110 | Request versus financial idempotency | `runtime`, `apps/api-server`, `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `application`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-111 | Worker scheduling and distributed run ownership | `runtime`, `apps/worker`, `automation`, `workflow`, `application/automation-hands`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-112 | Calendar recurrence and execution identity | `runtime`, `apps/worker`, `automation`, `common/calendar`. | Common candidate: review FC links |
| OVL-113 | Deployment configuration and resource governance | `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `apps/worker`, `adapters/database`, `platform/identity`. | External or indirect: retain; review boundary |
| OVL-114 | Book capability profiles and runtime routing | `runtime`, `apps/local-runtime`, `apps/sync-server`, `platform/capabilities`, `platform/books`, `platform/admin`, `adapters/gateway`. | External or indirect: retain; review boundary |
| OVL-115 | Application composition and calculation surface | `application`, `runtime`. | External or indirect: retain; review boundary |
| OVL-116 | Canonical calculation delegation | `application`, `finance`, `calculations/capital_valuation`, `common/financial_math`, `common/valuation`, `assets`, `liabilities`, `treasury`. | Common candidate: review FC links |
| OVL-117 | Automation action binding and enforcement | `application`, `application/automation-hands`, `automation`, `security`, `platform/access-control`, `runtime`, `accounting`, `assets`. | External or indirect: retain; review boundary |
| OVL-118 | Depreciation and period-close ordering | `application`, `application/automation-hands`, `accounting`, `assets`, `automation`, `workflow`, `runtime`. | External or indirect: retain; review boundary |
| OVL-119 | Standard rule installation identity and concurrency | `application/automation-hands`, `application`, `automation`, `platform/books`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-120 | Period policy and time representation | `application/automation-hands`, `accounting`, `common/calendar`, `platform/books`, `runtime`, `automation`. | Common candidate: review FC links |
| OVL-121 | Application design authority and historical baseline | `application`, `application/automation-hands`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-122 | Exact monetary ingress | `adapters/database`, `adapters/wire`, `common/currency`, `accounting`. | Common candidate: review FC links |
| OVL-123 | Book ownership and storage scope | `adapters/database`, `platform/books`, `platform/tenancy`, `platform/access-control`, `security`, `application`, `accounting`. | External or indirect: retain; review boundary |
| OVL-124 | Journal persistence versus financial validation | `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`, `accounting`, `application`. | External or indirect: retain; review boundary |
| OVL-125 | Backend selection and legacy file safety | `adapters/database`, `runtime`, `apps/worker`, `apps/local-runtime`, `apps/sync-server`, `apps/api-server`. | External or indirect: retain; review boundary |
| OVL-126 | Schema migration and recovery authority | `adapters/database`, `data`, `platform/books`. | External or indirect: retain; review boundary |
| OVL-127 | Portable dump and record registry | `adapters/database`, `data`, `platform/books`. | External or indirect: retain; review boundary |
| OVL-128 | Gateway authentication parity and route exemptions | `adapters/gateway`, `platform/identity`, `platform/tenancy`, `platform/access-control`, `security`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`. | External or indirect: retain; review boundary |
| OVL-129 | Wire canonical calculation and error contracts | `adapters/wire`, `application`, `accounting`, `taxation`, `pensions`, `risk`, `common/currency`. | Common candidate: review FC links |
| OVL-130 | Stored response evidence versus request echo | `adapters/database`, `application`, `adapters/wire`, `kernel/ledger-services`. | External or indirect: retain; review boundary |
| OVL-131 | Compose deployment store drift | `infrastructure/compose`, `infrastructure/kubernetes`, `adapters/database`, `apps/worker`, `apps/sync-server`, `apps/api-server`. | External or indirect: retain; review boundary |
| OVL-132 | Network policy flow completeness | `infrastructure/security`, `infrastructure/kubernetes`, `adapters/gateway`, `security`. | External or indirect: retain; review boundary |
| OVL-133 | Operational telemetry target drift | `infrastructure/monitoring`, `infrastructure/compose`, `infrastructure/kubernetes`, `runtime`, `platform/admin`. | External or indirect: retain; review boundary |
| OVL-134 | Dashboard and metric contract reconciliation | `infrastructure/monitoring`, `runtime`, `infrastructure/compose`. | External or indirect: retain; review boundary |
| OVL-135 | Memory utilisation alert arithmetic | `infrastructure/monitoring`, `runtime`. | External or indirect: retain; review boundary |
| OVL-136 | Immutable release and supply-chain authority | `infrastructure/docker`, `infrastructure/kubernetes`, `infrastructure/compose`, `infrastructure/security`. | External or indirect: retain; review boundary |
| OVL-137 | Worker liveness and distributed execution | `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/worker`, `runtime`, `application/automation-hands`. | External or indirect: retain; review boundary |
| OVL-138 | Health and readiness contract | `infrastructure/docker`, `infrastructure/compose`, `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/sync-server`, `apps/api-server`. | External or indirect: retain; review boundary |
| OVL-139 | Secret and infrastructure security contract | `infrastructure/security`, `infrastructure/compose`, `infrastructure/kubernetes`, `platform/identity`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-140 | Canonical MFA verification | `platform/identity`, `security`, `platform/access-control`, `application`, `adapters/gateway`. | External or indirect: retain; review boundary |
| OVL-141 | Permission vocabulary and token freshness | `platform/identity`, `platform/access-control`, `platform/capabilities`, `security`, `application`. | External or indirect: retain; review boundary |
| OVL-142 | Session lifecycle and concurrency | `platform/identity`, `runtime`, `adapters/database`, `adapters/gateway`, `security`. | External or indirect: retain; review boundary |
| OVL-143 | Role assignment identity and audit history | `platform/access-control`, `platform/tenancy`, `platform/identity`, `security`, `audit`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-144 | Typed exact ABAC comparisons | `platform/access-control`, `security`, `common`, `adapters/wire`. | Common candidate: review FC links |
| OVL-145 | Cryptographic primitives and canonical encodings | `platform/identity`, `common`, `security`, `infrastructure/security`, `kernel/ledger-core`. | Common candidate: review FC links |
| OVL-146 | Credential policy and algorithm migration | `platform/identity`, `security`, `runtime`, `infrastructure/security`. | External or indirect: retain; review boundary |
| OVL-147 | Unified policy evaluation and evidence | `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`, `adapters/database`, `audit`. | External or indirect: retain; review boundary |
| OVL-148 | Goodwill and CGU impairment | `accounting`, `assets`, `common/valuation`, `calculations/group_accounting`. | Common candidate: review FC links |
| OVL-149 | Financial instrument classification | `accounting`, `contracts`, `investment`, `common/standards`, `calculations/ifrs`. | Common candidate: review FC links |
| OVL-150 | Expected credit loss measurement | `risk`, `receivables`, `accounting`, `common/statistics`, `common/financial_math`, `calculations/ifrs`. | Common candidate: review FC links |
| OVL-151 | Financial instrument fair value and interest | `accounting`, `investment`, `common/valuation`, `common/market_data`, `common/financial_math`, `calculations/ifrs`. | Common candidate: review FC links |
| OVL-152 | Provision recognition evidence | `liabilities`, `contracts`, `risk`, `accounting`, `taxation`, `calculations/ifrs`. | External or indirect: retain; review boundary |
| OVL-153 | Revenue recognition evidence and allocation | `accounting`, `contracts`, `sales`, `projects`, `invoicing`, `receivables`, `calculations/ifrs`. | External or indirect: retain; review boundary |
| OVL-154 | Current and deferred tax authority | `taxation`, `accounting`, `reporting`, `common/jurisdiction`, `common/standards`, `calculations/tax_reporting`. | Common candidate: review FC links |
| OVL-155 | Runtime and nested Common family classification | `runtime`, `common`, `xtask`. | Common candidate: review FC links |
| OVL-156 | Ledger Services dependency exception | `ledger-services`, `ledger-core`, `adapters/database`, `xtask`. | External or indirect: retain; review boundary |
| OVL-157 | Dependency graph completeness | `xtask`. | External or indirect: retain; review boundary |
| OVL-158 | Adapter direction and financial authority | `xtask`, `application`, `adapters/database`, `adapters/wire`, `adapters/gateway`. | External or indirect: retain; review boundary |
| OVL-159 | Endpoint ownership versus normative authority | `xtask`, `application`, `adapters/gateway`. | External or indirect: retain; review boundary |
| OVL-160 | Reachability versus executable correctness | `xtask`, `application`, `apps/api-server`, `adapters/wire`. | External or indirect: retain; review boundary |
| OVL-161 | Workspace membership and design maturity | `xtask`, `runtime`. | External or indirect: retain; review boundary |
| OVL-162 | CI and reproducible verification | `xtask`, `workflows`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-163 | Universal financial operation identity | `accounting`, `application`, `adapters/database`, `apps/api-server`. | External or indirect: retain; review boundary |
| OVL-164 | Journal writer capability boundary | `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`, `accounting`, `application`, `xtask`. | External or indirect: retain; review boundary |
| OVL-165 | Concurrent chain commitment and retry | `adapters/database`, `kernel/ledger-core`, `application`, `runtime`. | External or indirect: retain; review boundary |
| OVL-166 | Period state and commit isolation | `accounting`, `adapters/database`, `application`, `security`. | External or indirect: retain; review boundary |
| OVL-167 | Atomic business operation and durable receipt | `application`, `adapters/database`, `platform/events`, `runtime`, `accounting`. | External or indirect: retain; review boundary |
| OVL-168 | Precision and independent verification coverage | `kernel/ledger-core`, `accounting`, `adapters/database`, `xtask`, `workflows`. | External or indirect: retain; review boundary |
| OVL-169 | Durability and recovery evidence | `adapters/database`, `runtime`, `application`, `audit`, `kernel/ledger-services`. | External or indirect: retain; review boundary |
| OVL-170 | Runtime composition dependency extraction | `runtime`, `application`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `xtask`. | External or indirect: retain; review boundary |
| OVL-171 | Access-control exact value dependency | `common`, `platform/access-control`, `xtask`. | Common candidate: review FC links |
| OVL-172 | Book membership dependency migration | `platform/books`, `platform/tenancy`, `platform/offline-sync`, `npo`, `application`. | External or indirect: retain; review boundary |
| OVL-173 | Wire and API calculation delegation | `adapters/wire`, `application`, `apps/api-server`, `xtask`. | External or indirect: retain; review boundary |
| OVL-174 | Manifest graph versus resolved graph verification | `xtask`, `common`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`. | Common candidate: review FC links |
| OVL-175 | Canonical Domain Identity specification | `identity`, `platform/identity`, `xtask`. | External or indirect: retain; review boundary |
| OVL-176 | Platform Identity document target mismatch | `platform/identity`, `xtask`. | External or indirect: retain; review boundary |
| OVL-177 | Authentication versus financial security ownership | `accounting`, `platform/identity`, `security`, `application`. | External or indirect: retain; review boundary |
| OVL-178 | Ledger lifecycle versus workflow authority | `kernel/ledger-services`, `kernel/ledger-core`, `accounting`, `workflow`, `application`. | External or indirect: retain; review boundary |
| OVL-179 | Design provenance and readiness consistency | `identity`, `platform/identity`, `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `security`, `xtask`. | External or indirect: retain; review boundary |
| OVL-180 | Security decision composition and evidence completeness | `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`. | External or indirect: retain; review boundary |
| OVL-181 | Local security contract evidence boundary | `security`, `platform/access-control`, `platform/tenancy`, `application`. | External or indirect: retain; review boundary |
| OVL-182 | Book association and membership migration | `platform/books`, `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `application`. | External or indirect: retain; review boundary |
| OVL-183 | Book container versus physical backup and key custody | `platform/books`, `platform/offline-sync`, `platform/identity`, `security`, `data`, `adapters/database`, `audit`. | External or indirect: retain; review boundary |
| OVL-184 | Exact monetary scale and transport contract alignment | `common`, `accounting`, `kernel/ledger-core`, `adapters/database`, `adapters/wire`. | Common candidate: review FC links |
| OVL-185 | Book design baseline and capability activation | `platform/books`, `platform/capabilities`, `platform/monetization`, `platform/access-control`, `security`. | External or indirect: retain; review boundary |
| OVL-186 | Accepted posting authority and enforcement contract | `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-187 | Accounting principles versus shared measurement algorithms | `accounting`, `common/valuation`, `common/financial_math`, `common/standards`. | Common candidate: review FC links |
| OVL-188 | Account authority and ledger-facing resolution | `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-189 | Accepted tenancy association and access rule | `platform/tenancy`, `platform/books`, `platform/offline-sync`, `adapters/gateway`, `apps/api-server`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-190 | Logical isolation versus physical deployment isolation | `platform/tenancy`, `adapters/database`, `application`, `adapters/gateway`, `security`. | External or indirect: retain; review boundary |
| OVL-191 | Canonical accounting specification and continuous report contract | `accounting`, `reporting`, `adapters/database`, `application`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-192 | Ledger Services exception and persisted findings | `kernel/ledger-services`, `kernel/ledger-core`, `adapters/database`, `xtask`. | External or indirect: retain; review boundary |
| OVL-193 | Business-specific configuration versus immutable invariants | `platform/books`, `accounting`, `kernel/ledger-core`, `xtask`, `common/classification`. | Common candidate: review FC links |
| OVL-194 | Prohibited industry profiles and measure threshold nudges | `platform/intelligence`, `analytics`, `platform/alerts`, `reporting`, `automation`, `platform/books`, `platform/events`, `platform/notifications`. | External or indirect: retain; review boundary |
| OVL-195 | Atomic provisional account creation | `accounting`, `kernel/ledger-services`, `kernel/ledger-core`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-196 | Control account creation prohibition | `accounting`, `platform/books`, `kernel/ledger-services`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-197 | Purpose-based account resolution and legacy compatibility | `accounting`, `kernel/ledger-services`, `adapters/database`, `xtask`, `common/classification`. | Common candidate: review FC links |
| OVL-198 | Supported storage profiles and capability refusal | `adapters/database`, `runtime`, `infrastructure/compose`, `infrastructure/kubernetes`. | External or indirect: retain; review boundary |
| OVL-199 | Schema evolution versus financial recovery | `adapters/database`, `data`, `infrastructure/security`. | External or indirect: retain; review boundary |
| OVL-200 | Exchange rate authority and market observations | `banking`, `accounting`, `common/currency`, `common/market_data`, `treasury`, `reporting`. | Common candidate: review FC links |
| OVL-201 | Autonomous reporting and pending financial effects | `accounting`, `reporting`, `application`, `runtime`, `automation`. | External or indirect: retain; review boundary |
| OVL-202 | Executable automation and default rule ownership | `automation`, `application/automation-hands`, `runtime`, `apps/worker`, `accounting`, `platform/books`. | External or indirect: retain; review boundary |
| OVL-203 | Book-owned measure definitions and source vocabulary | `accounting`, `platform/books`, `reporting`, `analytics`, `platform/intelligence`. | External or indirect: retain; review boundary |
| OVL-204 | Language policy and stale Python parity requirements | `common`, `calculations/*`, `adapters/wire`, `xtask`, `workflows`. | Common candidate: review FC links |
| OVL-205 | Modular crate boundaries and Common ownership | `common`, `application`, `xtask`, `runtime`. | Common candidate: review FC links |
| OVL-206 | Deployment and service catalogue authority | `runtime`, `infrastructure/kubernetes`, `infrastructure/compose`, `platform/capabilities`, `platform/admin`, `xtask`. | External or indirect: retain; review boundary |
| OVL-207 | Published API contract and versioned compatibility | `application`, `apps/api-server`, `adapters/gateway`, `adapters/wire`, `adapters/database`, `platform/tenancy`, `xtask`. | External or indirect: retain; review boundary |
| OVL-208 | External payment records and POS scope | `payments`, `accounting`, `platform/integrations`, `platform/monetization`. | External or indirect: retain; review boundary |
| OVL-209 | Deferred developer platform and existing integration boundaries | `platform/integrations`, `platform/identity`, `platform/capabilities`, `adapters/gateway`, `application`. | External or indirect: retain; review boundary |
| OVL-210 | Canonical calculation paths and reconciliation index aliases | `calculations/*`, `xtask`. | External or indirect: retain; review boundary |
| OVL-211 | Posting status derived from operation | `accounting`, `kernel/ledger-core`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-212 | Canonical commitment payload ownership | `accounting`, `kernel/ledger-core`, `audit`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-213 | Legacy hash reconstruction isolation | `accounting`, `kernel/ledger-core`, `audit`, `common`. | Common candidate: review FC links |
| OVL-214 | Account and period precondition commitment | `accounting`, `adapters/database`, `application`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-215 | Receipt-bearing posting path equivalence | `accounting`, `adapters/database`, `application`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-216 | Draft lookup completeness | `accounting`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-217 | Draft snapshot concurrency and replay | `accounting`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-218 | Storage error classification | `accounting`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-219 | Reversal authority and immutable lifecycle | `accounting`, `kernel/ledger-core`, `adapters/database`, `audit`. | External or indirect: retain; review boundary |
| OVL-220 | Receipt dispatch parity | `accounting`, `adapters/database`, `application`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-221 | Transactional predecessor and period enforcement | `adapters/database`, `accounting`, `kernel/ledger-core`, `runtime`. | External or indirect: retain; review boundary |
| OVL-222 | Reversal validation at durable boundary | `adapters/database`, `kernel/ledger-core`, `accounting`, `audit`. | External or indirect: retain; review boundary |
| OVL-223 | Semantic journal family versus generic family writes | `adapters/database`, `kernel/ledger-core`, `accounting`, `application`. | External or indirect: retain; review boundary |
| OVL-224 | Draft snapshot and receipt transaction parity | `adapters/database`, `accounting`, `application`. | External or indirect: retain; review boundary |
| OVL-225 | Generic update scope and immutability guards | `adapters/database`, `accounting`, `application`, `platform/tenancy`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-226 | Mandatory typed journal commitment guards | `adapters/database`, `kernel/ledger-core`, `application`. | External or indirect: retain; review boundary |
| OVL-227 | Exact reversal delegation preservation | `adapters/database`, `kernel/ledger-core`, `accounting`. | External or indirect: retain; review boundary |
| OVL-228 | Mandatory validated accounting date | `common/calendar`, `accounting`, `adapters/database`. | Common candidate: review FC links |
| OVL-229 | Immutable scope and protected generic mutations | `adapters/database`, `platform/tenancy`, `application`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-230 | Receipt transaction parity and authoritative evidence | `adapters/database`, `accounting`, `application`. | External or indirect: retain; review boundary |
| OVL-231 | Typed retryable commitment conflicts | `adapters/database`, `runtime`, `application`. | External or indirect: retain; review boundary |
| OVL-232 | Atomic account relationship integrity | `adapters/database`, `accounting`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-233 | Period reopening semantic transition | `accounting`, `adapters/database`, `application`, `security`, `audit`. | External or indirect: retain; review boundary |
| OVL-234 | Complete period history and valid effective dates | `accounting`, `adapters/database`, `common/calendar`. | Common candidate: review FC links |
| OVL-235 | Cash projection versus journal authority | `accounting`, `banking`, `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`. | External or indirect: retain; review boundary |
| OVL-236 | Semantic wrapper protection and direct mutation boundary | `adapters/database`, `application`, `kernel/ledger-core`, `accounting`. | External or indirect: retain; review boundary |
| OVL-237 | Opening balance lifecycle and durable uniqueness | `accounting`, `adapters/database`, `kernel/ledger-core`, `audit`. | External or indirect: retain; review boundary |
| OVL-238 | Depreciation register transition and replay | `assets`, `accounting`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-239 | Accrual reversal register linkage | `accounting`, `kernel/ledger-core`, `adapters/database`, `audit`. | External or indirect: retain; review boundary |
| OVL-240 | Prepayment release policy versus persistence | `accounting`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-241 | Evidence-based prepayment register restoration | `accounting`, `adapters/database`, `audit`, `application`. | External or indirect: retain; review boundary |
| OVL-242 | Accounting-specific receipt validation ownership | `accounting`, `adapters/database`, `kernel/ledger-core`, `application`. | External or indirect: retain; review boundary |
| OVL-243 | Prepayment schedule and release semantics | `accounting`, `common/calendar`, `adapters/database`, `application`. | Common candidate: review FC links |
| OVL-244 | Restoration evidence identity and legacy recognition | `accounting`, `adapters/database`, `audit`, `application`. | External or indirect: retain; review boundary |
| OVL-245 | Exact cash projection and account mapping parity | `banking`, `accounting`, `adapters/database`, `kernel/ledger-core`, `common`. | Common candidate: review FC links |
| OVL-246 | Fail-closed financial backend capability contract | `adapters/database`, `runtime`, `application`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-247 | Journal tip integrity versus full chain verification | `adapters/database`, `kernel/ledger-core`, `audit`, `application`. | External or indirect: retain; review boundary |
| OVL-248 | HTTP financial operation composition | `apps/api-server`, `application`, `accounting`, `kernel/ledger-core`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-249 | Encrypted replication is not journal commitment | `platform/offline-sync`, `application`, `accounting`, `kernel/ledger-core`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-250 | Automation depreciation completion evidence | `application/automation-hands`, `application`, `assets`, `accounting`, `automation`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-251 | Typed automation replay and partial progress | `application/automation-hands`, `automation`, `application`, `runtime`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-252 | Automation register enumeration completeness | `application/automation-hands`, `assets`, `automation`, `application`. | External or indirect: retain; review boundary |
| OVL-253 | Atomic depreciation lifecycle | `assets`, `accounting`, `application`, `application/automation-hands`, `adapters/database`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-254 | Depreciation uniqueness and complete enumeration | `assets`, `adapters/database`, `automation`, `application/automation-hands`. | External or indirect: retain; review boundary |
| OVL-255 | Asset lifecycle versus carrying value | `assets`, `accounting`, `common`. | Common candidate: review FC links |
| OVL-256 | Offline replay payload identity | `platform/offline-sync`, `adapters/database`, `application`, `security`. | External or indirect: retain; review boundary |
| OVL-257 | Empty sync request authorisation | `platform/offline-sync`, `platform/tenancy`, `application`, `security`. | External or indirect: retain; review boundary |
| OVL-258 | Metadata ordering and protected namespaces | `platform/offline-sync`, `platform/identity`, `security`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-259 | Book deletion lifecycle and audit retention | `platform/books`, `platform/tenancy`, `platform/offline-sync`, `audit`, `adapters/database`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-260 | Atomic offline batch commitment | `platform/offline-sync`, `adapters/database`, `application`, `audit`. | External or indirect: retain; review boundary |
| OVL-261 | Concurrent sequence allocation | `platform/offline-sync`, `adapters/database`, `runtime`. | External or indirect: retain; review boundary |
| OVL-262 | Conflict plan compare-and-commit | `platform/offline-sync`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-263 | Latest version within a batch | `platform/offline-sync`. | External or indirect: retain; review boundary |
| OVL-264 | Authoritative conflict classification | `platform/offline-sync`, `security`, `application`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-265 | Exact version and sequence representation | `common`, `platform/offline-sync`, `adapters/database`. | Common candidate: review FC links |
| OVL-266 | Governed lossy conflict policy | `platform/offline-sync`, `platform/books`, `security`. | External or indirect: retain; review boundary |
| OVL-267 | Shared persistence verified scope | `adapters/database`, `platform/tenancy`, `platform/access-control`, `application`, `security`, `platform/offline-sync`. | External or indirect: retain; review boundary |
| OVL-268 | Cross-Book discovery capability | `adapters/database`, `platform/tenancy`, `application`, `security`, `audit`. | External or indirect: retain; review boundary |
| OVL-269 | Shared record immutable identity | `adapters/database`, `platform/offline-sync`, `security`. | External or indirect: retain; review boundary |
| OVL-270 | Explicit tenancy route exemptions | `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`. | External or indirect: retain; review boundary |
| OVL-271 | Mandatory scope and trusted actor context | `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`, `runtime`. | External or indirect: retain; review boundary |
| OVL-272 | Missing Book versus authorised bootstrap | `apps/api-server`, `application`, `platform/tenancy`, `platform/books`, `adapters/database`, `security`. | External or indirect: retain; review boundary |
| OVL-273 | Shared backend immutable identity and scope | `adapters/database`, `platform/tenancy`, `application`. | External or indirect: retain; review boundary |
| OVL-274 | Shared optimistic concurrency and lost updates | `adapters/database`, `platform/offline-sync`, `application`. | External or indirect: retain; review boundary |
| OVL-275 | Scoped edge identity and deletion | `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`. | External or indirect: retain; review boundary |
| OVL-276 | Bounded shared query execution | `adapters/database`, `platform/offline-sync`, `application`. | External or indirect: retain; review boundary |
| OVL-277 | Canonical record identity in cursor traversal | `adapters/database`, `kernel/ledger-services`. | External or indirect: retain; review boundary |
| OVL-278 | Account lookup ambiguity at commitment | `adapters/database`, `accounting`, `kernel/ledger-core`. | External or indirect: retain; review boundary |
| OVL-279 | Journal durable uniqueness | `adapters/database`, `kernel/ledger-core`, `accounting`. | External or indirect: retain; review boundary |
| OVL-280 | Account number uniqueness | `adapters/database`, `accounting`, `audit`. | External or indirect: retain; review boundary |
| OVL-281 | Edge referential integrity | `adapters/database`, `kernel/ledger-core`, `audit`. | External or indirect: retain; review boundary |
| OVL-282 | Canonical stored identity consistency | `adapters/database`, `security`. | External or indirect: retain; review boundary |
| OVL-283 | Atomic SQLite rollback version | `adapters/database`, `runtime`, `audit`. | External or indirect: retain; review boundary |
| OVL-284 | PostgreSQL active connection admission | `adapters/database`, `runtime`. | External or indirect: retain; review boundary |
| OVL-285 | Monotonic database ordering | `adapters/database`, `platform/offline-sync`, `runtime`. | External or indirect: retain; review boundary |
| OVL-286 | Protected PostgreSQL transport | `adapters/database`, `infrastructure/security`, `security`. | External or indirect: retain; review boundary |
| OVL-287 | Sequence retrieval must preserve failure | `platform/offline-sync`, `adapters/database`, `runtime`. | External or indirect: retain; review boundary |
| OVL-288 | Atomic Book bootstrap | `platform/books`, `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `audit`, `platform/offline-sync`. | External or indirect: retain; review boundary |
| OVL-289 | Owner promotion and membership transition authority | `platform/tenancy`, `security`, `application`, `platform/offline-sync`, `adapters/database`, `audit`. | External or indirect: retain; review boundary |
| OVL-290 | Invitation acceptance and key availability | `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `platform/offline-sync`, `audit`. | External or indirect: retain; review boundary |
| OVL-291 | Device enrolment and revocation evidence | `platform/identity`, `platform/tenancy`, `security`, `platform/offline-sync`, `application`, `adapters/database`, `audit`. | External or indirect: retain; review boundary |
| OVL-292 | Membership departure and audit atomicity | `platform/tenancy`, `security`, `adapters/database`, `platform/offline-sync`, `audit`, `application`. | External or indirect: retain; review boundary |
| OVL-293 | Strict sync pagination contract | `platform/offline-sync`, `adapters/database`, `runtime`, `application`. | External or indirect: retain; review boundary |
| OVL-294 | Verified request actor context | `apps/api-server`, `platform/identity`, `application`, `security`. | External or indirect: retain; review boundary |
| OVL-295 | Path-target Book authorisation | `apps/api-server`, `platform/tenancy`, `application`, `security`. | External or indirect: retain; review boundary |
| OVL-296 | Internal pagination cursor provenance | `apps/api-server`, `adapters/database`, `security`. | External or indirect: retain; review boundary |
| OVL-297 | Public errors and protected diagnostics | `apps/api-server`, `runtime`, `security`, `adapters/database`. | External or indirect: retain; review boundary |
| OVL-298 | Explicit backend capability selection | `apps/api-server`, `runtime`, `adapters/database`, `application`. | External or indirect: retain; review boundary |
| OVL-299 | Complete legacy migration enumeration | `apps/api-server`, `adapters/database`, `runtime`, `audit`. | External or indirect: retain; review boundary |
| OVL-300 | Migration readiness and source retention | `apps/api-server`, `adapters/database`, `runtime`, `audit`, `application`. | External or indirect: retain; review boundary |


## Batch 60 — Explicit dependency reconciliation

195 unique path matches; 9 declared roots; 283 unresolved anchors; 0 cycles in matched subgraph; 93 candidates reachable from declared roots. See assurance/FILE-DEPENDENCY-RECONCILIATION.md for all 487 candidate rows, provisional planning layers and unresolved gates. No source or Cargo graph qualification performed.
