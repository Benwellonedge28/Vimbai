# Consolidated Common directory and file architecture — Batch 99

## Evidence
Canonical register and public interface register match all 487 unique ID/path pairs. Fresh pinned root source a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 73ad8040a697df04af553b24bb660f5b624d1a4a, opening 650 characters: twelve legacy modules and Money, MoneyError, service_id exports. Only these thirteen root source paths are confirmed by this batch (root plus declarations; child contents not rechecked). Target paths are logical root-relative paths, not approved package locations.

## Inventory
- `COMMON-DESIGN.md`: 1
- `Cargo.toml`: 1
- `benches`: 7
- `conformance`: 1
- `examples`: 1
- `specifications`: 20
- `src`: 400
- `test_vectors`: 22
- `tests`: 34

## Source directory groups
- `src/accumulation/`: 7
- `src/actuarial/`: 17
- `src/calendar/`: 14
- `src/classification/`: 15
- `src/commodities/`: 15
- `src/compatibility/`: 8
- `src/contracts/`: 12
- `src/cryptography/`: 9
- `src/currency/`: 11
- `src/economic_events/`: 15
- `src/encoding/`: 13
- `src/errors/`: 8
- `src/financial_instruments/`: 14
- `src/financial_math/`: 17
- `src/foundation/`: 5
- `src/internationalisation/`: 15
- `src/jurisdiction/`: 15
- `src/market_data/`: 18
- `src/monetary/`: 24
- `src/numeric/`: 30
- `src/primitives/`: 22
- `src/standards/`: 15
- `src/statistics/`: 20
- `src/temporal/`: 11
- `src/units/`: 11
- `src/validation/`: 6
- `src/valuation/`: 20

## Module assembly gaps
A directory without a registered mod.rs or sibling .rs is a candidate assembly gap, not proof of missing source: explicit path attributes or package allocation may change the result. No new FC IDs admitted.

## Complete canonical inventory
| Contract | Logical path | Classification |
|---|---|---|
| FC-401 | `COMMON-DESIGN.md` | design or manifest |
| FC-402 | `Cargo.toml` | design or manifest |
| FC-403 | `benches/accumulation.rs` | verification candidate |
| FC-404 | `benches/allocation.rs` | verification candidate |
| FC-405 | `benches/encoding.rs` | verification candidate |
| FC-406 | `benches/hashing.rs` | verification candidate |
| FC-407 | `benches/identifiers.rs` | verification candidate |
| FC-408 | `benches/monetary.rs` | verification candidate |
| FC-409 | `benches/numerical.rs` | verification candidate |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | verification candidate |
| FC-411 | `examples/exact_money.rs` | verification candidate |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | design or manifest |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | design or manifest |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | design or manifest |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | design or manifest |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | design or manifest |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | design or manifest |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | design or manifest |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | design or manifest |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | design or manifest |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | design or manifest |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | design or manifest |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | design or manifest |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | design or manifest |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | design or manifest |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | design or manifest |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | design or manifest |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | design or manifest |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | design or manifest |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | design or manifest |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | design or manifest |
| FC-070 | `src/accumulation/incremental.rs` | target source |
| FC-071 | `src/accumulation/keyed.rs` | target source |
| FC-072 | `src/accumulation/merge.rs` | target source |
| FC-111 | `src/accumulation/mod.rs` | target source |
| FC-073 | `src/accumulation/ordered.rs` | target source |
| FC-074 | `src/accumulation/signed_movement.rs` | target source |
| FC-069 | `src/accumulation/sum.rs` | target source |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | target source |
| FC-347 | `src/actuarial/annuities/mod.rs` | target source |
| FC-348 | `src/actuarial/assumptions/editions.rs` | target source |
| FC-349 | `src/actuarial/assumptions/mod.rs` | target source |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | target source |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | target source |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | target source |
| FC-353 | `src/actuarial/experience/mod.rs` | target source |
| FC-354 | `src/actuarial/life_tables/mod.rs` | target source |
| FC-355 | `src/actuarial/life_tables/validation.rs` | target source |
| FC-356 | `src/actuarial/mod.rs` | target source |
| FC-357 | `src/actuarial/models/mod.rs` | target source |
| FC-358 | `src/actuarial/models/projection.rs` | target source |
| FC-359 | `src/actuarial/results/assurance.rs` | target source |
| FC-360 | `src/actuarial/results/mod.rs` | target source |
| FC-361 | `src/actuarial/survival/mod.rs` | target source |
| FC-362 | `src/actuarial/survival/transitions.rs` | target source |
| FC-179 | `src/calendar/business/adjustment.rs` | target source |
| FC-180 | `src/calendar/business/editions.rs` | target source |
| FC-181 | `src/calendar/business/mod.rs` | target source |
| FC-182 | `src/calendar/civil/mod.rs` | target source |
| FC-183 | `src/calendar/civil/validation.rs` | target source |
| FC-184 | `src/calendar/compatibility/legacy.rs` | target source |
| FC-185 | `src/calendar/compatibility/mod.rs` | target source |
| FC-186 | `src/calendar/day_count/conventions.rs` | target source |
| FC-187 | `src/calendar/day_count/mod.rs` | target source |
| FC-188 | `src/calendar/intervals/boundaries.rs` | target source |
| FC-189 | `src/calendar/intervals/mod.rs` | target source |
| FC-190 | `src/calendar/mod.rs` | target source |
| FC-191 | `src/calendar/temporal/mod.rs` | target source |
| FC-192 | `src/calendar/temporal/zones.rs` | target source |
| FC-208 | `src/classification/codes/mod.rs` | target source |
| FC-209 | `src/classification/codes/validation.rs` | target source |
| FC-210 | `src/classification/concepts/hierarchy.rs` | target source |
| FC-211 | `src/classification/concepts/mod.rs` | target source |
| FC-212 | `src/classification/extensions/mod.rs` | target source |
| FC-213 | `src/classification/extensions/namespaces.rs` | target source |
| FC-214 | `src/classification/history/mod.rs` | target source |
| FC-215 | `src/classification/history/retirement.rs` | target source |
| FC-216 | `src/classification/labels/localisation.rs` | target source |
| FC-217 | `src/classification/labels/mod.rs` | target source |
| FC-218 | `src/classification/mappings/crosswalk.rs` | target source |
| FC-219 | `src/classification/mappings/mod.rs` | target source |
| FC-220 | `src/classification/mod.rs` | target source |
| FC-221 | `src/classification/schemes/identity.rs` | target source |
| FC-222 | `src/classification/schemes/mod.rs` | target source |
| FC-144 | `src/clock.rs` | legacy root declaration |
| FC-253 | `src/commodities/delivery/mod.rs` | target source |
| FC-254 | `src/commodities/delivery/reference.rs` | target source |
| FC-255 | `src/commodities/grades/mod.rs` | target source |
| FC-256 | `src/commodities/grades/specifications.rs` | target source |
| FC-257 | `src/commodities/history/mapping.rs` | target source |
| FC-258 | `src/commodities/history/mod.rs` | target source |
| FC-259 | `src/commodities/identity/mod.rs` | target source |
| FC-260 | `src/commodities/identity/registry.rs` | target source |
| FC-261 | `src/commodities/mod.rs` | target source |
| FC-262 | `src/commodities/pricing/mod.rs` | target source |
| FC-263 | `src/commodities/pricing/reference.rs` | target source |
| FC-264 | `src/commodities/quality/evidence.rs` | target source |
| FC-265 | `src/commodities/quality/mod.rs` | target source |
| FC-266 | `src/commodities/quantity/basis.rs` | target source |
| FC-267 | `src/commodities/quantity/mod.rs` | target source |
| FC-104 | `src/compatibility/deprecated_exports.rs` | target source |
| FC-105 | `src/compatibility/legacy_decimal.rs` | target source |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | target source |
| FC-107 | `src/compatibility/legacy_identifier.rs` | target source |
| FC-108 | `src/compatibility/legacy_payload.rs` | target source |
| FC-109 | `src/compatibility/legacy_rounding.rs` | target source |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | target source |
| FC-112 | `src/compatibility/mod.rs` | target source |
| FC-268 | `src/contracts/amendments/lineage.rs` | target source |
| FC-269 | `src/contracts/amendments/mod.rs` | target source |
| FC-270 | `src/contracts/evidence/mod.rs` | target source |
| FC-271 | `src/contracts/evidence/validation.rs` | target source |
| FC-272 | `src/contracts/identity/mod.rs` | target source |
| FC-273 | `src/contracts/identity/revisions.rs` | target source |
| FC-274 | `src/contracts/mod.rs` | target source |
| FC-275 | `src/contracts/terms/consideration.rs` | target source |
| FC-276 | `src/contracts/terms/contingencies.rs` | target source |
| FC-277 | `src/contracts/terms/mod.rs` | target source |
| FC-278 | `src/contracts/terms/rights.rs` | target source |
| FC-279 | `src/contracts/terms/schedules.rs` | target source |
| FC-084 | `src/cryptography/digest/algorithm.rs` | target source |
| FC-113 | `src/cryptography/digest/mod.rs` | target source |
| FC-085 | `src/cryptography/digest/representation.rs` | target source |
| FC-086 | `src/cryptography/digest/validation.rs` | target source |
| FC-114 | `src/cryptography/hashing/mod.rs` | target source |
| FC-087 | `src/cryptography/hashing/sha256.rs` | target source |
| FC-088 | `src/cryptography/hashing/streaming.rs` | target source |
| FC-089 | `src/cryptography/hashing/verification.rs` | target source |
| FC-115 | `src/cryptography/mod.rs` | target source |
| FC-145 | `src/currencies.rs` | legacy root declaration |
| FC-157 | `src/currency/compatibility/legacy.rs` | target source |
| FC-158 | `src/currency/compatibility/mod.rs` | target source |
| FC-159 | `src/currency/conversion/mod.rs` | target source |
| FC-160 | `src/currency/conversion/rates.rs` | target source |
| FC-161 | `src/currency/conversion/redenomination.rs` | target source |
| FC-162 | `src/currency/conversion/rounding.rs` | target source |
| FC-163 | `src/currency/denomination/mod.rs` | target source |
| FC-164 | `src/currency/denomination/subdivision.rs` | target source |
| FC-165 | `src/currency/identity/mod.rs` | target source |
| FC-166 | `src/currency/identity/registry.rs` | target source |
| FC-167 | `src/currency/mod.rs` | target source |
| FC-147 | `src/dates.rs` | legacy root declaration |
| FC-148 | `src/document_money.rs` | legacy root declaration |
| FC-294 | `src/economic_events/effects/mod.rs` | target source |
| FC-295 | `src/economic_events/effects/references.rs` | target source |
| FC-296 | `src/economic_events/evidence/mod.rs` | target source |
| FC-297 | `src/economic_events/evidence/provenance.rs` | target source |
| FC-298 | `src/economic_events/facts/mod.rs` | target source |
| FC-299 | `src/economic_events/facts/resources.rs` | target source |
| FC-300 | `src/economic_events/identity/mod.rs` | target source |
| FC-301 | `src/economic_events/identity/occurrence.rs` | target source |
| FC-302 | `src/economic_events/mod.rs` | target source |
| FC-303 | `src/economic_events/relationships/causality.rs` | target source |
| FC-304 | `src/economic_events/relationships/mod.rs` | target source |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | target source |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | target source |
| FC-307 | `src/economic_events/temporal/mod.rs` | target source |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | target source |
| FC-090 | `src/encoding/binary/base64.rs` | target source |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | target source |
| FC-116 | `src/encoding/binary/mod.rs` | target source |
| FC-092 | `src/encoding/canonical/decimal.rs` | target source |
| FC-093 | `src/encoding/canonical/integer.rs` | target source |
| FC-117 | `src/encoding/canonical/mod.rs` | target source |
| FC-094 | `src/encoding/canonical/ordering.rs` | target source |
| FC-095 | `src/encoding/canonical/text.rs` | target source |
| FC-118 | `src/encoding/mod.rs` | target source |
| FC-096 | `src/encoding/structured/extraction.rs` | target source |
| FC-119 | `src/encoding/structured/mod.rs` | target source |
| FC-097 | `src/encoding/structured/presence.rs` | target source |
| FC-098 | `src/encoding/structured/validation.rs` | target source |
| FC-046 | `src/errors/arithmetic.rs` | target source |
| FC-047 | `src/errors/compatibility.rs` | target source |
| FC-048 | `src/errors/conversion.rs` | target source |
| FC-120 | `src/errors/mod.rs` | target source |
| FC-049 | `src/errors/representation.rs` | target source |
| FC-050 | `src/errors/resource.rs` | target source |
| FC-051 | `src/errors/temporal.rs` | target source |
| FC-052 | `src/errors/validation.rs` | target source |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | target source |
| FC-281 | `src/financial_instruments/classification/mod.rs` | target source |
| FC-282 | `src/financial_instruments/history/mod.rs` | target source |
| FC-283 | `src/financial_instruments/history/revisions.rs` | target source |
| FC-284 | `src/financial_instruments/identity/mod.rs` | target source |
| FC-285 | `src/financial_instruments/identity/registry.rs` | target source |
| FC-286 | `src/financial_instruments/mod.rs` | target source |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | target source |
| FC-288 | `src/financial_instruments/terms/collective.rs` | target source |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | target source |
| FC-290 | `src/financial_instruments/terms/debt.rs` | target source |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | target source |
| FC-292 | `src/financial_instruments/terms/equity.rs` | target source |
| FC-293 | `src/financial_instruments/terms/mod.rs` | target source |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | target source |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | target source |
| FC-311 | `src/financial_math/curves/interpolation.rs` | target source |
| FC-312 | `src/financial_math/curves/mod.rs` | target source |
| FC-313 | `src/financial_math/mod.rs` | target source |
| FC-314 | `src/financial_math/rates/conventions.rs` | target source |
| FC-315 | `src/financial_math/rates/mod.rs` | target source |
| FC-316 | `src/financial_math/results/mod.rs` | target source |
| FC-317 | `src/financial_math/results/quantisation.rs` | target source |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | target source |
| FC-319 | `src/financial_math/schedules/mod.rs` | target source |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | target source |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | target source |
| FC-322 | `src/financial_math/solvers/irr.rs` | target source |
| FC-323 | `src/financial_math/solvers/mod.rs` | target source |
| FC-324 | `src/financial_math/time_value/discounting.rs` | target source |
| FC-325 | `src/financial_math/time_value/mod.rs` | target source |
| FC-045 | `src/foundation/capabilities.rs` | target source |
| FC-044 | `src/foundation/invariants.rs` | target source |
| FC-121 | `src/foundation/mod.rs` | target source |
| FC-043 | `src/foundation/semantics.rs` | target source |
| FC-042 | `src/foundation/types.rs` | target source |
| FC-149 | `src/fx.rs` | legacy root declaration |
| FC-150 | `src/hash.rs` | legacy root declaration |
| FC-151 | `src/ids.rs` | legacy root declaration |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | target source |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | target source |
| FC-240 | `src/internationalisation/currency/mod.rs` | target source |
| FC-241 | `src/internationalisation/currency/presentation.rs` | target source |
| FC-242 | `src/internationalisation/dates/mod.rs` | target source |
| FC-243 | `src/internationalisation/dates/presentation.rs` | target source |
| FC-244 | `src/internationalisation/locale/identity.rs` | target source |
| FC-245 | `src/internationalisation/locale/mod.rs` | target source |
| FC-246 | `src/internationalisation/mod.rs` | target source |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | target source |
| FC-248 | `src/internationalisation/numbers/mod.rs` | target source |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | target source |
| FC-250 | `src/internationalisation/text/direction.rs` | target source |
| FC-251 | `src/internationalisation/text/messages.rs` | target source |
| FC-252 | `src/internationalisation/text/mod.rs` | target source |
| FC-146 | `src/iso_currencies.rs` | legacy root declaration |
| FC-193 | `src/jurisdiction/applicability/context.rs` | target source |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | target source |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | target source |
| FC-196 | `src/jurisdiction/authority/mod.rs` | target source |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | target source |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | target source |
| FC-199 | `src/jurisdiction/identity/authority.rs` | target source |
| FC-200 | `src/jurisdiction/identity/mod.rs` | target source |
| FC-201 | `src/jurisdiction/mod.rs` | target source |
| FC-202 | `src/jurisdiction/registry/mod.rs` | target source |
| FC-203 | `src/jurisdiction/registry/validation.rs` | target source |
| FC-204 | `src/jurisdiction/territory/mod.rs` | target source |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | target source |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | target source |
| FC-207 | `src/jurisdiction/validity/mod.rs` | target source |
| FC-152 | `src/ledger.rs` | legacy root declaration |
| FC-156 | `src/lib.rs` | legacy root declaration |
| FC-363 | `src/market_data/curves/mod.rs` | target source |
| FC-364 | `src/market_data/curves/observations.rs` | target source |
| FC-365 | `src/market_data/datasets/mod.rs` | target source |
| FC-366 | `src/market_data/datasets/portability.rs` | target source |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | target source |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | target source |
| FC-369 | `src/market_data/mod.rs` | target source |
| FC-370 | `src/market_data/observations/identity.rs` | target source |
| FC-371 | `src/market_data/observations/mod.rs` | target source |
| FC-372 | `src/market_data/observations/time.rs` | target source |
| FC-373 | `src/market_data/quality/eligibility.rs` | target source |
| FC-374 | `src/market_data/quality/mod.rs` | target source |
| FC-375 | `src/market_data/quotes/mod.rs` | target source |
| FC-376 | `src/market_data/quotes/normalisation.rs` | target source |
| FC-377 | `src/market_data/selection/evidence.rs` | target source |
| FC-378 | `src/market_data/selection/mod.rs` | target source |
| FC-379 | `src/market_data/series/mod.rs` | target source |
| FC-380 | `src/market_data/series/revisions.rs` | target source |
| FC-122 | `src/monetary/allocation/mod.rs` | target source |
| FC-035 | `src/monetary/allocation/proportional.rs` | target source |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | target source |
| FC-037 | `src/monetary/allocation/remainder.rs` | target source |
| FC-036 | `src/monetary/allocation/weighted.rs` | target source |
| FC-027 | `src/monetary/arithmetic/addition.rs` | target source |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | target source |
| FC-031 | `src/monetary/arithmetic/division.rs` | target source |
| FC-123 | `src/monetary/arithmetic/mod.rs` | target source |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | target source |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | target source |
| FC-032 | `src/monetary/conversion/exact.rs` | target source |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | target source |
| FC-124 | `src/monetary/conversion/mod.rs` | target source |
| FC-034 | `src/monetary/conversion/quantized.rs` | target source |
| FC-125 | `src/monetary/mod.rs` | target source |
| FC-024 | `src/monetary/representation/amount.rs` | target source |
| FC-025 | `src/monetary/representation/currency_amount.rs` | target source |
| FC-126 | `src/monetary/representation/mod.rs` | target source |
| FC-026 | `src/monetary/representation/signed_amount.rs` | target source |
| FC-039 | `src/monetary/validation/amount.rs` | target source |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | target source |
| FC-127 | `src/monetary/validation/mod.rs` | target source |
| FC-041 | `src/monetary/validation/scale.rs` | target source |
| FC-153 | `src/money.rs` | legacy root declaration |
| FC-154 | `src/normal.rs` | legacy root declaration |
| FC-155 | `src/numbers.rs` | legacy root declaration |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | target source |
| FC-019 | `src/numeric/approximation/finite.rs` | target source |
| FC-021 | `src/numeric/approximation/interpolation.rs` | target source |
| FC-128 | `src/numeric/approximation/mod.rs` | target source |
| FC-022 | `src/numeric/approximation/solvers.rs` | target source |
| FC-020 | `src/numeric/approximation/tolerance.rs` | target source |
| FC-023 | `src/numeric/approximation/transcendental.rs` | target source |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | target source |
| FC-005 | `src/numeric/decimal/canonical.rs` | target source |
| FC-003 | `src/numeric/decimal/comparison.rs` | target source |
| FC-129 | `src/numeric/decimal/mod.rs` | target source |
| FC-002 | `src/numeric/decimal/parsing.rs` | target source |
| FC-001 | `src/numeric/decimal/representation.rs` | target source |
| FC-130 | `src/numeric/fractions/mod.rs` | target source |
| FC-010 | `src/numeric/fractions/percentage.rs` | target source |
| FC-009 | `src/numeric/fractions/ratio.rs` | target source |
| FC-008 | `src/numeric/fractions/rational.rs` | target source |
| FC-006 | `src/numeric/integer/checked.rs` | target source |
| FC-007 | `src/numeric/integer/conversion.rs` | target source |
| FC-131 | `src/numeric/integer/mod.rs` | target source |
| FC-132 | `src/numeric/mod.rs` | target source |
| FC-011 | `src/numeric/precision/context.rs` | target source |
| FC-012 | `src/numeric/precision/exactness.rs` | target source |
| FC-133 | `src/numeric/precision/mod.rs` | target source |
| FC-013 | `src/numeric/precision/representability.rs` | target source |
| FC-014 | `src/numeric/precision/scale.rs` | target source |
| FC-134 | `src/numeric/rounding/mod.rs` | target source |
| FC-015 | `src/numeric/rounding/modes.rs` | target source |
| FC-016 | `src/numeric/rounding/quantization.rs` | target source |
| FC-017 | `src/numeric/rounding/residual.rs` | target source |
| FC-057 | `src/primitives/identifiers/generation.rs` | target source |
| FC-135 | `src/primitives/identifiers/mod.rs` | target source |
| FC-054 | `src/primitives/identifiers/namespace.rs` | target source |
| FC-055 | `src/primitives/identifiers/parsing.rs` | target source |
| FC-053 | `src/primitives/identifiers/representation.rs` | target source |
| FC-056 | `src/primitives/identifiers/validation.rs` | target source |
| FC-136 | `src/primitives/mod.rs` | target source |
| FC-064 | `src/primitives/ranges/bounds.rs` | target source |
| FC-065 | `src/primitives/ranges/intervals.rs` | target source |
| FC-137 | `src/primitives/ranges/mod.rs` | target source |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | target source |
| FC-138 | `src/primitives/sequences/mod.rs` | target source |
| FC-062 | `src/primitives/sequences/progression.rs` | target source |
| FC-061 | `src/primitives/sequences/representation.rs` | target source |
| FC-066 | `src/primitives/values/comparison.rs` | target source |
| FC-139 | `src/primitives/values/mod.rs` | target source |
| FC-067 | `src/primitives/values/presence.rs` | target source |
| FC-068 | `src/primitives/values/typed_value.rs` | target source |
| FC-059 | `src/primitives/versions/comparison.rs` | target source |
| FC-140 | `src/primitives/versions/mod.rs` | target source |
| FC-060 | `src/primitives/versions/progression.rs` | target source |
| FC-058 | `src/primitives/versions/representation.rs` | target source |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | target source |
| FC-224 | `src/standards/adoption/mod.rs` | target source |
| FC-225 | `src/standards/editions/mod.rs` | target source |
| FC-226 | `src/standards/editions/validity.rs` | target source |
| FC-227 | `src/standards/identity/issuers.rs` | target source |
| FC-228 | `src/standards/identity/mod.rs` | target source |
| FC-229 | `src/standards/mod.rs` | target source |
| FC-230 | `src/standards/policy/evidence.rs` | target source |
| FC-231 | `src/standards/policy/mod.rs` | target source |
| FC-232 | `src/standards/provisions/mod.rs` | target source |
| FC-233 | `src/standards/provisions/references.rs` | target source |
| FC-234 | `src/standards/registry/mod.rs` | target source |
| FC-235 | `src/standards/registry/validation.rs` | target source |
| FC-236 | `src/standards/relationships/mod.rs` | target source |
| FC-237 | `src/standards/relationships/supersession.rs` | target source |
| FC-326 | `src/statistics/aggregation/mod.rs` | target source |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | target source |
| FC-328 | `src/statistics/descriptive/mod.rs` | target source |
| FC-329 | `src/statistics/descriptive/moments.rs` | target source |
| FC-330 | `src/statistics/distributions/continuous.rs` | target source |
| FC-331 | `src/statistics/distributions/discrete.rs` | target source |
| FC-332 | `src/statistics/distributions/mod.rs` | target source |
| FC-333 | `src/statistics/estimation/mod.rs` | target source |
| FC-334 | `src/statistics/estimation/regression.rs` | target source |
| FC-335 | `src/statistics/forecasting/mod.rs` | target source |
| FC-336 | `src/statistics/forecasting/time_series.rs` | target source |
| FC-337 | `src/statistics/mod.rs` | target source |
| FC-338 | `src/statistics/probability/mod.rs` | target source |
| FC-339 | `src/statistics/probability/weights.rs` | target source |
| FC-340 | `src/statistics/ranking/mod.rs` | target source |
| FC-341 | `src/statistics/ranking/quantiles.rs` | target source |
| FC-342 | `src/statistics/sampling/mod.rs` | target source |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | target source |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | target source |
| FC-345 | `src/statistics/uncertainty/mod.rs` | target source |
| FC-075 | `src/temporal/civil_date.rs` | target source |
| FC-081 | `src/temporal/clocks/contract.rs` | target source |
| FC-141 | `src/temporal/clocks/mod.rs` | target source |
| FC-082 | `src/temporal/clocks/supplied.rs` | target source |
| FC-083 | `src/temporal/clocks/system.rs` | target source |
| FC-077 | `src/temporal/duration.rs` | target source |
| FC-076 | `src/temporal/instant.rs` | target source |
| FC-079 | `src/temporal/interval.rs` | target source |
| FC-142 | `src/temporal/mod.rs` | target source |
| FC-078 | `src/temporal/offset.rs` | target source |
| FC-080 | `src/temporal/parsing.rs` | target source |
| FC-168 | `src/units/conversion/affine.rs` | target source |
| FC-169 | `src/units/conversion/contextual.rs` | target source |
| FC-170 | `src/units/conversion/linear.rs` | target source |
| FC-171 | `src/units/conversion/mod.rs` | target source |
| FC-172 | `src/units/dimensions/algebra.rs` | target source |
| FC-173 | `src/units/dimensions/mod.rs` | target source |
| FC-174 | `src/units/identity/mod.rs` | target source |
| FC-175 | `src/units/identity/registry.rs` | target source |
| FC-176 | `src/units/mod.rs` | target source |
| FC-177 | `src/units/quantities/allocation.rs` | target source |
| FC-178 | `src/units/quantities/mod.rs` | target source |
| FC-143 | `src/validation/mod.rs` | target source |
| FC-099 | `src/validation/numeric.rs` | target source |
| FC-100 | `src/validation/presence.rs` | target source |
| FC-101 | `src/validation/range.rs` | target source |
| FC-102 | `src/validation/resource_budget.rs` | target source |
| FC-103 | `src/validation/text.rs` | target source |
| FC-381 | `src/valuation/approaches/cost.rs` | target source |
| FC-382 | `src/valuation/approaches/income.rs` | target source |
| FC-383 | `src/valuation/approaches/market.rs` | target source |
| FC-384 | `src/valuation/approaches/mod.rs` | target source |
| FC-385 | `src/valuation/history/mod.rs` | target source |
| FC-386 | `src/valuation/history/reproduction.rs` | target source |
| FC-387 | `src/valuation/inputs/evidence.rs` | target source |
| FC-388 | `src/valuation/inputs/mod.rs` | target source |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | target source |
| FC-390 | `src/valuation/measurement/mod.rs` | target source |
| FC-391 | `src/valuation/measurement/recoverable.rs` | target source |
| FC-392 | `src/valuation/methods/mod.rs` | target source |
| FC-393 | `src/valuation/methods/registry.rs` | target source |
| FC-394 | `src/valuation/mod.rs` | target source |
| FC-395 | `src/valuation/pricing/mod.rs` | target source |
| FC-396 | `src/valuation/pricing/options.rs` | target source |
| FC-397 | `src/valuation/results/mod.rs` | target source |
| FC-398 | `src/valuation/results/quantisation.rs` | target source |
| FC-399 | `src/valuation/uncertainty/mod.rs` | target source |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | target source |
| FC-474 | `test_vectors/actuarial/vectors.json` | verification candidate |
| FC-416 | `test_vectors/arithmetic/vectors.json` | verification candidate |
| FC-456 | `test_vectors/calendar/vectors.json` | verification candidate |
| FC-459 | `test_vectors/classification/vectors.json` | verification candidate |
| FC-450 | `test_vectors/commodities/vectors.json` | verification candidate |
| FC-417 | `test_vectors/compatibility/vectors.json` | verification candidate |
| FC-480 | `test_vectors/contracts/vectors.json` | verification candidate |
| FC-418 | `test_vectors/cryptographic/vectors.json` | verification candidate |
| FC-441 | `test_vectors/currency/vectors.json` | verification candidate |
| FC-477 | `test_vectors/economic_events/vectors.json` | verification candidate |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | verification candidate |
| FC-471 | `test_vectors/financial_math/vectors.json` | verification candidate |
| FC-486 | `test_vectors/internationalisation/vectors.json` | verification candidate |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | verification candidate |
| FC-419 | `test_vectors/manifest.json` | verification candidate |
| FC-465 | `test_vectors/market_data/vectors.json` | verification candidate |
| FC-420 | `test_vectors/monetary/vectors.json` | verification candidate |
| FC-462 | `test_vectors/standards/vectors.json` | verification candidate |
| FC-483 | `test_vectors/statistics/vectors.json` | verification candidate |
| FC-421 | `test_vectors/temporal/vectors.json` | verification candidate |
| FC-447 | `test_vectors/units/vectors.json` | verification candidate |
| FC-468 | `test_vectors/valuation/vectors.json` | verification candidate |
| FC-475 | `tests/actuarial/contracts.rs` | verification candidate |
| FC-422 | `tests/allocation/cases.rs` | verification candidate |
| FC-423 | `tests/arithmetic/cases.rs` | verification candidate |
| FC-457 | `tests/calendar/contracts.rs` | verification candidate |
| FC-460 | `tests/classification/contracts.rs` | verification candidate |
| FC-451 | `tests/commodities/contracts.rs` | verification candidate |
| FC-424 | `tests/compatibility/cases.rs` | verification candidate |
| FC-425 | `tests/concurrency/cases.rs` | verification candidate |
| FC-426 | `tests/conformance.rs` | verification candidate |
| FC-427 | `tests/conformance/cases.rs` | verification candidate |
| FC-481 | `tests/contracts/contracts.rs` | verification candidate |
| FC-428 | `tests/cross_component.rs` | verification candidate |
| FC-429 | `tests/cryptography/cases.rs` | verification candidate |
| FC-442 | `tests/currency/contracts.rs` | verification candidate |
| FC-430 | `tests/determinism/cases.rs` | verification candidate |
| FC-478 | `tests/economic_events/contracts.rs` | verification candidate |
| FC-431 | `tests/encoding/cases.rs` | verification candidate |
| FC-445 | `tests/financial_instruments/contracts.rs` | verification candidate |
| FC-472 | `tests/financial_math/contracts.rs` | verification candidate |
| FC-432 | `tests/identifiers/cases.rs` | verification candidate |
| FC-487 | `tests/internationalisation/contracts.rs` | verification candidate |
| FC-454 | `tests/jurisdiction/contracts.rs` | verification candidate |
| FC-466 | `tests/market_data/contracts.rs` | verification candidate |
| FC-433 | `tests/monetary/cases.rs` | verification candidate |
| FC-434 | `tests/precision/cases.rs` | verification candidate |
| FC-435 | `tests/properties/cases.rs` | verification candidate |
| FC-436 | `tests/resource_limits/cases.rs` | verification candidate |
| FC-437 | `tests/secret.rs` | verification candidate |
| FC-438 | `tests/specialists.rs` | verification candidate |
| FC-463 | `tests/standards/contracts.rs` | verification candidate |
| FC-484 | `tests/statistics/contracts.rs` | verification candidate |
| FC-439 | `tests/temporal/cases.rs` | verification candidate |
| FC-448 | `tests/units/contracts.rs` | verification candidate |
| FC-469 | `tests/valuation/contracts.rs` | verification candidate |

## Admission rules
Preserve all sixteen specialist ownership boundaries and one Money type. Root-relative layout is a logical inventory, not a decision to use independent packages. If packages are extracted, retain stable FC identifiers and record explicit old/new path mappings; never import a facade that reexports the importing package. Qualify every module declaration and public export, compile each supported feature/target, and verify consumers before legacy retirement. No Ledger Core edits, new edges or executable tests. 187 incomplete contracts retain status.
