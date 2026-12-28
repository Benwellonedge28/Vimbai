# Explicit file dependency reconciliation — Batch 60

195 unique path matches; 9 declared roots; 283 unresolved anchors; 0 cycles in matched subgraph; 93 candidates reachable from declared roots.

Extracted semantic prerequisite fields directly from the original FC contracts. A unique suffix match is a proposed semantic edge, not a verified Rust import. No match is not proof of independence. No cycle in the partial graph is not proof of global acyclicity.

## Candidate graph

| ID | Path | Original anchor | Proposed prerequisite | Status |
|---|---|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | numeric/integer/checked | FC-006 | Unique path match (provisional) |
| FC-002 | `src/numeric/decimal/parsing.rs` | numeric/decimal/representation | FC-001 | Unique path match (provisional) |
| FC-003 | `src/numeric/decimal/comparison.rs` | numeric/decimal/representation | FC-001 | Unique path match (provisional) |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | numeric/fractions/rational | FC-008 | Unique path match (provisional) |
| FC-005 | `src/numeric/decimal/canonical.rs` | numeric/decimal/representation | FC-001 | Unique path match (provisional) |
| FC-006 | `src/numeric/integer/checked.rs` | none | — | Declared root |
| FC-007 | `src/numeric/integer/conversion.rs` | numeric/integer/checked | FC-006 | Unique path match (provisional) |
| FC-008 | `src/numeric/fractions/rational.rs` | numeric/integer/checked | FC-006 | Unique path match (provisional) |
| FC-009 | `src/numeric/fractions/ratio.rs` | numeric/fractions/rational | FC-008 | Unique path match (provisional) |
| FC-010 | `src/numeric/fractions/percentage.rs` | numeric/fractions/ratio | FC-009 | Unique path match (provisional) |
| FC-011 | `src/numeric/precision/context.rs` | numeric/rounding/modes | FC-015 | Unique path match (provisional) |
| FC-012 | `src/numeric/precision/exactness.rs` | numeric/precision/context | FC-011 | Unique path match (provisional) |
| FC-013 | `src/numeric/precision/representability.rs` | numeric/fractions/rational | FC-008 | Unique path match (provisional) |
| FC-014 | `src/numeric/precision/scale.rs` | numeric/integer/checked | FC-006 | Unique path match (provisional) |
| FC-015 | `src/numeric/rounding/modes.rs` | none | — | Declared root |
| FC-016 | `src/numeric/rounding/quantization.rs` | numeric/rounding/modes | FC-015 | Unique path match (provisional) |
| FC-017 | `src/numeric/rounding/residual.rs` | numeric/fractions/rational | FC-008 | Unique path match (provisional) |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | numeric/decimal/comparison | FC-003 | Unique path match (provisional) |
| FC-019 | `src/numeric/approximation/finite.rs` | numeric/approximation/error_bounds | FC-018 | Unique path match (provisional) |
| FC-020 | `src/numeric/approximation/tolerance.rs` | numeric/approximation/error_bounds | FC-018 | Unique path match (provisional) |
| FC-021 | `src/numeric/approximation/interpolation.rs` | numeric/fractions/rational | FC-008 | Unique path match (provisional) |
| FC-022 | `src/numeric/approximation/solvers.rs` | numeric/approximation/tolerance | FC-020 | Unique path match (provisional) |
| FC-023 | `src/numeric/approximation/transcendental.rs` | numeric/approximation/error_bounds | FC-018 | Unique path match (provisional) |
| FC-024 | `src/monetary/representation/amount.rs` | numeric/decimal/representation | FC-001 | Unique path match (provisional) |
| FC-025 | `src/monetary/representation/currency_amount.rs` | monetary/representation/amount | FC-024 | Unique path match (provisional) |
| FC-026 | `src/monetary/representation/signed_amount.rs` | monetary/representation/amount | FC-024 | Unique path match (provisional) |
| FC-027 | `src/monetary/arithmetic/addition.rs` | monetary/validation/currency_compatibility | FC-040 | Unique path match (provisional) |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | monetary/validation/currency_compatibility | FC-040 | Unique path match (provisional) |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | monetary/validation/currency_compatibility | FC-040 | Unique path match (provisional) |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | numeric/fractions/rational | FC-008 | Unique path match (provisional) |
| FC-031 | `src/monetary/arithmetic/division.rs` | numeric/fractions/rational | FC-008 | Unique path match (provisional) |
| FC-032 | `src/monetary/conversion/exact.rs` | numeric/precision/representability | FC-013 | Unique path match (provisional) |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | monetary/arithmetic/subtraction | FC-028 | Unique path match (provisional) |
| FC-034 | `src/monetary/conversion/quantized.rs` | numeric/rounding/quantization | FC-016 | Unique path match (provisional) |
| FC-035 | `src/monetary/allocation/proportional.rs` | monetary/allocation/remainder | FC-037 | Unique path match (provisional) |
| FC-036 | `src/monetary/allocation/weighted.rs` | monetary/allocation/proportional | FC-035 | Unique path match (provisional) |
| FC-037 | `src/monetary/allocation/remainder.rs` | numeric/rounding/residual | FC-017 | Unique path match (provisional) |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | monetary/arithmetic/addition | FC-027 | Unique path match (provisional) |
| FC-039 | `src/monetary/validation/amount.rs` | monetary/representation/amount | FC-024 | Unique path match (provisional) |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | monetary/representation/currency_amount | FC-025 | Unique path match (provisional) |
| FC-041 | `src/monetary/validation/scale.rs` | numeric/precision/scale | FC-014 | Unique path match (provisional) |
| FC-042 | `src/foundation/types.rs` | numeric representation | — | Unresolved: no unique path |
| FC-043 | `src/foundation/semantics.rs` | version representation | — | Unresolved: no unique path |
| FC-044 | `src/foundation/invariants.rs` | errors/validation | FC-052 | Unique path match (provisional) |
| FC-045 | `src/foundation/capabilities.rs` | foundation/semantics | FC-043 | Unique path match (provisional) |
| FC-046 | `src/errors/arithmetic.rs` | none | — | Declared root |
| FC-047 | `src/errors/compatibility.rs` | none | — | Declared root |
| FC-048 | `src/errors/conversion.rs` | none | — | Declared root |
| FC-049 | `src/errors/representation.rs` | none | — | Declared root |
| FC-050 | `src/errors/resource.rs` | none | — | Declared root |
| FC-051 | `src/errors/temporal.rs` | none | — | Declared root |
| FC-052 | `src/errors/validation.rs` | none | — | Declared root |
| FC-053 | `src/primitives/identifiers/representation.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-054 | `src/primitives/identifiers/namespace.rs` | errors/validation | FC-052 | Unique path match (provisional) |
| FC-055 | `src/primitives/identifiers/parsing.rs` | identifiers/representation | FC-053 | Unique path match (provisional) |
| FC-056 | `src/primitives/identifiers/validation.rs` | identifiers/namespace | FC-054 | Unique path match (provisional) |
| FC-057 | `src/primitives/identifiers/generation.rs` | identifiers/representation | FC-053 | Unique path match (provisional) |
| FC-058 | `src/primitives/versions/representation.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-059 | `src/primitives/versions/comparison.rs` | versions/representation | FC-058 | Unique path match (provisional) |
| FC-060 | `src/primitives/versions/progression.rs` | versions/representation | FC-058 | Unique path match (provisional) |
| FC-061 | `src/primitives/sequences/representation.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-062 | `src/primitives/sequences/progression.rs` | sequences/representation | FC-061 | Unique path match (provisional) |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | sequences/representation | FC-061 | Unique path match (provisional) |
| FC-064 | `src/primitives/ranges/bounds.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-065 | `src/primitives/ranges/intervals.rs` | ranges/bounds | FC-064 | Unique path match (provisional) |
| FC-066 | `src/primitives/values/comparison.rs` | values/typed_value | FC-068 | Unique path match (provisional) |
| FC-067 | `src/primitives/values/presence.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-068 | `src/primitives/values/typed_value.rs` | foundation/types | FC-042 | Unique path match (provisional) |
| FC-069 | `src/accumulation/sum.rs` | numeric/decimal arithmetic | — | Unresolved: no unique path |
| FC-070 | `src/accumulation/incremental.rs` | accumulation/sum | FC-069 | Unique path match (provisional) |
| FC-071 | `src/accumulation/keyed.rs` | accumulation/incremental | FC-070 | Unique path match (provisional) |
| FC-072 | `src/accumulation/merge.rs` | accumulation/sum | FC-069 | Unique path match (provisional) |
| FC-073 | `src/accumulation/ordered.rs` | primitives/sequences | — | Unresolved: no unique path |
| FC-074 | `src/accumulation/signed_movement.rs` | accumulation/sum | FC-069 | Unique path match (provisional) |
| FC-075 | `src/temporal/civil_date.rs` | errors/temporal | FC-051 | Unique path match (provisional) |
| FC-076 | `src/temporal/instant.rs` | errors/temporal | FC-051 | Unique path match (provisional) |
| FC-077 | `src/temporal/duration.rs` | numeric representation | — | Unresolved: no unique path |
| FC-078 | `src/temporal/offset.rs` | errors/temporal | FC-051 | Unique path match (provisional) |
| FC-079 | `src/temporal/interval.rs` | primitives/ranges/intervals | FC-065 | Unique path match (provisional) |
| FC-080 | `src/temporal/parsing.rs` | temporal/instant and civil_date | — | Unresolved: no unique path |
| FC-081 | `src/temporal/clocks/contract.rs` | temporal/instant and duration | — | Unresolved: no unique path |
| FC-082 | `src/temporal/clocks/supplied.rs` | clocks/contract | FC-081 | Unique path match (provisional) |
| FC-083 | `src/temporal/clocks/system.rs` | clocks/contract | FC-081 | Unique path match (provisional) |
| FC-084 | `src/cryptography/digest/algorithm.rs` | errors/compatibility | FC-047 | Unique path match (provisional) |
| FC-085 | `src/cryptography/digest/representation.rs` | digest/algorithm | FC-084 | Unique path match (provisional) |
| FC-086 | `src/cryptography/digest/validation.rs` | digest/representation | FC-085 | Unique path match (provisional) |
| FC-087 | `src/cryptography/hashing/sha256.rs` | digest/representation | FC-085 | Unique path match (provisional) |
| FC-088 | `src/cryptography/hashing/streaming.rs` | hashing/sha256 | FC-087 | Unique path match (provisional) |
| FC-089 | `src/cryptography/hashing/verification.rs` | hashing/streaming | FC-088 | Unique path match (provisional) |
| FC-090 | `src/encoding/binary/base64.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-092 | `src/encoding/canonical/decimal.rs` | numeric/decimal/canonical | FC-005 | Unique path match (provisional) |
| FC-093 | `src/encoding/canonical/integer.rs` | numeric/integer/conversion | FC-007 | Unique path match (provisional) |
| FC-094 | `src/encoding/canonical/ordering.rs` | errors/validation | FC-052 | Unique path match (provisional) |
| FC-095 | `src/encoding/canonical/text.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-096 | `src/encoding/structured/extraction.rs` | structured/presence | FC-097 | Unique path match (provisional) |
| FC-097 | `src/encoding/structured/presence.rs` | primitives/values/presence | FC-067 | Unique path match (provisional) |
| FC-098 | `src/encoding/structured/validation.rs` | structured/extraction | FC-096 | Unique path match (provisional) |
| FC-099 | `src/validation/numeric.rs` | numeric/precision/representability | FC-013 | Unique path match (provisional) |
| FC-100 | `src/validation/presence.rs` | primitives/values/presence | FC-067 | Unique path match (provisional) |
| FC-101 | `src/validation/range.rs` | primitives/ranges/intervals | FC-065 | Unique path match (provisional) |
| FC-102 | `src/validation/resource_budget.rs` | errors/resource | FC-050 | Unique path match (provisional) |
| FC-103 | `src/validation/text.rs` | errors/representation | FC-049 | Unique path match (provisional) |
| FC-104 | `src/compatibility/deprecated_exports.rs` | canonical owner | — | Unresolved: no unique path |
| FC-105 | `src/compatibility/legacy_decimal.rs` | numeric/decimal/parsing | FC-002 | Unique path match (provisional) |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | encoding/canonical/decimal | FC-092 | Unique path match (provisional) |
| FC-107 | `src/compatibility/legacy_identifier.rs` | primitives/identifiers/parsing | FC-055 | Unique path match (provisional) |
| FC-108 | `src/compatibility/legacy_payload.rs` | encoding/structured/validation | FC-098 | Unique path match (provisional) |
| FC-109 | `src/compatibility/legacy_rounding.rs` | numeric/rounding/quantization | FC-016 | Unique path match (provisional) |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | temporal/parsing | FC-080 | Unique path match (provisional) |
| FC-111 | `src/accumulation/mod.rs` | incremental, keyed, merge, ordered, signed_movement, sum | — | Unresolved: no unique path |
| FC-112 | `src/compatibility/mod.rs` | deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp | — | Unresolved: no unique path |
| FC-113 | `src/cryptography/digest/mod.rs` | algorithm, representation, validation | — | Unresolved: no unique path |
| FC-114 | `src/cryptography/hashing/mod.rs` | sha256, streaming, verification | — | Unresolved: no unique path |
| FC-115 | `src/cryptography/mod.rs` | digest, hashing | — | Unresolved: no unique path |
| FC-116 | `src/encoding/binary/mod.rs` | base64, hexadecimal | — | Unresolved: no unique path |
| FC-117 | `src/encoding/canonical/mod.rs` | decimal, integer, ordering, text | — | Unresolved: no unique path |
| FC-118 | `src/encoding/mod.rs` | binary, canonical, structured | — | Unresolved: no unique path |
| FC-119 | `src/encoding/structured/mod.rs` | extraction, presence, validation | — | Unresolved: no unique path |
| FC-120 | `src/errors/mod.rs` | arithmetic, compatibility, conversion, representation, resource, temporal, validation | — | Unresolved: no unique path |
| FC-121 | `src/foundation/mod.rs` | capabilities, invariants, semantics, types | — | Unresolved: no unique path |
| FC-122 | `src/monetary/allocation/mod.rs` | proportional, reconciliation, remainder, weighted | — | Unresolved: no unique path |
| FC-123 | `src/monetary/arithmetic/mod.rs` | addition, comparison, division, multiplication, subtraction | — | Unresolved: no unique path |
| FC-124 | `src/monetary/conversion/mod.rs` | exact, loss_detection, quantized | — | Unresolved: no unique path |
| FC-125 | `src/monetary/mod.rs` | allocation, arithmetic, conversion, representation, validation | — | Unresolved: no unique path |
| FC-126 | `src/monetary/representation/mod.rs` | amount, currency_amount, signed_amount | — | Unresolved: no unique path |
| FC-127 | `src/monetary/validation/mod.rs` | amount, currency_compatibility, scale | — | Unresolved: no unique path |
| FC-128 | `src/numeric/approximation/mod.rs` | error_bounds, finite, interpolation, solvers, tolerance, transcendental | — | Unresolved: no unique path |
| FC-129 | `src/numeric/decimal/mod.rs` | arithmetic, canonical, comparison, parsing, representation | — | Unresolved: no unique path |
| FC-130 | `src/numeric/fractions/mod.rs` | percentage, ratio, rational | — | Unresolved: no unique path |
| FC-131 | `src/numeric/integer/mod.rs` | checked, conversion | — | Unresolved: no unique path |
| FC-132 | `src/numeric/mod.rs` | approximation, decimal, fractions, integer, precision, rounding | — | Unresolved: no unique path |
| FC-133 | `src/numeric/precision/mod.rs` | context, exactness, representability, scale | — | Unresolved: no unique path |
| FC-134 | `src/numeric/rounding/mod.rs` | modes, quantization, residual | — | Unresolved: no unique path |
| FC-135 | `src/primitives/identifiers/mod.rs` | generation, namespace, parsing, representation, validation | — | Unresolved: no unique path |
| FC-136 | `src/primitives/mod.rs` | identifiers, ranges, sequences, values, versions | — | Unresolved: no unique path |
| FC-137 | `src/primitives/ranges/mod.rs` | bounds, intervals | — | Unresolved: no unique path |
| FC-138 | `src/primitives/sequences/mod.rs` | exhaustion, progression, representation | — | Unresolved: no unique path |
| FC-139 | `src/primitives/values/mod.rs` | comparison, presence, typed_value | — | Unresolved: no unique path |
| FC-140 | `src/primitives/versions/mod.rs` | comparison, progression, representation | — | Unresolved: no unique path |
| FC-141 | `src/temporal/clocks/mod.rs` | contract, supplied, system | — | Unresolved: no unique path |
| FC-142 | `src/temporal/mod.rs` | civil_date, clocks, duration, instant, interval, offset, parsing | — | Unresolved: no unique path |
| FC-143 | `src/validation/mod.rs` | numeric, presence, range, resource_budget, text | — | Unresolved: no unique path |
| FC-144 | `src/clock.rs` | temporal/clocks | — | Unresolved: no unique path |
| FC-145 | `src/currencies.rs` | currency | — | Unresolved: no unique path |
| FC-146 | `src/iso_currencies.rs` | currency | — | Unresolved: no unique path |
| FC-147 | `src/dates.rs` | temporal; calendar | — | Unresolved: no unique path |
| FC-148 | `src/document_money.rs` | monetary | FC-408 | Unique path match (provisional) |
| FC-149 | `src/fx.rs` | currency; monetary | — | Unresolved: no unique path |
| FC-150 | `src/hash.rs` | cryptography | — | Unresolved: no unique path |
| FC-151 | `src/ids.rs` | primitives/identifiers | — | Unresolved: no unique path |
| FC-152 | `src/ledger.rs` | primitives; ledger-core external owner | — | Unresolved: no unique path |
| FC-153 | `src/money.rs` | monetary | FC-408 | Unique path match (provisional) |
| FC-154 | `src/normal.rs` | encoding; validation | — | Unresolved: no unique path |
| FC-155 | `src/numbers.rs` | numeric | FC-099 | Unique path match (provisional) |
| FC-156 | `src/lib.rs` | All qualified direct modules | — | Unresolved: no unique path |
| FC-157 | `src/currency/compatibility/legacy.rs` | identity/registry.rs; conversion/rates.rs | — | Unresolved: no unique path |
| FC-158 | `src/currency/compatibility/mod.rs` | src/currency/compatibility/legacy.rs | FC-157 | Unique path match (provisional) |
| FC-159 | `src/currency/conversion/mod.rs` | src/currency/conversion/rates.rs; src/currency/conversion/redenomination.rs; src/currency/conversion/rounding.rs | — | Unresolved: no unique path |
| FC-160 | `src/currency/conversion/rates.rs` | numeric/fractions; currency/identity/registry.rs | — | Unresolved: no unique path |
| FC-161 | `src/currency/conversion/redenomination.rs` | currency/identity/registry.rs; numeric/fractions | — | Unresolved: no unique path |
| FC-162 | `src/currency/conversion/rounding.rs` | numeric/rounding; monetary/conversion | — | Unresolved: no unique path |
| FC-163 | `src/currency/denomination/mod.rs` | src/currency/denomination/subdivision.rs | FC-164 | Unique path match (provisional) |
| FC-164 | `src/currency/denomination/subdivision.rs` | numeric/fractions; currency/identity/registry.rs | — | Unresolved: no unique path |
| FC-165 | `src/currency/identity/mod.rs` | src/currency/identity/registry.rs | FC-166 | Unique path match (provisional) |
| FC-166 | `src/currency/identity/registry.rs` | primitives/identifiers; temporal | — | Unresolved: no unique path |
| FC-167 | `src/currency/mod.rs` | src/currency/compatibility/mod.rs; src/currency/conversion/mod.rs; src/currency/denomination/mod.rs; src/currency/identity/mod.rs | — | Unresolved: no unique path |
| FC-168 | `src/units/conversion/affine.rs` | units/identity/registry.rs; numeric/fractions | — | Unresolved: no unique path |
| FC-169 | `src/units/conversion/contextual.rs` | units/dimensions/algebra.rs; numeric/fractions | — | Unresolved: no unique path |
| FC-170 | `src/units/conversion/linear.rs` | units/identity/registry.rs; numeric/fractions | — | Unresolved: no unique path |
| FC-171 | `src/units/conversion/mod.rs` | src/units/conversion/affine.rs; src/units/conversion/contextual.rs; src/units/conversion/linear.rs | — | Unresolved: no unique path |
| FC-172 | `src/units/dimensions/algebra.rs` | numeric/integer; primitives | — | Unresolved: no unique path |
| FC-173 | `src/units/dimensions/mod.rs` | src/units/dimensions/algebra.rs | FC-172 | Unique path match (provisional) |
| FC-174 | `src/units/identity/mod.rs` | src/units/identity/registry.rs | FC-175 | Unique path match (provisional) |
| FC-175 | `src/units/identity/registry.rs` | primitives/identifiers; units/dimensions/algebra.rs | — | Unresolved: no unique path |
| FC-176 | `src/units/mod.rs` | src/units/conversion/mod.rs; src/units/dimensions/mod.rs; src/units/identity/mod.rs; src/units/quantities/mod.rs | — | Unresolved: no unique path |
| FC-177 | `src/units/quantities/allocation.rs` | monetary/allocation or shared numeric allocation after qualification; units/dimensions/algebra.rs | — | Unresolved: no unique path |
| FC-178 | `src/units/quantities/mod.rs` | src/units/quantities/allocation.rs | FC-177 | Unique path match (provisional) |
| FC-179 | `src/calendar/business/adjustment.rs` | calendar/business/editions.rs; calendar/civil/validation.rs | — | Unresolved: no unique path |
| FC-180 | `src/calendar/business/editions.rs` | primitives/identifiers; temporal | — | Unresolved: no unique path |
| FC-181 | `src/calendar/business/mod.rs` | src/calendar/business/adjustment.rs; src/calendar/business/editions.rs | — | Unresolved: no unique path |
| FC-182 | `src/calendar/civil/mod.rs` | src/calendar/civil/validation.rs | FC-183 | Unique path match (provisional) |
| FC-183 | `src/calendar/civil/validation.rs` | temporal/civil_date.rs | — | Unresolved: no unique path |
| FC-184 | `src/calendar/compatibility/legacy.rs` | calendar/civil/validation.rs; temporal/parsing.rs | — | Unresolved: no unique path |
| FC-185 | `src/calendar/compatibility/mod.rs` | src/calendar/compatibility/legacy.rs | FC-184 | Unique path match (provisional) |
| FC-186 | `src/calendar/day_count/conventions.rs` | calendar/civil/validation.rs; numeric/fractions | — | Unresolved: no unique path |
| FC-187 | `src/calendar/day_count/mod.rs` | src/calendar/day_count/conventions.rs | FC-186 | Unique path match (provisional) |
| FC-188 | `src/calendar/intervals/boundaries.rs` | temporal/interval.rs; calendar/civil/validation.rs | — | Unresolved: no unique path |
| FC-189 | `src/calendar/intervals/mod.rs` | src/calendar/intervals/boundaries.rs | FC-188 | Unique path match (provisional) |
| FC-190 | `src/calendar/mod.rs` | src/calendar/business/mod.rs; src/calendar/civil/mod.rs; src/calendar/compatibility/mod.rs; src/calendar/day_count/mod.rs; src/calendar/intervals/mod.rs; src/calendar/temporal/mod.rs | — | Unresolved: no unique path |
| FC-191 | `src/calendar/temporal/mod.rs` | src/calendar/temporal/zones.rs | FC-192 | Unique path match (provisional) |
| FC-192 | `src/calendar/temporal/zones.rs` | temporal/instant.rs; temporal/offset.rs | — | Unresolved: no unique path |
| FC-193 | `src/jurisdiction/applicability/context.rs` | territory/relationships.rs; validity/bitemporal.rs | — | Unresolved: no unique path |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | src/jurisdiction/applicability/context.rs | FC-193 | Unique path match (provisional) |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | identity/authority.rs; validity/bitemporal.rs | — | Unresolved: no unique path |
| FC-196 | `src/jurisdiction/authority/mod.rs` | src/jurisdiction/authority/instruments.rs | FC-195 | Unique path match (provisional) |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | registry/validation.rs | — | Unresolved: no unique path |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | src/jurisdiction/compatibility/mapping.rs | FC-197 | Unique path match (provisional) |
| FC-199 | `src/jurisdiction/identity/authority.rs` | Common identifiers | — | Unresolved: no unique path |
| FC-200 | `src/jurisdiction/identity/mod.rs` | src/jurisdiction/identity/authority.rs | FC-199 | Unique path match (provisional) |
| FC-201 | `src/jurisdiction/mod.rs` | src/jurisdiction/applicability/mod.rs; src/jurisdiction/authority/mod.rs; src/jurisdiction/compatibility/mod.rs; src/jurisdiction/identity/mod.rs; src/jurisdiction/registry/mod.rs; src/jurisdiction/territory/mod.rs; src/jurisdiction/validity/mod.rs | — | Unresolved: no unique path |
| FC-202 | `src/jurisdiction/registry/mod.rs` | src/jurisdiction/registry/validation.rs | FC-203 | Unique path match (provisional) |
| FC-203 | `src/jurisdiction/registry/validation.rs` | identity/authority.rs; territory/relationships.rs | — | Unresolved: no unique path |
| FC-204 | `src/jurisdiction/territory/mod.rs` | src/jurisdiction/territory/relationships.rs | FC-205 | Unique path match (provisional) |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | Common identifiers; validity/bitemporal.rs | — | Unresolved: no unique path |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | Common temporal | — | Unresolved: no unique path |
| FC-207 | `src/jurisdiction/validity/mod.rs` | src/jurisdiction/validity/bitemporal.rs | FC-206 | Unique path match (provisional) |
| FC-208 | `src/classification/codes/mod.rs` | src/classification/codes/validation.rs | FC-209 | Unique path match (provisional) |
| FC-209 | `src/classification/codes/validation.rs` | schemes/identity.rs; history/retirement.rs | — | Unresolved: no unique path |
| FC-210 | `src/classification/concepts/hierarchy.rs` | schemes/identity.rs | — | Unresolved: no unique path |
| FC-211 | `src/classification/concepts/mod.rs` | src/classification/concepts/hierarchy.rs | FC-210 | Unique path match (provisional) |
| FC-212 | `src/classification/extensions/mod.rs` | src/classification/extensions/namespaces.rs | FC-213 | Unique path match (provisional) |
| FC-213 | `src/classification/extensions/namespaces.rs` | schemes/identity.rs | — | Unresolved: no unique path |
| FC-214 | `src/classification/history/mod.rs` | src/classification/history/retirement.rs | FC-215 | Unique path match (provisional) |
| FC-215 | `src/classification/history/retirement.rs` | schemes/identity.rs | — | Unresolved: no unique path |
| FC-216 | `src/classification/labels/localisation.rs` | schemes/identity.rs; internationalisation/locale/identity.rs | — | Unresolved: no unique path |
| FC-217 | `src/classification/labels/mod.rs` | src/classification/labels/localisation.rs | FC-216 | Unique path match (provisional) |
| FC-218 | `src/classification/mappings/crosswalk.rs` | schemes/identity.rs | — | Unresolved: no unique path |
| FC-219 | `src/classification/mappings/mod.rs` | src/classification/mappings/crosswalk.rs | FC-218 | Unique path match (provisional) |
| FC-220 | `src/classification/mod.rs` | src/classification/codes/mod.rs; src/classification/concepts/mod.rs; src/classification/extensions/mod.rs; src/classification/history/mod.rs; src/classification/labels/mod.rs; src/classification/mappings/mod.rs; src/classification/schemes/mod.rs | — | Unresolved: no unique path |
| FC-221 | `src/classification/schemes/identity.rs` | Common identifiers and versions | — | Unresolved: no unique path |
| FC-222 | `src/classification/schemes/mod.rs` | src/classification/schemes/identity.rs | FC-221 | Unique path match (provisional) |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | editions/validity.rs; jurisdiction/identity/authority.rs | — | Unresolved: no unique path |
| FC-224 | `src/standards/adoption/mod.rs` | src/standards/adoption/jurisdiction.rs | FC-223 | Unique path match (provisional) |
| FC-225 | `src/standards/editions/mod.rs` | src/standards/editions/validity.rs | FC-226 | Unique path match (provisional) |
| FC-226 | `src/standards/editions/validity.rs` | identity/issuers.rs; Common temporal | — | Unresolved: no unique path |
| FC-227 | `src/standards/identity/issuers.rs` | Common identifiers | — | Unresolved: no unique path |
| FC-228 | `src/standards/identity/mod.rs` | src/standards/identity/issuers.rs | FC-227 | Unique path match (provisional) |
| FC-229 | `src/standards/mod.rs` | src/standards/adoption/mod.rs; src/standards/editions/mod.rs; src/standards/identity/mod.rs; src/standards/policy/mod.rs; src/standards/provisions/mod.rs; src/standards/registry/mod.rs; src/standards/relationships/mod.rs | — | Unresolved: no unique path |
| FC-230 | `src/standards/policy/evidence.rs` | provisions/references.rs; adoption/jurisdiction.rs | — | Unresolved: no unique path |
| FC-231 | `src/standards/policy/mod.rs` | src/standards/policy/evidence.rs | FC-230 | Unique path match (provisional) |
| FC-232 | `src/standards/provisions/mod.rs` | src/standards/provisions/references.rs | FC-233 | Unique path match (provisional) |
| FC-233 | `src/standards/provisions/references.rs` | editions/validity.rs | — | Unresolved: no unique path |
| FC-234 | `src/standards/registry/mod.rs` | src/standards/registry/validation.rs | FC-235 | Unique path match (provisional) |
| FC-235 | `src/standards/registry/validation.rs` | identity/issuers.rs; provisions/references.rs | — | Unresolved: no unique path |
| FC-236 | `src/standards/relationships/mod.rs` | src/standards/relationships/supersession.rs | FC-237 | Unique path match (provisional) |
| FC-237 | `src/standards/relationships/supersession.rs` | editions/validity.rs | — | Unresolved: no unique path |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | src/internationalisation/compatibility/versions.rs | FC-239 | Unique path match (provisional) |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | locale/identity.rs | — | Unresolved: no unique path |
| FC-240 | `src/internationalisation/currency/mod.rs` | src/internationalisation/currency/presentation.rs | FC-241 | Unique path match (provisional) |
| FC-241 | `src/internationalisation/currency/presentation.rs` | currency registry; numbers/formatting.rs | — | Unresolved: no unique path |
| FC-242 | `src/internationalisation/dates/mod.rs` | src/internationalisation/dates/presentation.rs | FC-243 | Unique path match (provisional) |
| FC-243 | `src/internationalisation/dates/presentation.rs` | calendar civil validation; locale/identity.rs | — | Unresolved: no unique path |
| FC-244 | `src/internationalisation/locale/identity.rs` | Common identifiers | — | Unresolved: no unique path |
| FC-245 | `src/internationalisation/locale/mod.rs` | src/internationalisation/locale/identity.rs | FC-244 | Unique path match (provisional) |
| FC-246 | `src/internationalisation/mod.rs` | src/internationalisation/compatibility/mod.rs; src/internationalisation/currency/mod.rs; src/internationalisation/dates/mod.rs; src/internationalisation/locale/mod.rs; src/internationalisation/numbers/mod.rs; src/internationalisation/text/mod.rs | — | Unresolved: no unique path |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Common numeric rounding; locale/identity.rs | — | Unresolved: no unique path |
| FC-248 | `src/internationalisation/numbers/mod.rs` | src/internationalisation/numbers/formatting.rs; src/internationalisation/numbers/parsing.rs | — | Unresolved: no unique path |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Common decimal parsing; locale/identity.rs | — | Unresolved: no unique path |
| FC-250 | `src/internationalisation/text/direction.rs` | locale/identity.rs | — | Unresolved: no unique path |
| FC-251 | `src/internationalisation/text/messages.rs` | locale/identity.rs; numbers/formatting.rs | — | Unresolved: no unique path |
| FC-252 | `src/internationalisation/text/mod.rs` | src/internationalisation/text/direction.rs; src/internationalisation/text/messages.rs | — | Unresolved: no unique path |
| FC-253 | `src/commodities/delivery/mod.rs` | src/commodities/delivery/reference.rs | FC-254 | Unique path match (provisional) |
| FC-254 | `src/commodities/delivery/reference.rs` | Common identifiers and temporal | — | Unresolved: no unique path |
| FC-255 | `src/commodities/grades/mod.rs` | src/commodities/grades/specifications.rs | FC-256 | Unique path match (provisional) |
| FC-256 | `src/commodities/grades/specifications.rs` | identity/registry.rs; Units | — | Unresolved: no unique path |
| FC-257 | `src/commodities/history/mapping.rs` | identity/registry.rs | — | Unresolved: no unique path |
| FC-258 | `src/commodities/history/mod.rs` | src/commodities/history/mapping.rs | FC-257 | Unique path match (provisional) |
| FC-259 | `src/commodities/identity/mod.rs` | src/commodities/identity/registry.rs | FC-260 | Unique path match (provisional) |
| FC-260 | `src/commodities/identity/registry.rs` | Common identifiers | — | Unresolved: no unique path |
| FC-261 | `src/commodities/mod.rs` | src/commodities/delivery/mod.rs; src/commodities/grades/mod.rs; src/commodities/history/mod.rs; src/commodities/identity/mod.rs; src/commodities/pricing/mod.rs; src/commodities/quality/mod.rs; src/commodities/quantity/mod.rs | — | Unresolved: no unique path |
| FC-262 | `src/commodities/pricing/mod.rs` | src/commodities/pricing/reference.rs | FC-263 | Unique path match (provisional) |
| FC-263 | `src/commodities/pricing/reference.rs` | grades/specifications.rs; delivery/reference.rs; quantity/basis.rs | — | Unresolved: no unique path |
| FC-264 | `src/commodities/quality/evidence.rs` | grades/specifications.rs; Units | — | Unresolved: no unique path |
| FC-265 | `src/commodities/quality/mod.rs` | src/commodities/quality/evidence.rs | FC-264 | Unique path match (provisional) |
| FC-266 | `src/commodities/quantity/basis.rs` | Units; Common numeric | — | Unresolved: no unique path |
| FC-267 | `src/commodities/quantity/mod.rs` | src/commodities/quantity/basis.rs | FC-266 | Unique path match (provisional) |
| FC-268 | `src/contracts/amendments/lineage.rs` | identity/revisions.rs | — | Unresolved: no unique path |
| FC-269 | `src/contracts/amendments/mod.rs` | src/contracts/amendments/lineage.rs | FC-268 | Unique path match (provisional) |
| FC-270 | `src/contracts/evidence/mod.rs` | src/contracts/evidence/validation.rs | FC-271 | Unique path match (provisional) |
| FC-271 | `src/contracts/evidence/validation.rs` | identity/revisions.rs; Common cryptography | — | Unresolved: no unique path |
| FC-272 | `src/contracts/identity/mod.rs` | src/contracts/identity/revisions.rs | FC-273 | Unique path match (provisional) |
| FC-273 | `src/contracts/identity/revisions.rs` | Common identifiers and versions | — | Unresolved: no unique path |
| FC-274 | `src/contracts/mod.rs` | src/contracts/amendments/mod.rs; src/contracts/evidence/mod.rs; src/contracts/identity/mod.rs; src/contracts/terms/mod.rs | — | Unresolved: no unique path |
| FC-275 | `src/contracts/terms/consideration.rs` | Common Money; Units | — | Unresolved: no unique path |
| FC-276 | `src/contracts/terms/contingencies.rs` | identity/revisions.rs | — | Unresolved: no unique path |
| FC-277 | `src/contracts/terms/mod.rs` | src/contracts/terms/consideration.rs; src/contracts/terms/contingencies.rs; src/contracts/terms/rights.rs; src/contracts/terms/schedules.rs | — | Unresolved: no unique path |
| FC-278 | `src/contracts/terms/rights.rs` | identity/revisions.rs | — | Unresolved: no unique path |
| FC-279 | `src/contracts/terms/schedules.rs` | Calendar; identity/revisions.rs | — | Unresolved: no unique path |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | identity/registry.rs; Classification | — | Unresolved: no unique path |
| FC-281 | `src/financial_instruments/classification/mod.rs` | src/financial_instruments/classification/evidence.rs | FC-280 | Unique path match (provisional) |
| FC-282 | `src/financial_instruments/history/mod.rs` | src/financial_instruments/history/revisions.rs | FC-283 | Unique path match (provisional) |
| FC-283 | `src/financial_instruments/history/revisions.rs` | identity/registry.rs | — | Unresolved: no unique path |
| FC-284 | `src/financial_instruments/identity/mod.rs` | src/financial_instruments/identity/registry.rs | FC-285 | Unique path match (provisional) |
| FC-285 | `src/financial_instruments/identity/registry.rs` | Common identifiers | — | Unresolved: no unique path |
| FC-286 | `src/financial_instruments/mod.rs` | src/financial_instruments/classification/mod.rs; src/financial_instruments/history/mod.rs; src/financial_instruments/identity/mod.rs; src/financial_instruments/terms/mod.rs | — | Unresolved: no unique path |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | Contracts; Calendar; Common Money | — | Unresolved: no unique path |
| FC-288 | `src/financial_instruments/terms/collective.rs` | Contracts; identity/registry.rs | — | Unresolved: no unique path |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | Contracts; Common Money | — | Unresolved: no unique path |
| FC-290 | `src/financial_instruments/terms/debt.rs` | Contracts; Calendar; Financial Mathematics | — | Unresolved: no unique path |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | Contracts; Common numeric | — | Unresolved: no unique path |
| FC-292 | `src/financial_instruments/terms/equity.rs` | Contracts; identity/registry.rs | — | Unresolved: no unique path |
| FC-293 | `src/financial_instruments/terms/mod.rs` | src/financial_instruments/terms/cash_flows.rs; src/financial_instruments/terms/collective.rs; src/financial_instruments/terms/contingent.rs; src/financial_instruments/terms/debt.rs; src/financial_instruments/terms/derivatives.rs; src/financial_instruments/terms/equity.rs | — | Unresolved: no unique path |
| FC-294 | `src/economic_events/effects/mod.rs` | src/economic_events/effects/references.rs | FC-295 | Unique path match (provisional) |
| FC-295 | `src/economic_events/effects/references.rs` | identity/occurrence.rs | — | Unresolved: no unique path |
| FC-296 | `src/economic_events/evidence/mod.rs` | src/economic_events/evidence/provenance.rs | FC-297 | Unique path match (provisional) |
| FC-297 | `src/economic_events/evidence/provenance.rs` | Common cryptography | — | Unresolved: no unique path |
| FC-298 | `src/economic_events/facts/mod.rs` | src/economic_events/facts/resources.rs | FC-299 | Unique path match (provisional) |
| FC-299 | `src/economic_events/facts/resources.rs` | Units; identity/occurrence.rs | — | Unresolved: no unique path |
| FC-300 | `src/economic_events/identity/mod.rs` | src/economic_events/identity/occurrence.rs | FC-301 | Unique path match (provisional) |
| FC-301 | `src/economic_events/identity/occurrence.rs` | Common identifiers | — | Unresolved: no unique path |
| FC-302 | `src/economic_events/mod.rs` | src/economic_events/effects/mod.rs; src/economic_events/evidence/mod.rs; src/economic_events/facts/mod.rs; src/economic_events/identity/mod.rs; src/economic_events/relationships/mod.rs; src/economic_events/taxonomy/mod.rs; src/economic_events/temporal/mod.rs | — | Unresolved: no unique path |
| FC-303 | `src/economic_events/relationships/causality.rs` | identity/occurrence.rs | — | Unresolved: no unique path |
| FC-304 | `src/economic_events/relationships/mod.rs` | src/economic_events/relationships/causality.rs | FC-303 | Unique path match (provisional) |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | Classification | — | Unresolved: no unique path |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | src/economic_events/taxonomy/kinds.rs | FC-305 | Unique path match (provisional) |
| FC-307 | `src/economic_events/temporal/mod.rs` | src/economic_events/temporal/occurrence.rs | FC-308 | Unique path match (provisional) |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | Common temporal | — | Unresolved: no unique path |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | src/financial_math/cash_flows/present_value.rs | FC-310 | Unique path match (provisional) |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | Calendar; Common Money; time_value/discounting.rs | — | Unresolved: no unique path |
| FC-311 | `src/financial_math/curves/interpolation.rs` | Common numeric interpolation; rates/conventions.rs | — | Unresolved: no unique path |
| FC-312 | `src/financial_math/curves/mod.rs` | src/financial_math/curves/interpolation.rs | FC-311 | Unique path match (provisional) |
| FC-313 | `src/financial_math/mod.rs` | src/financial_math/cash_flows/mod.rs; src/financial_math/curves/mod.rs; src/financial_math/rates/mod.rs; src/financial_math/results/mod.rs; src/financial_math/schedules/mod.rs; src/financial_math/sensitivity/mod.rs; src/financial_math/solvers/mod.rs; src/financial_math/time_value/mod.rs | — | Unresolved: no unique path |
| FC-314 | `src/financial_math/rates/conventions.rs` | Calendar; Common numeric | — | Unresolved: no unique path |
| FC-315 | `src/financial_math/rates/mod.rs` | src/financial_math/rates/conventions.rs | FC-314 | Unique path match (provisional) |
| FC-316 | `src/financial_math/results/mod.rs` | src/financial_math/results/quantisation.rs | FC-317 | Unique path match (provisional) |
| FC-317 | `src/financial_math/results/quantisation.rs` | Common rounding and monetary conversion | — | Unresolved: no unique path |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | Calendar; Common Money; rates/conventions.rs | — | Unresolved: no unique path |
| FC-319 | `src/financial_math/schedules/mod.rs` | src/financial_math/schedules/amortisation.rs | FC-318 | Unique path match (provisional) |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | Common numerical approximation | — | Unresolved: no unique path |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | src/financial_math/sensitivity/derivatives.rs | FC-320 | Unique path match (provisional) |
| FC-322 | `src/financial_math/solvers/irr.rs` | Common solvers; cash_flows/present_value.rs | — | Unresolved: no unique path |
| FC-323 | `src/financial_math/solvers/mod.rs` | src/financial_math/solvers/irr.rs | FC-322 | Unique path match (provisional) |
| FC-324 | `src/financial_math/time_value/discounting.rs` | rates/conventions.rs; Common transcendental algorithms | — | Unresolved: no unique path |
| FC-325 | `src/financial_math/time_value/mod.rs` | src/financial_math/time_value/discounting.rs | FC-324 | Unique path match (provisional) |
| FC-326 | `src/statistics/aggregation/mod.rs` | src/statistics/aggregation/scenarios.rs | FC-327 | Unique path match (provisional) |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | probability/weights.rs; Common accumulation | — | Unresolved: no unique path |
| FC-328 | `src/statistics/descriptive/mod.rs` | src/statistics/descriptive/moments.rs | FC-329 | Unique path match (provisional) |
| FC-329 | `src/statistics/descriptive/moments.rs` | Common rational and accumulation | — | Unresolved: no unique path |
| FC-330 | `src/statistics/distributions/continuous.rs` | Common approximation; probability/weights.rs | — | Unresolved: no unique path |
| FC-331 | `src/statistics/distributions/discrete.rs` | probability/weights.rs; Common rational | — | Unresolved: no unique path |
| FC-332 | `src/statistics/distributions/mod.rs` | src/statistics/distributions/continuous.rs; src/statistics/distributions/discrete.rs | — | Unresolved: no unique path |
| FC-333 | `src/statistics/estimation/mod.rs` | src/statistics/estimation/regression.rs | FC-334 | Unique path match (provisional) |
| FC-334 | `src/statistics/estimation/regression.rs` | Common solvers; descriptive/moments.rs | — | Unresolved: no unique path |
| FC-335 | `src/statistics/forecasting/mod.rs` | src/statistics/forecasting/time_series.rs | FC-336 | Unique path match (provisional) |
| FC-336 | `src/statistics/forecasting/time_series.rs` | estimation/regression.rs; uncertainty/intervals.rs; Calendar | — | Unresolved: no unique path |
| FC-337 | `src/statistics/mod.rs` | src/statistics/aggregation/mod.rs; src/statistics/descriptive/mod.rs; src/statistics/distributions/mod.rs; src/statistics/estimation/mod.rs; src/statistics/forecasting/mod.rs; src/statistics/probability/mod.rs; src/statistics/ranking/mod.rs; src/statistics/sampling/mod.rs; src/statistics/uncertainty/mod.rs | — | Unresolved: no unique path |
| FC-338 | `src/statistics/probability/mod.rs` | src/statistics/probability/weights.rs | FC-339 | Unique path match (provisional) |
| FC-339 | `src/statistics/probability/weights.rs` | Common rational arithmetic | — | Unresolved: no unique path |
| FC-340 | `src/statistics/ranking/mod.rs` | src/statistics/ranking/quantiles.rs | FC-341 | Unique path match (provisional) |
| FC-341 | `src/statistics/ranking/quantiles.rs` | Common comparison and interpolation | — | Unresolved: no unique path |
| FC-342 | `src/statistics/sampling/mod.rs` | src/statistics/sampling/reproducibility.rs | FC-343 | Unique path match (provisional) |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | Common integers; distributions | — | Unresolved: no unique path |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | distributions; Common approximation | — | Unresolved: no unique path |
| FC-345 | `src/statistics/uncertainty/mod.rs` | src/statistics/uncertainty/intervals.rs | FC-344 | Unique path match (provisional) |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | survival/transitions.rs; Financial Mathematics | — | Unresolved: no unique path |
| FC-347 | `src/actuarial/annuities/mod.rs` | src/actuarial/annuities/life_contingent.rs | FC-346 | Unique path match (provisional) |
| FC-348 | `src/actuarial/assumptions/editions.rs` | Common versions; Calendar | — | Unresolved: no unique path |
| FC-349 | `src/actuarial/assumptions/mod.rs` | src/actuarial/assumptions/editions.rs | FC-348 | Unique path match (provisional) |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | survival/transitions.rs; Contracts; Common Money | — | Unresolved: no unique path |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | src/actuarial/cash_flows/contingencies.rs | FC-350 | Unique path match (provisional) |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | Statistics; assumptions/editions.rs | — | Unresolved: no unique path |
| FC-353 | `src/actuarial/experience/mod.rs` | src/actuarial/experience/assumption_changes.rs | FC-352 | Unique path match (provisional) |
| FC-354 | `src/actuarial/life_tables/mod.rs` | src/actuarial/life_tables/validation.rs | FC-355 | Unique path match (provisional) |
| FC-355 | `src/actuarial/life_tables/validation.rs` | Statistics weights; assumptions/editions.rs | — | Unresolved: no unique path |
| FC-356 | `src/actuarial/mod.rs` | src/actuarial/annuities/mod.rs; src/actuarial/assumptions/mod.rs; src/actuarial/cash_flows/mod.rs; src/actuarial/experience/mod.rs; src/actuarial/life_tables/mod.rs; src/actuarial/models/mod.rs; src/actuarial/results/mod.rs; src/actuarial/survival/mod.rs | — | Unresolved: no unique path |
| FC-357 | `src/actuarial/models/mod.rs` | src/actuarial/models/projection.rs | FC-358 | Unique path match (provisional) |
| FC-358 | `src/actuarial/models/projection.rs` | survival/transitions.rs; cash_flows/contingencies.rs | — | Unresolved: no unique path |
| FC-359 | `src/actuarial/results/assurance.rs` | assumptions/editions.rs; models/projection.rs | — | Unresolved: no unique path |
| FC-360 | `src/actuarial/results/mod.rs` | src/actuarial/results/assurance.rs | FC-359 | Unique path match (provisional) |
| FC-361 | `src/actuarial/survival/mod.rs` | src/actuarial/survival/transitions.rs | FC-362 | Unique path match (provisional) |
| FC-362 | `src/actuarial/survival/transitions.rs` | life_tables/validation.rs; Calendar | — | Unresolved: no unique path |
| FC-363 | `src/market_data/curves/mod.rs` | src/market_data/curves/observations.rs | FC-364 | Unique path match (provisional) |
| FC-364 | `src/market_data/curves/observations.rs` | observations/identity.rs; quotes/normalisation.rs | — | Unresolved: no unique path |
| FC-365 | `src/market_data/datasets/mod.rs` | src/market_data/datasets/portability.rs | FC-366 | Unique path match (provisional) |
| FC-366 | `src/market_data/datasets/portability.rs` | Common encoding and digests; series/revisions.rs | — | Unresolved: no unique path |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | Currency; observations/time.rs | — | Unresolved: no unique path |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | src/market_data/exchange_rates/authority.rs | FC-367 | Unique path match (provisional) |
| FC-369 | `src/market_data/mod.rs` | src/market_data/curves/mod.rs; src/market_data/datasets/mod.rs; src/market_data/exchange_rates/mod.rs; src/market_data/observations/mod.rs; src/market_data/quality/mod.rs; src/market_data/quotes/mod.rs; src/market_data/selection/mod.rs; src/market_data/series/mod.rs | — | Unresolved: no unique path |
| FC-370 | `src/market_data/observations/identity.rs` | Common identifiers; Financial Instruments | — | Unresolved: no unique path |
| FC-371 | `src/market_data/observations/mod.rs` | src/market_data/observations/identity.rs; src/market_data/observations/time.rs | — | Unresolved: no unique path |
| FC-372 | `src/market_data/observations/time.rs` | Common temporal; Calendar | — | Unresolved: no unique path |
| FC-373 | `src/market_data/quality/eligibility.rs` | observations/time.rs; quotes/normalisation.rs | — | Unresolved: no unique path |
| FC-374 | `src/market_data/quality/mod.rs` | src/market_data/quality/eligibility.rs | FC-373 | Unique path match (provisional) |
| FC-375 | `src/market_data/quotes/mod.rs` | src/market_data/quotes/normalisation.rs | FC-376 | Unique path match (provisional) |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Currency; Units; Common numeric | — | Unresolved: no unique path |
| FC-377 | `src/market_data/selection/evidence.rs` | quality/eligibility.rs; series/revisions.rs | — | Unresolved: no unique path |
| FC-378 | `src/market_data/selection/mod.rs` | src/market_data/selection/evidence.rs | FC-377 | Unique path match (provisional) |
| FC-379 | `src/market_data/series/mod.rs` | src/market_data/series/revisions.rs | FC-380 | Unique path match (provisional) |
| FC-380 | `src/market_data/series/revisions.rs` | observations/identity.rs; observations/time.rs | — | Unresolved: no unique path |
| FC-381 | `src/valuation/approaches/cost.rs` | Common Money; Units; inputs/evidence.rs | — | Unresolved: no unique path |
| FC-382 | `src/valuation/approaches/income.rs` | Financial Mathematics; inputs/evidence.rs | — | Unresolved: no unique path |
| FC-383 | `src/valuation/approaches/market.rs` | Market Data; inputs/evidence.rs | — | Unresolved: no unique path |
| FC-384 | `src/valuation/approaches/mod.rs` | src/valuation/approaches/cost.rs; src/valuation/approaches/income.rs; src/valuation/approaches/market.rs | — | Unresolved: no unique path |
| FC-385 | `src/valuation/history/mod.rs` | src/valuation/history/reproduction.rs | FC-386 | Unique path match (provisional) |
| FC-386 | `src/valuation/history/reproduction.rs` | methods/registry.rs; inputs/evidence.rs; Common encoding | — | Unresolved: no unique path |
| FC-387 | `src/valuation/inputs/evidence.rs` | Market Data; Currency; Units; Calendar | — | Unresolved: no unique path |
| FC-388 | `src/valuation/inputs/mod.rs` | src/valuation/inputs/evidence.rs | FC-387 | Unique path match (provisional) |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Standards; inputs/evidence.rs | — | Unresolved: no unique path |
| FC-390 | `src/valuation/measurement/mod.rs` | src/valuation/measurement/hierarchy.rs; src/valuation/measurement/recoverable.rs | — | Unresolved: no unique path |
| FC-391 | `src/valuation/measurement/recoverable.rs` | approaches/income.rs; approaches/market.rs; Standards | — | Unresolved: no unique path |
| FC-392 | `src/valuation/methods/mod.rs` | src/valuation/methods/registry.rs | FC-393 | Unique path match (provisional) |
| FC-393 | `src/valuation/methods/registry.rs` | Common identifiers and versions; Standards | — | Unresolved: no unique path |
| FC-394 | `src/valuation/mod.rs` | src/valuation/approaches/mod.rs; src/valuation/history/mod.rs; src/valuation/inputs/mod.rs; src/valuation/measurement/mod.rs; src/valuation/methods/mod.rs; src/valuation/pricing/mod.rs; src/valuation/results/mod.rs; src/valuation/uncertainty/mod.rs | — | Unresolved: no unique path |
| FC-395 | `src/valuation/pricing/mod.rs` | src/valuation/pricing/options.rs | FC-396 | Unique path match (provisional) |
| FC-396 | `src/valuation/pricing/options.rs` | Financial Instruments; Financial Mathematics; Statistics; inputs/evidence.rs | — | Unresolved: no unique path |
| FC-397 | `src/valuation/results/mod.rs` | src/valuation/results/quantisation.rs | FC-398 | Unique path match (provisional) |
| FC-398 | `src/valuation/results/quantisation.rs` | Common monetary and rounding | — | Unresolved: no unique path |
| FC-399 | `src/valuation/uncertainty/mod.rs` | src/valuation/uncertainty/sensitivity.rs | FC-400 | Unique path match (provisional) |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Financial Mathematics; Statistics; methods/registry.rs | — | Unresolved: no unique path |
| FC-401 | `COMMON-DESIGN.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-402 | `Cargo.toml` | ADR-001/003 and R1 | — | Unresolved: no unique path |
| FC-403 | `benches/accumulation.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified accumulation interfaces | — | Unresolved: no unique path |
| FC-404 | `benches/allocation.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified allocation interfaces | — | Unresolved: no unique path |
| FC-405 | `benches/encoding.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified encoding interfaces | — | Unresolved: no unique path |
| FC-406 | `benches/hashing.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified hashing interfaces | — | Unresolved: no unique path |
| FC-407 | `benches/identifiers.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified identifiers interfaces | — | Unresolved: no unique path |
| FC-408 | `benches/monetary.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified monetary interfaces | — | Unresolved: no unique path |
| FC-409 | `benches/numerical.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified numerical interfaces | — | Unresolved: no unique path |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-411 | `examples/exact_money.rs` | specifications/MONETARY-SEMANTICS.md | FC-414 | Unique path match (provisional) |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-416 | `test_vectors/arithmetic/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-417 | `test_vectors/compatibility/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-418 | `test_vectors/cryptographic/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-419 | `test_vectors/manifest.json` | conformance/PORTABLE-CONFORMANCE.md | FC-410 | Unique path match (provisional) |
| FC-420 | `test_vectors/monetary/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-421 | `test_vectors/temporal/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-422 | `tests/allocation/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-423 | `tests/arithmetic/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-424 | `tests/compatibility/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-425 | `tests/concurrency/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-426 | `tests/conformance.rs` | conformance/PORTABLE-CONFORMANCE.md | FC-410 | Unique path match (provisional) |
| FC-427 | `tests/conformance/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-428 | `tests/cross_component.rs` | conformance/PORTABLE-CONFORMANCE.md | FC-410 | Unique path match (provisional) |
| FC-429 | `tests/cryptography/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-430 | `tests/determinism/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-431 | `tests/encoding/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-432 | `tests/identifiers/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-433 | `tests/monetary/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-434 | `tests/precision/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-435 | `tests/properties/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-436 | `tests/resource_limits/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-437 | `tests/secret.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md | FC-415 | Unique path match (provisional) |
| FC-438 | `tests/specialists.rs` | conformance/PORTABLE-CONFORMANCE.md | FC-410 | Unique path match (provisional) |
| FC-439 | `tests/temporal/cases.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | Unresolved: no unique path |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-441 | `test_vectors/currency/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-442 | `tests/currency/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-445 | `tests/financial_instruments/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-447 | `test_vectors/units/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-448 | `tests/units/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-450 | `test_vectors/commodities/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-451 | `tests/commodities/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-454 | `tests/jurisdiction/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-456 | `test_vectors/calendar/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-457 | `tests/calendar/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-459 | `test_vectors/classification/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-460 | `tests/classification/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-462 | `test_vectors/standards/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-463 | `tests/standards/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-465 | `test_vectors/market_data/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-466 | `tests/market_data/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-468 | `test_vectors/valuation/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-469 | `tests/valuation/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-471 | `test_vectors/financial_math/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-472 | `tests/financial_math/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-474 | `test_vectors/actuarial/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-475 | `tests/actuarial/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-477 | `test_vectors/economic_events/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-478 | `tests/economic_events/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-480 | `test_vectors/contracts/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-481 | `tests/contracts/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-483 | `test_vectors/statistics/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-484 | `tests/statistics/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | Common ownership register; applicable FC contracts | — | Unresolved: no unique path |
| FC-486 | `test_vectors/internationalisation/vectors.json` | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | Unresolved: no unique path |
| FC-487 | `tests/internationalisation/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | Unresolved: no unique path |

## Parallel planning layers

Only declared-root-reachable candidates appear here. Layers are provisional and do not authorize implementation; additional dependencies and acceptance tests must be checked.

- Layer 0: FC-006, FC-015, FC-046, FC-047, FC-048, FC-049, FC-050, FC-051, FC-052
- Layer 1: FC-001, FC-007, FC-008, FC-011, FC-014, FC-016, FC-044, FC-053, FC-054, FC-058, FC-061, FC-064, FC-067, FC-075, FC-076, FC-078, FC-084, FC-090, FC-091, FC-094, FC-095, FC-102, FC-103
- Layer 2: FC-002, FC-003, FC-004, FC-005, FC-009, FC-012, FC-013, FC-017, FC-021, FC-024, FC-030, FC-031, FC-034, FC-041, FC-055, FC-056, FC-057, FC-059, FC-060, FC-062, FC-063, FC-065, FC-085, FC-093, FC-097, FC-100, FC-109
- Layer 3: FC-010, FC-018, FC-025, FC-026, FC-032, FC-037, FC-039, FC-079, FC-086, FC-087, FC-092, FC-096, FC-099, FC-101, FC-105, FC-107
- Layer 4: FC-019, FC-020, FC-023, FC-035, FC-040, FC-088, FC-098, FC-106, FC-155
- Layer 5: FC-022, FC-027, FC-028, FC-029, FC-036, FC-089, FC-108
- Layer 6: FC-033, FC-038

## Cycles

No cycles detected in matched edges.

## Initialization and release gates

- Pure primitives must not read global clocks, mutable reference registries or runtime state during initialization. Inject immutable versioned context; reject missing required evidence.
- Module declarations and manifests must build incrementally; no reverse dependency from Common into domains, ledger or runtime.
- Resolve ambiguous anchors by inspecting contract inputs, outputs and actual public symbols; record every additional edge and rerun strongly connected component checks.
- Compile each layer with its tests; verify cargo metadata and feature-specific graphs before adoption. Break cycles by extracting shared types or passing explicit interfaces, never by duplicating financial authority.
- Preserve existing public Money and ledger digest compatibility. Roll back unqualified migration without altering historical records.


## Batch 61 — Composite prerequisite reconciliation
See `COMPOSITE-PREREQUISITE-RECONCILIATION.md` under Common assurance. Of 283 unresolved anchors, 96 fully matched, 52 partially matched, 135 open. All matches remain provisional; broad semantic anchors require owner review. No source or D4 qualification performed.


## Batch 73 dependency governance

Provisional file edges are not Cargo edges; DG-01 and DG-12 require separate resolved graph evidence. See `assurance/DEPENDENCY-GOVERNANCE-QUALIFICATION.md` relative to Common root.


## Batch 97 — Dependency graph qualification
Reconstructed 573 provisional edges across 487 canonical contracts; 0 nodes remain after topological elimination. See Common assurance `DEPENDENCY-GRAPH-QUALIFICATION.md` for edge register and admission rules. Fresh workspace manifest confirms only root Common membership. No actual Cargo graph or executable verification; 187 incomplete contracts unchanged.
