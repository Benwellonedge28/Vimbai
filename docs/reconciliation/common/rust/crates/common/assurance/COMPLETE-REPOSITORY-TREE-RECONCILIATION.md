# Batch 191 — Complete Common tree reconciliation

Repository tree at commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, path `rust/crates/common`: recursive listing returned all 50 entries (32 blobs, 18 trees). Git blob IDs below are tree metadata, not fresh content inspection.

16 canonical paths present; 471 absent at this commit; 16 existing specialist design documents outside the canonical target register must be preserved. No deletion, admission or implementation authorised.

## Canonical path comparison

| Contract | Path | Tree disposition | Blob |
|---|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-002 | `src/numeric/decimal/parsing.rs` | Absent: proposed creation, subject to qualification | — |
| FC-003 | `src/numeric/decimal/comparison.rs` | Absent: proposed creation, subject to qualification | — |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | Absent: proposed creation, subject to qualification | — |
| FC-005 | `src/numeric/decimal/canonical.rs` | Absent: proposed creation, subject to qualification | — |
| FC-006 | `src/numeric/integer/checked.rs` | Absent: proposed creation, subject to qualification | — |
| FC-007 | `src/numeric/integer/conversion.rs` | Absent: proposed creation, subject to qualification | — |
| FC-008 | `src/numeric/fractions/rational.rs` | Absent: proposed creation, subject to qualification | — |
| FC-009 | `src/numeric/fractions/ratio.rs` | Absent: proposed creation, subject to qualification | — |
| FC-010 | `src/numeric/fractions/percentage.rs` | Absent: proposed creation, subject to qualification | — |
| FC-011 | `src/numeric/precision/context.rs` | Absent: proposed creation, subject to qualification | — |
| FC-012 | `src/numeric/precision/exactness.rs` | Absent: proposed creation, subject to qualification | — |
| FC-013 | `src/numeric/precision/representability.rs` | Absent: proposed creation, subject to qualification | — |
| FC-014 | `src/numeric/precision/scale.rs` | Absent: proposed creation, subject to qualification | — |
| FC-015 | `src/numeric/rounding/modes.rs` | Absent: proposed creation, subject to qualification | — |
| FC-016 | `src/numeric/rounding/quantization.rs` | Absent: proposed creation, subject to qualification | — |
| FC-017 | `src/numeric/rounding/residual.rs` | Absent: proposed creation, subject to qualification | — |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | Absent: proposed creation, subject to qualification | — |
| FC-019 | `src/numeric/approximation/finite.rs` | Absent: proposed creation, subject to qualification | — |
| FC-020 | `src/numeric/approximation/tolerance.rs` | Absent: proposed creation, subject to qualification | — |
| FC-021 | `src/numeric/approximation/interpolation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-022 | `src/numeric/approximation/solvers.rs` | Absent: proposed creation, subject to qualification | — |
| FC-023 | `src/numeric/approximation/transcendental.rs` | Absent: proposed creation, subject to qualification | — |
| FC-024 | `src/monetary/representation/amount.rs` | Absent: proposed creation, subject to qualification | — |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Absent: proposed creation, subject to qualification | — |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Absent: proposed creation, subject to qualification | — |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Absent: proposed creation, subject to qualification | — |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Absent: proposed creation, subject to qualification | — |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Absent: proposed creation, subject to qualification | — |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Absent: proposed creation, subject to qualification | — |
| FC-031 | `src/monetary/arithmetic/division.rs` | Absent: proposed creation, subject to qualification | — |
| FC-032 | `src/monetary/conversion/exact.rs` | Absent: proposed creation, subject to qualification | — |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Absent: proposed creation, subject to qualification | — |
| FC-034 | `src/monetary/conversion/quantized.rs` | Absent: proposed creation, subject to qualification | — |
| FC-035 | `src/monetary/allocation/proportional.rs` | Absent: proposed creation, subject to qualification | — |
| FC-036 | `src/monetary/allocation/weighted.rs` | Absent: proposed creation, subject to qualification | — |
| FC-037 | `src/monetary/allocation/remainder.rs` | Absent: proposed creation, subject to qualification | — |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-039 | `src/monetary/validation/amount.rs` | Absent: proposed creation, subject to qualification | — |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Absent: proposed creation, subject to qualification | — |
| FC-041 | `src/monetary/validation/scale.rs` | Absent: proposed creation, subject to qualification | — |
| FC-042 | `src/foundation/types.rs` | Absent: proposed creation, subject to qualification | — |
| FC-043 | `src/foundation/semantics.rs` | Absent: proposed creation, subject to qualification | — |
| FC-044 | `src/foundation/invariants.rs` | Absent: proposed creation, subject to qualification | — |
| FC-045 | `src/foundation/capabilities.rs` | Absent: proposed creation, subject to qualification | — |
| FC-046 | `src/errors/arithmetic.rs` | Absent: proposed creation, subject to qualification | — |
| FC-047 | `src/errors/compatibility.rs` | Absent: proposed creation, subject to qualification | — |
| FC-048 | `src/errors/conversion.rs` | Absent: proposed creation, subject to qualification | — |
| FC-049 | `src/errors/representation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-050 | `src/errors/resource.rs` | Absent: proposed creation, subject to qualification | — |
| FC-051 | `src/errors/temporal.rs` | Absent: proposed creation, subject to qualification | — |
| FC-052 | `src/errors/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-053 | `src/primitives/identifiers/representation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-054 | `src/primitives/identifiers/namespace.rs` | Absent: proposed creation, subject to qualification | — |
| FC-055 | `src/primitives/identifiers/parsing.rs` | Absent: proposed creation, subject to qualification | — |
| FC-056 | `src/primitives/identifiers/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-057 | `src/primitives/identifiers/generation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-058 | `src/primitives/versions/representation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-059 | `src/primitives/versions/comparison.rs` | Absent: proposed creation, subject to qualification | — |
| FC-060 | `src/primitives/versions/progression.rs` | Absent: proposed creation, subject to qualification | — |
| FC-061 | `src/primitives/sequences/representation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-062 | `src/primitives/sequences/progression.rs` | Absent: proposed creation, subject to qualification | — |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | Absent: proposed creation, subject to qualification | — |
| FC-064 | `src/primitives/ranges/bounds.rs` | Absent: proposed creation, subject to qualification | — |
| FC-065 | `src/primitives/ranges/intervals.rs` | Absent: proposed creation, subject to qualification | — |
| FC-066 | `src/primitives/values/comparison.rs` | Absent: proposed creation, subject to qualification | — |
| FC-067 | `src/primitives/values/presence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-068 | `src/primitives/values/typed_value.rs` | Absent: proposed creation, subject to qualification | — |
| FC-069 | `src/accumulation/sum.rs` | Absent: proposed creation, subject to qualification | — |
| FC-070 | `src/accumulation/incremental.rs` | Absent: proposed creation, subject to qualification | — |
| FC-071 | `src/accumulation/keyed.rs` | Absent: proposed creation, subject to qualification | — |
| FC-072 | `src/accumulation/merge.rs` | Absent: proposed creation, subject to qualification | — |
| FC-073 | `src/accumulation/ordered.rs` | Absent: proposed creation, subject to qualification | — |
| FC-074 | `src/accumulation/signed_movement.rs` | Absent: proposed creation, subject to qualification | — |
| FC-075 | `src/temporal/civil_date.rs` | Absent: proposed creation, subject to qualification | — |
| FC-076 | `src/temporal/instant.rs` | Absent: proposed creation, subject to qualification | — |
| FC-077 | `src/temporal/duration.rs` | Absent: proposed creation, subject to qualification | — |
| FC-078 | `src/temporal/offset.rs` | Absent: proposed creation, subject to qualification | — |
| FC-079 | `src/temporal/interval.rs` | Absent: proposed creation, subject to qualification | — |
| FC-080 | `src/temporal/parsing.rs` | Absent: proposed creation, subject to qualification | — |
| FC-081 | `src/temporal/clocks/contract.rs` | Absent: proposed creation, subject to qualification | — |
| FC-082 | `src/temporal/clocks/supplied.rs` | Absent: proposed creation, subject to qualification | — |
| FC-083 | `src/temporal/clocks/system.rs` | Absent: proposed creation, subject to qualification | — |
| FC-084 | `src/cryptography/digest/algorithm.rs` | Absent: proposed creation, subject to qualification | — |
| FC-085 | `src/cryptography/digest/representation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-086 | `src/cryptography/digest/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-087 | `src/cryptography/hashing/sha256.rs` | Absent: proposed creation, subject to qualification | — |
| FC-088 | `src/cryptography/hashing/streaming.rs` | Absent: proposed creation, subject to qualification | — |
| FC-089 | `src/cryptography/hashing/verification.rs` | Absent: proposed creation, subject to qualification | — |
| FC-090 | `src/encoding/binary/base64.rs` | Absent: proposed creation, subject to qualification | — |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | Absent: proposed creation, subject to qualification | — |
| FC-092 | `src/encoding/canonical/decimal.rs` | Absent: proposed creation, subject to qualification | — |
| FC-093 | `src/encoding/canonical/integer.rs` | Absent: proposed creation, subject to qualification | — |
| FC-094 | `src/encoding/canonical/ordering.rs` | Absent: proposed creation, subject to qualification | — |
| FC-095 | `src/encoding/canonical/text.rs` | Absent: proposed creation, subject to qualification | — |
| FC-096 | `src/encoding/structured/extraction.rs` | Absent: proposed creation, subject to qualification | — |
| FC-097 | `src/encoding/structured/presence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-098 | `src/encoding/structured/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-099 | `src/validation/numeric.rs` | Absent: proposed creation, subject to qualification | — |
| FC-100 | `src/validation/presence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-101 | `src/validation/range.rs` | Absent: proposed creation, subject to qualification | — |
| FC-102 | `src/validation/resource_budget.rs` | Absent: proposed creation, subject to qualification | — |
| FC-103 | `src/validation/text.rs` | Absent: proposed creation, subject to qualification | — |
| FC-104 | `src/compatibility/deprecated_exports.rs` | Absent: proposed creation, subject to qualification | — |
| FC-105 | `src/compatibility/legacy_decimal.rs` | Absent: proposed creation, subject to qualification | — |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | Absent: proposed creation, subject to qualification | — |
| FC-107 | `src/compatibility/legacy_identifier.rs` | Absent: proposed creation, subject to qualification | — |
| FC-108 | `src/compatibility/legacy_payload.rs` | Absent: proposed creation, subject to qualification | — |
| FC-109 | `src/compatibility/legacy_rounding.rs` | Absent: proposed creation, subject to qualification | — |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | Absent: proposed creation, subject to qualification | — |
| FC-111 | `src/accumulation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-112 | `src/compatibility/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-113 | `src/cryptography/digest/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-114 | `src/cryptography/hashing/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-115 | `src/cryptography/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-116 | `src/encoding/binary/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-117 | `src/encoding/canonical/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-118 | `src/encoding/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-119 | `src/encoding/structured/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-120 | `src/errors/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-121 | `src/foundation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-122 | `src/monetary/allocation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-123 | `src/monetary/arithmetic/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-124 | `src/monetary/conversion/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-125 | `src/monetary/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-126 | `src/monetary/representation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-127 | `src/monetary/validation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-128 | `src/numeric/approximation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-129 | `src/numeric/decimal/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-130 | `src/numeric/fractions/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-131 | `src/numeric/integer/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-132 | `src/numeric/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-133 | `src/numeric/precision/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-134 | `src/numeric/rounding/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-135 | `src/primitives/identifiers/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-136 | `src/primitives/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-137 | `src/primitives/ranges/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-138 | `src/primitives/sequences/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-139 | `src/primitives/values/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-140 | `src/primitives/versions/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-141 | `src/temporal/clocks/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-142 | `src/temporal/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-143 | `src/validation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-144 | `src/clock.rs` | Existing: inspect and reconcile | 7d656493ea94c194df5e14d12ef5bfac27a9383e |
| FC-145 | `src/currencies.rs` | Existing: inspect and reconcile | 13388348dddf5744e8a45cab3c223aea784210bc |
| FC-146 | `src/iso_currencies.rs` | Existing: inspect and reconcile | c16034b4a11abc8c199742f77ce7c98422919e23 |
| FC-147 | `src/dates.rs` | Existing: inspect and reconcile | c6a2e8b74659c24ef1981631cfe21b09d854d615 |
| FC-148 | `src/document_money.rs` | Existing: inspect and reconcile | fabb46fc940676e3b61a220314d82361ecbcc5a0 |
| FC-149 | `src/fx.rs` | Existing: inspect and reconcile | dfbb3fe43bbfae3bdb6e67eb42d1edc1b658b18 |
| FC-150 | `src/hash.rs` | Existing: inspect and reconcile | d594ca880ce8314235789b428afc40426067b420 |
| FC-151 | `src/ids.rs` | Existing: inspect and reconcile | 15163aa4bfbf170f18c5845733a2be5b1c3f4512 |
| FC-152 | `src/ledger.rs` | Existing: inspect and reconcile | 59a910da33250918945d6c4d50e9ce5c8f9facb4 |
| FC-153 | `src/money.rs` | Existing: inspect and reconcile | b16044469561c837cd6dde8ab67bf3f6600dca05 |
| FC-154 | `src/normal.rs` | Existing: inspect and reconcile | 659c69aa78b9b26481d995fbf38203db360ca914 |
| FC-155 | `src/numbers.rs` | Existing: inspect and reconcile | 527a3822d8574b88cd0b90a815371336839bcd29 |
| FC-156 | `src/lib.rs` | Existing: inspect and reconcile | 73ad8040a697df04af553b24bb660f5b624d1a4a |
| FC-157 | `src/currency/compatibility/legacy.rs` | Absent: proposed creation, subject to qualification | — |
| FC-158 | `src/currency/compatibility/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-159 | `src/currency/conversion/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-160 | `src/currency/conversion/rates.rs` | Absent: proposed creation, subject to qualification | — |
| FC-161 | `src/currency/conversion/redenomination.rs` | Absent: proposed creation, subject to qualification | — |
| FC-162 | `src/currency/conversion/rounding.rs` | Absent: proposed creation, subject to qualification | — |
| FC-163 | `src/currency/denomination/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-164 | `src/currency/denomination/subdivision.rs` | Absent: proposed creation, subject to qualification | — |
| FC-165 | `src/currency/identity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-166 | `src/currency/identity/registry.rs` | Absent: proposed creation, subject to qualification | — |
| FC-167 | `src/currency/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-168 | `src/units/conversion/affine.rs` | Absent: proposed creation, subject to qualification | — |
| FC-169 | `src/units/conversion/contextual.rs` | Absent: proposed creation, subject to qualification | — |
| FC-170 | `src/units/conversion/linear.rs` | Absent: proposed creation, subject to qualification | — |
| FC-171 | `src/units/conversion/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-172 | `src/units/dimensions/algebra.rs` | Absent: proposed creation, subject to qualification | — |
| FC-173 | `src/units/dimensions/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-174 | `src/units/identity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-175 | `src/units/identity/registry.rs` | Absent: proposed creation, subject to qualification | — |
| FC-176 | `src/units/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-177 | `src/units/quantities/allocation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-178 | `src/units/quantities/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-179 | `src/calendar/business/adjustment.rs` | Absent: proposed creation, subject to qualification | — |
| FC-180 | `src/calendar/business/editions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-181 | `src/calendar/business/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-182 | `src/calendar/civil/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-183 | `src/calendar/civil/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-184 | `src/calendar/compatibility/legacy.rs` | Absent: proposed creation, subject to qualification | — |
| FC-185 | `src/calendar/compatibility/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-186 | `src/calendar/day_count/conventions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-187 | `src/calendar/day_count/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-188 | `src/calendar/intervals/boundaries.rs` | Absent: proposed creation, subject to qualification | — |
| FC-189 | `src/calendar/intervals/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-190 | `src/calendar/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-191 | `src/calendar/temporal/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-192 | `src/calendar/temporal/zones.rs` | Absent: proposed creation, subject to qualification | — |
| FC-193 | `src/jurisdiction/applicability/context.rs` | Absent: proposed creation, subject to qualification | — |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | Absent: proposed creation, subject to qualification | — |
| FC-196 | `src/jurisdiction/authority/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | Absent: proposed creation, subject to qualification | — |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-199 | `src/jurisdiction/identity/authority.rs` | Absent: proposed creation, subject to qualification | — |
| FC-200 | `src/jurisdiction/identity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-201 | `src/jurisdiction/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-202 | `src/jurisdiction/registry/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-203 | `src/jurisdiction/registry/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-204 | `src/jurisdiction/territory/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | Absent: proposed creation, subject to qualification | — |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | Absent: proposed creation, subject to qualification | — |
| FC-207 | `src/jurisdiction/validity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-208 | `src/classification/codes/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-209 | `src/classification/codes/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Absent: proposed creation, subject to qualification | — |
| FC-211 | `src/classification/concepts/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-212 | `src/classification/extensions/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-213 | `src/classification/extensions/namespaces.rs` | Absent: proposed creation, subject to qualification | — |
| FC-214 | `src/classification/history/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-215 | `src/classification/history/retirement.rs` | Absent: proposed creation, subject to qualification | — |
| FC-216 | `src/classification/labels/localisation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-217 | `src/classification/labels/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Absent: proposed creation, subject to qualification | — |
| FC-219 | `src/classification/mappings/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-220 | `src/classification/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-221 | `src/classification/schemes/identity.rs` | Absent: proposed creation, subject to qualification | — |
| FC-222 | `src/classification/schemes/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Absent: proposed creation, subject to qualification | — |
| FC-224 | `src/standards/adoption/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-225 | `src/standards/editions/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-226 | `src/standards/editions/validity.rs` | Absent: proposed creation, subject to qualification | — |
| FC-227 | `src/standards/identity/issuers.rs` | Absent: proposed creation, subject to qualification | — |
| FC-228 | `src/standards/identity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-229 | `src/standards/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-230 | `src/standards/policy/evidence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-231 | `src/standards/policy/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-232 | `src/standards/provisions/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-233 | `src/standards/provisions/references.rs` | Absent: proposed creation, subject to qualification | — |
| FC-234 | `src/standards/registry/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-235 | `src/standards/registry/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-236 | `src/standards/relationships/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-237 | `src/standards/relationships/supersession.rs` | Absent: proposed creation, subject to qualification | — |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-240 | `src/internationalisation/currency/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-241 | `src/internationalisation/currency/presentation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-242 | `src/internationalisation/dates/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-243 | `src/internationalisation/dates/presentation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-244 | `src/internationalisation/locale/identity.rs` | Absent: proposed creation, subject to qualification | — |
| FC-245 | `src/internationalisation/locale/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-246 | `src/internationalisation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Absent: proposed creation, subject to qualification | — |
| FC-248 | `src/internationalisation/numbers/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Absent: proposed creation, subject to qualification | — |
| FC-250 | `src/internationalisation/text/direction.rs` | Absent: proposed creation, subject to qualification | — |
| FC-251 | `src/internationalisation/text/messages.rs` | Absent: proposed creation, subject to qualification | — |
| FC-252 | `src/internationalisation/text/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-253 | `src/commodities/delivery/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-254 | `src/commodities/delivery/reference.rs` | Absent: proposed creation, subject to qualification | — |
| FC-255 | `src/commodities/grades/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-256 | `src/commodities/grades/specifications.rs` | Absent: proposed creation, subject to qualification | — |
| FC-257 | `src/commodities/history/mapping.rs` | Absent: proposed creation, subject to qualification | — |
| FC-258 | `src/commodities/history/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-259 | `src/commodities/identity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-260 | `src/commodities/identity/registry.rs` | Absent: proposed creation, subject to qualification | — |
| FC-261 | `src/commodities/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-262 | `src/commodities/pricing/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-263 | `src/commodities/pricing/reference.rs` | Absent: proposed creation, subject to qualification | — |
| FC-264 | `src/commodities/quality/evidence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-265 | `src/commodities/quality/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-266 | `src/commodities/quantity/basis.rs` | Absent: proposed creation, subject to qualification | — |
| FC-267 | `src/commodities/quantity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-268 | `src/contracts/amendments/lineage.rs` | Absent: proposed creation, subject to qualification | — |
| FC-269 | `src/contracts/amendments/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-270 | `src/contracts/evidence/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-271 | `src/contracts/evidence/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-272 | `src/contracts/identity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-273 | `src/contracts/identity/revisions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-274 | `src/contracts/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-275 | `src/contracts/terms/consideration.rs` | Absent: proposed creation, subject to qualification | — |
| FC-276 | `src/contracts/terms/contingencies.rs` | Absent: proposed creation, subject to qualification | — |
| FC-277 | `src/contracts/terms/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-278 | `src/contracts/terms/rights.rs` | Absent: proposed creation, subject to qualification | — |
| FC-279 | `src/contracts/terms/schedules.rs` | Absent: proposed creation, subject to qualification | — |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-281 | `src/financial_instruments/classification/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-282 | `src/financial_instruments/history/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-283 | `src/financial_instruments/history/revisions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-284 | `src/financial_instruments/identity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-285 | `src/financial_instruments/identity/registry.rs` | Absent: proposed creation, subject to qualification | — |
| FC-286 | `src/financial_instruments/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | Absent: proposed creation, subject to qualification | — |
| FC-288 | `src/financial_instruments/terms/collective.rs` | Absent: proposed creation, subject to qualification | — |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | Absent: proposed creation, subject to qualification | — |
| FC-290 | `src/financial_instruments/terms/debt.rs` | Absent: proposed creation, subject to qualification | — |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | Absent: proposed creation, subject to qualification | — |
| FC-292 | `src/financial_instruments/terms/equity.rs` | Absent: proposed creation, subject to qualification | — |
| FC-293 | `src/financial_instruments/terms/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-294 | `src/economic_events/effects/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-295 | `src/economic_events/effects/references.rs` | Absent: proposed creation, subject to qualification | — |
| FC-296 | `src/economic_events/evidence/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-297 | `src/economic_events/evidence/provenance.rs` | Absent: proposed creation, subject to qualification | — |
| FC-298 | `src/economic_events/facts/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-299 | `src/economic_events/facts/resources.rs` | Absent: proposed creation, subject to qualification | — |
| FC-300 | `src/economic_events/identity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-301 | `src/economic_events/identity/occurrence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-302 | `src/economic_events/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-303 | `src/economic_events/relationships/causality.rs` | Absent: proposed creation, subject to qualification | — |
| FC-304 | `src/economic_events/relationships/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | Absent: proposed creation, subject to qualification | — |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-307 | `src/economic_events/temporal/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | Absent: proposed creation, subject to qualification | — |
| FC-311 | `src/financial_math/curves/interpolation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-312 | `src/financial_math/curves/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-313 | `src/financial_math/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-314 | `src/financial_math/rates/conventions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-315 | `src/financial_math/rates/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-316 | `src/financial_math/results/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-317 | `src/financial_math/results/quantisation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-319 | `src/financial_math/schedules/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | Absent: proposed creation, subject to qualification | — |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-322 | `src/financial_math/solvers/irr.rs` | Absent: proposed creation, subject to qualification | — |
| FC-323 | `src/financial_math/solvers/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-324 | `src/financial_math/time_value/discounting.rs` | Absent: proposed creation, subject to qualification | — |
| FC-325 | `src/financial_math/time_value/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-326 | `src/statistics/aggregation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | Absent: proposed creation, subject to qualification | — |
| FC-328 | `src/statistics/descriptive/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-329 | `src/statistics/descriptive/moments.rs` | Absent: proposed creation, subject to qualification | — |
| FC-330 | `src/statistics/distributions/continuous.rs` | Absent: proposed creation, subject to qualification | — |
| FC-331 | `src/statistics/distributions/discrete.rs` | Absent: proposed creation, subject to qualification | — |
| FC-332 | `src/statistics/distributions/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-333 | `src/statistics/estimation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-334 | `src/statistics/estimation/regression.rs` | Absent: proposed creation, subject to qualification | — |
| FC-335 | `src/statistics/forecasting/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-336 | `src/statistics/forecasting/time_series.rs` | Absent: proposed creation, subject to qualification | — |
| FC-337 | `src/statistics/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-338 | `src/statistics/probability/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-339 | `src/statistics/probability/weights.rs` | Absent: proposed creation, subject to qualification | — |
| FC-340 | `src/statistics/ranking/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-341 | `src/statistics/ranking/quantiles.rs` | Absent: proposed creation, subject to qualification | — |
| FC-342 | `src/statistics/sampling/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | Absent: proposed creation, subject to qualification | — |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | Absent: proposed creation, subject to qualification | — |
| FC-345 | `src/statistics/uncertainty/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | Absent: proposed creation, subject to qualification | — |
| FC-347 | `src/actuarial/annuities/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-348 | `src/actuarial/assumptions/editions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-349 | `src/actuarial/assumptions/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | Absent: proposed creation, subject to qualification | — |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | Absent: proposed creation, subject to qualification | — |
| FC-353 | `src/actuarial/experience/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-354 | `src/actuarial/life_tables/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-355 | `src/actuarial/life_tables/validation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-356 | `src/actuarial/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-357 | `src/actuarial/models/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-358 | `src/actuarial/models/projection.rs` | Absent: proposed creation, subject to qualification | — |
| FC-359 | `src/actuarial/results/assurance.rs` | Absent: proposed creation, subject to qualification | — |
| FC-360 | `src/actuarial/results/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-361 | `src/actuarial/survival/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-362 | `src/actuarial/survival/transitions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-363 | `src/market_data/curves/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-364 | `src/market_data/curves/observations.rs` | Absent: proposed creation, subject to qualification | — |
| FC-365 | `src/market_data/datasets/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-366 | `src/market_data/datasets/portability.rs` | Absent: proposed creation, subject to qualification | — |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | Absent: proposed creation, subject to qualification | — |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-369 | `src/market_data/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-370 | `src/market_data/observations/identity.rs` | Absent: proposed creation, subject to qualification | — |
| FC-371 | `src/market_data/observations/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-372 | `src/market_data/observations/time.rs` | Absent: proposed creation, subject to qualification | — |
| FC-373 | `src/market_data/quality/eligibility.rs` | Absent: proposed creation, subject to qualification | — |
| FC-374 | `src/market_data/quality/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-375 | `src/market_data/quotes/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-377 | `src/market_data/selection/evidence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-378 | `src/market_data/selection/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-379 | `src/market_data/series/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-380 | `src/market_data/series/revisions.rs` | Absent: proposed creation, subject to qualification | — |
| FC-381 | `src/valuation/approaches/cost.rs` | Absent: proposed creation, subject to qualification | — |
| FC-382 | `src/valuation/approaches/income.rs` | Absent: proposed creation, subject to qualification | — |
| FC-383 | `src/valuation/approaches/market.rs` | Absent: proposed creation, subject to qualification | — |
| FC-384 | `src/valuation/approaches/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-385 | `src/valuation/history/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-386 | `src/valuation/history/reproduction.rs` | Absent: proposed creation, subject to qualification | — |
| FC-387 | `src/valuation/inputs/evidence.rs` | Absent: proposed creation, subject to qualification | — |
| FC-388 | `src/valuation/inputs/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Absent: proposed creation, subject to qualification | — |
| FC-390 | `src/valuation/measurement/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Absent: proposed creation, subject to qualification | — |
| FC-392 | `src/valuation/methods/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-393 | `src/valuation/methods/registry.rs` | Absent: proposed creation, subject to qualification | — |
| FC-394 | `src/valuation/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-395 | `src/valuation/pricing/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-396 | `src/valuation/pricing/options.rs` | Absent: proposed creation, subject to qualification | — |
| FC-397 | `src/valuation/results/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-398 | `src/valuation/results/quantisation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-399 | `src/valuation/uncertainty/mod.rs` | Absent: proposed creation, subject to qualification | — |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Absent: proposed creation, subject to qualification | — |
| FC-401 | `COMMON-DESIGN.md` | Existing: inspect and reconcile | 20b75c7e5d886b8e054936f8b787249acbd42aaf |
| FC-402 | `Cargo.toml` | Existing: inspect and reconcile | e18af7884027933ae32f74721af173324037c3f8 |
| FC-403 | `benches/accumulation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-404 | `benches/allocation.rs` | Absent: proposed creation, subject to qualification | — |
| FC-405 | `benches/encoding.rs` | Absent: proposed creation, subject to qualification | — |
| FC-406 | `benches/hashing.rs` | Absent: proposed creation, subject to qualification | — |
| FC-407 | `benches/identifiers.rs` | Absent: proposed creation, subject to qualification | — |
| FC-408 | `benches/monetary.rs` | Absent: proposed creation, subject to qualification | — |
| FC-409 | `benches/numerical.rs` | Absent: proposed creation, subject to qualification | — |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | Absent: proposed creation, subject to qualification | — |
| FC-411 | `examples/exact_money.rs` | Absent: proposed creation, subject to qualification | — |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Absent: proposed creation, subject to qualification | — |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | Absent: proposed creation, subject to qualification | — |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | Absent: proposed creation, subject to qualification | — |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | Absent: proposed creation, subject to qualification | — |
| FC-416 | `test_vectors/arithmetic/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-417 | `test_vectors/compatibility/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-418 | `test_vectors/cryptographic/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-419 | `test_vectors/manifest.json` | Absent: proposed creation, subject to qualification | — |
| FC-420 | `test_vectors/monetary/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-421 | `test_vectors/temporal/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-422 | `tests/allocation/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-423 | `tests/arithmetic/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-424 | `tests/compatibility/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-425 | `tests/concurrency/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-426 | `tests/conformance.rs` | Absent: proposed creation, subject to qualification | — |
| FC-427 | `tests/conformance/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-428 | `tests/cross_component.rs` | Absent: proposed creation, subject to qualification | — |
| FC-429 | `tests/cryptography/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-430 | `tests/determinism/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-431 | `tests/encoding/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-432 | `tests/identifiers/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-433 | `tests/monetary/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-434 | `tests/precision/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-435 | `tests/properties/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-436 | `tests/resource_limits/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-437 | `tests/secret.rs` | Existing: inspect and reconcile | fe46cd7d5f4b073683826a7a809c7a98eaf5602a |
| FC-438 | `tests/specialists.rs` | Absent: proposed creation, subject to qualification | — |
| FC-439 | `tests/temporal/cases.rs` | Absent: proposed creation, subject to qualification | — |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Absent: proposed creation, subject to qualification | — |
| FC-441 | `test_vectors/currency/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-442 | `tests/currency/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Absent: proposed creation, subject to qualification | — |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-445 | `tests/financial_instruments/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | Absent: proposed creation, subject to qualification | — |
| FC-447 | `test_vectors/units/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-448 | `tests/units/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | Absent: proposed creation, subject to qualification | — |
| FC-450 | `test_vectors/commodities/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-451 | `tests/commodities/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Absent: proposed creation, subject to qualification | — |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-454 | `tests/jurisdiction/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Absent: proposed creation, subject to qualification | — |
| FC-456 | `test_vectors/calendar/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-457 | `tests/calendar/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | Absent: proposed creation, subject to qualification | — |
| FC-459 | `test_vectors/classification/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-460 | `tests/classification/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | Absent: proposed creation, subject to qualification | — |
| FC-462 | `test_vectors/standards/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-463 | `tests/standards/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | Absent: proposed creation, subject to qualification | — |
| FC-465 | `test_vectors/market_data/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-466 | `tests/market_data/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | Absent: proposed creation, subject to qualification | — |
| FC-468 | `test_vectors/valuation/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-469 | `tests/valuation/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | Absent: proposed creation, subject to qualification | — |
| FC-471 | `test_vectors/financial_math/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-472 | `tests/financial_math/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Absent: proposed creation, subject to qualification | — |
| FC-474 | `test_vectors/actuarial/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-475 | `tests/actuarial/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Absent: proposed creation, subject to qualification | — |
| FC-477 | `test_vectors/economic_events/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-478 | `tests/economic_events/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | Absent: proposed creation, subject to qualification | — |
| FC-480 | `test_vectors/contracts/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-481 | `tests/contracts/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | Absent: proposed creation, subject to qualification | — |
| FC-483 | `test_vectors/statistics/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-484 | `tests/statistics/contracts.rs` | Absent: proposed creation, subject to qualification | — |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | Absent: proposed creation, subject to qualification | — |
| FC-486 | `test_vectors/internationalisation/vectors.json` | Absent: proposed creation, subject to qualification | — |
| FC-487 | `tests/internationalisation/contracts.rs` | Absent: proposed creation, subject to qualification | — |

## Existing specialist documents outside canonical register

| Path | Blob | Action |
|---|---|---|
| `actuarial/ACTUARIAL-DESIGN.md` | 123943ac36d3c75931b5ebe23c74d00effa22137 | Preserve; compare contents before any merge |
| `calendar/CALENDAR-DESIGN.md` | 94e7f702d5e14c2a68409efc01699015f4f31e11 | Preserve; compare contents before any merge |
| `classification/CLASSIFICATION-DESIGN.md` | b56c73111d55faf0e16dea4d5e64b85ee1e7723e | Preserve; compare contents before any merge |
| `commodities/COMMODITIES-DESIGN.md` | bac9922ef3e7a2ba951c4ace305a9728e8c6d32f | Preserve; compare contents before any merge |
| `contracts/CONTRACTS-DESIGN.md` | 295e61934bf3f6b7f895f89fda4acac56a06d970 | Preserve; compare contents before any merge |
| `currency/CURRENCY-DESIGN.md` | 5182f7e3b4c568b4928582775f023bce7c8ae712 | Preserve; compare contents before any merge |
| `economic_events/ECONOMIC-EVENTS-DESIGN.md` | 20cd9052b778ea455d540bd00769872ce47399e0 | Preserve; compare contents before any merge |
| `financial_instruments/FINANCIAL-INSTRUMENTS.md` | e72ed406ace20b4fbe4012841a8c694b2fe944f4 | Preserve; compare contents before any merge |
| `financial_math/FINANCIAL-MATH-DESIGN.md` | aaf25aab10e376d01c374a42d373fae98a836e86 | Preserve; compare contents before any merge |
| `internationalisation/INTERNATIONALISATION-DESIGN.md` | 027a0a043adc0c03874e80f8c0e63d54b5bc2bbc | Preserve; compare contents before any merge |
| `jurisdiction/JURISDICTION-DESIGN.md` | 0d6c56d878649ac717061b1866a3c49567cf1ccf | Preserve; compare contents before any merge |
| `market_data/MARKET-DATA-DESIGN.md` | bae53cddb130fea9e866167b79fc828ba6ac73ac | Preserve; compare contents before any merge |
| `standards/STANDARDS-DESIGN.md` | 15f8923e25d4163a8f2c3c89e8f33e550484bbed | Preserve; compare contents before any merge |
| `statistics/STATISTICS-DESIGN.md` | d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3 | Preserve; compare contents before any merge |
| `units/UNITS-DESIGN.md` | 9d90742eb0d3b764136a062c43311490ec6462e2 | Preserve; compare contents before any merge |
| `valuation/VALUATION-DESIGN.md` | 3b1e0352940bf0e44552fb998ffdd1cf564eca36 | Preserve; compare contents before any merge |

## Conditional extensions

All 15 candidate files under src/numeric/{differentiation,linear_algebra,optimisation}/ are absent from the complete tree. No candidate admitted.

## Entry requirements

Inspect existing specialist document contents and source bodies before edits. Preserve existing Money identity and compatibility exports. Existing test secret.rs must be retained until security migration is qualified. Inspect workspace manifest and lockfile; execute locked Cargo metadata and baseline tests before implementation. Tree absence is not evidence of missing functionality elsewhere in the workspace. No Rust tests executed.
