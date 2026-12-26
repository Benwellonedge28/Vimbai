# Batch 142 — Collective implementation sequencing

Archive-derived topological schedule, not a Rust build graph. Baseline 573 provisional relationships; hypothetical schedule includes 135 additional unadmitted candidates. Wave numbers indicate earliest graph position, not authorisation or calendar estimates. Assembly and verification references must be separately qualified; do not delay writing tests until their graph wave.

## Execution gates

First correct existing Money allocation termination, signed conservation, undefined arithmetic and lossless parsing with regression fixtures. Preserve public identity and historical bytes. Before each wave, bind authoritative types, exact symbols, errors, visibility and budgets; compile and test each provider before dependent integration. Independent nodes may be developed concurrently with isolated branches; merge only after shared contracts agree. No reverse Common dependency into Ledger Core. No production cutover until all relevant gates pass.

## Wave sizes

| Wave | Baseline | Hypothetical |
|---|---:|---:|
| 1 | 144 | 92 |
| 2 | 120 | 32 |
| 3 | 97 | 36 |
| 4 | 60 | 35 |
| 5 | 35 | 35 |
| 6 | 16 | 39 |
| 7 | 9 | 27 |
| 8 | 5 | 20 |
| 9 | 1 | 32 |
| 10 | 0 | 25 |
| 11 | 0 | 12 |
| 12 | 0 | 10 |
| 13 | 0 | 18 |
| 14 | 0 | 17 |
| 15 | 0 | 11 |
| 16 | 0 | 12 |
| 17 | 0 | 4 |
| 18 | 0 | 3 |
| 19 | 0 | 2 |
| 20 | 0 | 4 |
| 21 | 0 | 4 |
| 22 | 0 | 2 |
| 23 | 0 | 1 |
| 24 | 0 | 1 |
| 25 | 0 | 7 |
| 26 | 0 | 4 |
| 27 | 0 | 1 |
| 28 | 0 | 1 |

## Individual schedule

| Contract | Path | Baseline wave | Hypothetical wave | Provisional providers | Additional candidates |
|---|---|---:|---:|---|---|
| FC-006 | `src/numeric/integer/checked.rs` | 1 | 1 |  |  |
| FC-015 | `src/numeric/rounding/modes.rs` | 1 | 1 |  |  |
| FC-042 | `src/foundation/types.rs` | 1 | 3 |  | FC-001 |
| FC-043 | `src/foundation/semantics.rs` | 1 | 3 |  | FC-058 |
| FC-046 | `src/errors/arithmetic.rs` | 1 | 1 |  |  |
| FC-047 | `src/errors/compatibility.rs` | 1 | 1 |  |  |
| FC-048 | `src/errors/conversion.rs` | 1 | 1 |  |  |
| FC-049 | `src/errors/representation.rs` | 1 | 1 |  |  |
| FC-050 | `src/errors/resource.rs` | 1 | 1 |  |  |
| FC-051 | `src/errors/temporal.rs` | 1 | 1 |  |  |
| FC-052 | `src/errors/validation.rs` | 1 | 1 |  |  |
| FC-069 | `src/accumulation/sum.rs` | 1 | 4 |  | FC-004 |
| FC-073 | `src/accumulation/ordered.rs` | 1 | 5 |  | FC-138 |
| FC-077 | `src/temporal/duration.rs` | 1 | 3 |  | FC-001 |
| FC-104 | `src/compatibility/deprecated_exports.rs` | 1 | 1 |  |  |
| FC-144 | `src/clock.rs` | 1 | 7 |  | FC-141 |
| FC-145 | `src/currencies.rs` | 1 | 13 |  | FC-167 |
| FC-146 | `src/iso_currencies.rs` | 1 | 13 |  | FC-167 |
| FC-147 | `src/dates.rs` | 1 | 12 |  | FC-142, FC-190 |
| FC-149 | `src/fx.rs` | 1 | 13 |  | FC-125, FC-167 |
| FC-150 | `src/hash.rs` | 1 | 9 |  | FC-115 |
| FC-151 | `src/ids.rs` | 1 | 5 |  | FC-135 |
| FC-152 | `src/ledger.rs` | 1 | 8 |  | FC-136 |
| FC-154 | `src/normal.rs` | 1 | 8 |  | FC-118, FC-143 |
| FC-156 | `src/lib.rs` | 1 | 1 |  |  |
| FC-162 | `src/currency/conversion/rounding.rs` | 1 | 9 |  | FC-124, FC-134 |
| FC-166 | `src/currency/identity/registry.rs` | 1 | 8 |  | FC-135, FC-142 |
| FC-172 | `src/units/dimensions/algebra.rs` | 1 | 8 |  | FC-131, FC-136 |
| FC-180 | `src/calendar/business/editions.rs` | 1 | 8 |  | FC-135, FC-142 |
| FC-199 | `src/jurisdiction/identity/authority.rs` | 1 | 5 |  | FC-135 |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | 1 | 8 |  | FC-142 |
| FC-221 | `src/classification/schemes/identity.rs` | 1 | 5 |  | FC-135, FC-140 |
| FC-227 | `src/standards/identity/issuers.rs` | 1 | 5 |  | FC-135 |
| FC-244 | `src/internationalisation/locale/identity.rs` | 1 | 5 |  | FC-135 |
| FC-254 | `src/commodities/delivery/reference.rs` | 1 | 8 |  | FC-135, FC-142 |
| FC-260 | `src/commodities/identity/registry.rs` | 1 | 5 |  | FC-135 |
| FC-266 | `src/commodities/quantity/basis.rs` | 1 | 13 |  | FC-132, FC-176 |
| FC-273 | `src/contracts/identity/revisions.rs` | 1 | 5 |  | FC-135, FC-140 |
| FC-275 | `src/contracts/terms/consideration.rs` | 1 | 13 |  | FC-125, FC-176 |
| FC-285 | `src/financial_instruments/identity/registry.rs` | 1 | 5 |  | FC-135 |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | 1 | 16 |  | FC-125, FC-190, FC-274 |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | 1 | 16 |  | FC-125, FC-274 |
| FC-290 | `src/financial_instruments/terms/debt.rs` | 1 | 16 |  | FC-190, FC-274 |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | 1 | 16 |  | FC-132, FC-274 |
| FC-297 | `src/economic_events/evidence/provenance.rs` | 1 | 9 |  | FC-115 |
| FC-301 | `src/economic_events/identity/occurrence.rs` | 1 | 5 |  | FC-135 |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | 1 | 10 |  | FC-220 |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | 1 | 8 |  | FC-142 |
| FC-314 | `src/financial_math/rates/conventions.rs` | 1 | 12 |  | FC-132, FC-190 |
| FC-317 | `src/financial_math/results/quantisation.rs` | 1 | 9 |  | FC-124, FC-134 |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | 1 | 8 |  | FC-128 |
| FC-329 | `src/statistics/descriptive/moments.rs` | 1 | 8 |  | FC-008, FC-111 |
| FC-339 | `src/statistics/probability/weights.rs` | 1 | 3 |  | FC-008 |
| FC-341 | `src/statistics/ranking/quantiles.rs` | 1 | 4 |  | FC-021 |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | 1 | 4 |  | FC-131 |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | 1 | 8 |  | FC-128 |
| FC-348 | `src/actuarial/assumptions/editions.rs` | 1 | 12 |  | FC-140, FC-190 |
| FC-370 | `src/market_data/observations/identity.rs` | 1 | 19 |  | FC-135, FC-286 |
| FC-372 | `src/market_data/observations/time.rs` | 1 | 12 |  | FC-142, FC-190 |
| FC-376 | `src/market_data/quotes/normalisation.rs` | 1 | 13 |  | FC-132, FC-167, FC-176 |
| FC-387 | `src/valuation/inputs/evidence.rs` | 1 | 24 |  | FC-167, FC-176, FC-190, FC-369 |
| FC-393 | `src/valuation/methods/registry.rs` | 1 | 13 |  | FC-135, FC-140, FC-229 |
| FC-398 | `src/valuation/results/quantisation.rs` | 1 | 10 |  | FC-125, FC-134 |
| FC-401 | `COMMON-DESIGN.md` | 1 | 1 |  |  |
| FC-402 | `Cargo.toml` | 1 | 1 |  |  |
| FC-403 | `benches/accumulation.rs` | 1 | 1 |  |  |
| FC-404 | `benches/allocation.rs` | 1 | 1 |  |  |
| FC-405 | `benches/encoding.rs` | 1 | 1 |  |  |
| FC-406 | `benches/hashing.rs` | 1 | 1 |  |  |
| FC-407 | `benches/identifiers.rs` | 1 | 1 |  |  |
| FC-408 | `benches/monetary.rs` | 1 | 1 |  |  |
| FC-409 | `benches/numerical.rs` | 1 | 1 |  |  |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | 1 | 1 |  |  |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | 1 | 1 |  |  |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | 1 | 1 |  |  |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | 1 | 1 |  |  |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | 1 | 1 |  |  |
| FC-416 | `test_vectors/arithmetic/vectors.json` | 1 | 1 |  |  |
| FC-417 | `test_vectors/compatibility/vectors.json` | 1 | 1 |  |  |
| FC-418 | `test_vectors/cryptographic/vectors.json` | 1 | 1 |  |  |
| FC-420 | `test_vectors/monetary/vectors.json` | 1 | 1 |  |  |
| FC-421 | `test_vectors/temporal/vectors.json` | 1 | 1 |  |  |
| FC-422 | `tests/allocation/cases.rs` | 1 | 1 |  |  |
| FC-423 | `tests/arithmetic/cases.rs` | 1 | 1 |  |  |
| FC-424 | `tests/compatibility/cases.rs` | 1 | 1 |  |  |
| FC-425 | `tests/concurrency/cases.rs` | 1 | 1 |  |  |
| FC-427 | `tests/conformance/cases.rs` | 1 | 1 |  |  |
| FC-429 | `tests/cryptography/cases.rs` | 1 | 1 |  |  |
| FC-430 | `tests/determinism/cases.rs` | 1 | 1 |  |  |
| FC-431 | `tests/encoding/cases.rs` | 1 | 1 |  |  |
| FC-432 | `tests/identifiers/cases.rs` | 1 | 1 |  |  |
| FC-433 | `tests/monetary/cases.rs` | 1 | 1 |  |  |
| FC-434 | `tests/precision/cases.rs` | 1 | 1 |  |  |
| FC-435 | `tests/properties/cases.rs` | 1 | 1 |  |  |
| FC-436 | `tests/resource_limits/cases.rs` | 1 | 1 |  |  |
| FC-439 | `tests/temporal/cases.rs` | 1 | 1 |  |  |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | 1 | 1 |  |  |
| FC-441 | `test_vectors/currency/vectors.json` | 1 | 1 |  |  |
| FC-442 | `tests/currency/contracts.rs` | 1 | 1 |  |  |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | 1 | 1 |  |  |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | 1 | 1 |  |  |
| FC-445 | `tests/financial_instruments/contracts.rs` | 1 | 1 |  |  |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | 1 | 1 |  |  |
| FC-447 | `test_vectors/units/vectors.json` | 1 | 1 |  |  |
| FC-448 | `tests/units/contracts.rs` | 1 | 1 |  |  |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | 1 | 1 |  |  |
| FC-450 | `test_vectors/commodities/vectors.json` | 1 | 1 |  |  |
| FC-451 | `tests/commodities/contracts.rs` | 1 | 1 |  |  |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | 1 | 1 |  |  |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | 1 | 1 |  |  |
| FC-454 | `tests/jurisdiction/contracts.rs` | 1 | 1 |  |  |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | 1 | 1 |  |  |
| FC-456 | `test_vectors/calendar/vectors.json` | 1 | 1 |  |  |
| FC-457 | `tests/calendar/contracts.rs` | 1 | 1 |  |  |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | 1 | 1 |  |  |
| FC-459 | `test_vectors/classification/vectors.json` | 1 | 1 |  |  |
| FC-460 | `tests/classification/contracts.rs` | 1 | 1 |  |  |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | 1 | 1 |  |  |
| FC-462 | `test_vectors/standards/vectors.json` | 1 | 1 |  |  |
| FC-463 | `tests/standards/contracts.rs` | 1 | 1 |  |  |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | 1 | 1 |  |  |
| FC-465 | `test_vectors/market_data/vectors.json` | 1 | 1 |  |  |
| FC-466 | `tests/market_data/contracts.rs` | 1 | 1 |  |  |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | 1 | 1 |  |  |
| FC-468 | `test_vectors/valuation/vectors.json` | 1 | 1 |  |  |
| FC-469 | `tests/valuation/contracts.rs` | 1 | 1 |  |  |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | 1 | 1 |  |  |
| FC-471 | `test_vectors/financial_math/vectors.json` | 1 | 1 |  |  |
| FC-472 | `tests/financial_math/contracts.rs` | 1 | 1 |  |  |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | 1 | 1 |  |  |
| FC-474 | `test_vectors/actuarial/vectors.json` | 1 | 1 |  |  |
| FC-475 | `tests/actuarial/contracts.rs` | 1 | 1 |  |  |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | 1 | 1 |  |  |
| FC-477 | `test_vectors/economic_events/vectors.json` | 1 | 1 |  |  |
| FC-478 | `tests/economic_events/contracts.rs` | 1 | 1 |  |  |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | 1 | 1 |  |  |
| FC-480 | `test_vectors/contracts/vectors.json` | 1 | 1 |  |  |
| FC-481 | `tests/contracts/contracts.rs` | 1 | 1 |  |  |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | 1 | 1 |  |  |
| FC-483 | `test_vectors/statistics/vectors.json` | 1 | 1 |  |  |
| FC-484 | `tests/statistics/contracts.rs` | 1 | 1 |  |  |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | 1 | 1 |  |  |
| FC-486 | `test_vectors/internationalisation/vectors.json` | 1 | 1 |  |  |
| FC-487 | `tests/internationalisation/contracts.rs` | 1 | 1 |  |  |
| FC-001 | `src/numeric/decimal/representation.rs` | 2 | 2 | FC-006 |  |
| FC-007 | `src/numeric/integer/conversion.rs` | 2 | 2 | FC-006 |  |
| FC-008 | `src/numeric/fractions/rational.rs` | 2 | 2 | FC-006 |  |
| FC-011 | `src/numeric/precision/context.rs` | 2 | 2 | FC-015 |  |
| FC-014 | `src/numeric/precision/scale.rs` | 2 | 2 | FC-006 |  |
| FC-016 | `src/numeric/rounding/quantization.rs` | 2 | 2 | FC-015 |  |
| FC-044 | `src/foundation/invariants.rs` | 2 | 2 | FC-052 |  |
| FC-045 | `src/foundation/capabilities.rs` | 2 | 4 | FC-043 |  |
| FC-053 | `src/primitives/identifiers/representation.rs` | 2 | 2 | FC-049 |  |
| FC-054 | `src/primitives/identifiers/namespace.rs` | 2 | 2 | FC-052 |  |
| FC-058 | `src/primitives/versions/representation.rs` | 2 | 2 | FC-049 |  |
| FC-061 | `src/primitives/sequences/representation.rs` | 2 | 2 | FC-049 |  |
| FC-064 | `src/primitives/ranges/bounds.rs` | 2 | 2 | FC-049 |  |
| FC-067 | `src/primitives/values/presence.rs` | 2 | 2 | FC-049 |  |
| FC-068 | `src/primitives/values/typed_value.rs` | 2 | 4 | FC-042 |  |
| FC-070 | `src/accumulation/incremental.rs` | 2 | 5 | FC-069 |  |
| FC-072 | `src/accumulation/merge.rs` | 2 | 5 | FC-069 |  |
| FC-074 | `src/accumulation/signed_movement.rs` | 2 | 5 | FC-069 |  |
| FC-075 | `src/temporal/civil_date.rs` | 2 | 2 | FC-051 |  |
| FC-076 | `src/temporal/instant.rs` | 2 | 2 | FC-051 |  |
| FC-078 | `src/temporal/offset.rs` | 2 | 2 | FC-051 |  |
| FC-084 | `src/cryptography/digest/algorithm.rs` | 2 | 2 | FC-047 |  |
| FC-090 | `src/encoding/binary/base64.rs` | 2 | 2 | FC-049 |  |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | 2 | 2 | FC-049 |  |
| FC-094 | `src/encoding/canonical/ordering.rs` | 2 | 2 | FC-052 |  |
| FC-095 | `src/encoding/canonical/text.rs` | 2 | 2 | FC-049 |  |
| FC-102 | `src/validation/resource_budget.rs` | 2 | 2 | FC-050 |  |
| FC-103 | `src/validation/text.rs` | 2 | 2 | FC-049 |  |
| FC-120 | `src/errors/mod.rs` | 2 | 2 | FC-046, FC-047, FC-048, FC-049, FC-050, FC-051, FC-052 |  |
| FC-148 | `src/document_money.rs` | 2 | 2 | FC-408 |  |
| FC-153 | `src/money.rs` | 2 | 2 | FC-408 |  |
| FC-160 | `src/currency/conversion/rates.rs` | 2 | 9 | FC-166 | FC-130 |
| FC-161 | `src/currency/conversion/redenomination.rs` | 2 | 9 | FC-166 | FC-130 |
| FC-164 | `src/currency/denomination/subdivision.rs` | 2 | 9 | FC-166 | FC-130 |
| FC-165 | `src/currency/identity/mod.rs` | 2 | 9 | FC-166 |  |
| FC-169 | `src/units/conversion/contextual.rs` | 2 | 9 | FC-172 | FC-130 |
| FC-173 | `src/units/dimensions/mod.rs` | 2 | 9 | FC-172 |  |
| FC-175 | `src/units/identity/registry.rs` | 2 | 9 | FC-172 | FC-135 |
| FC-177 | `src/units/quantities/allocation.rs` | 2 | 9 | FC-172 |  |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | 2 | 9 | FC-199, FC-206 |  |
| FC-200 | `src/jurisdiction/identity/mod.rs` | 2 | 6 | FC-199 |  |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | 2 | 9 | FC-206 | FC-135 |
| FC-207 | `src/jurisdiction/validity/mod.rs` | 2 | 9 | FC-206 |  |
| FC-210 | `src/classification/concepts/hierarchy.rs` | 2 | 6 | FC-221 |  |
| FC-213 | `src/classification/extensions/namespaces.rs` | 2 | 6 | FC-221 |  |
| FC-215 | `src/classification/history/retirement.rs` | 2 | 6 | FC-221 |  |
| FC-216 | `src/classification/labels/localisation.rs` | 2 | 6 | FC-221, FC-244 |  |
| FC-218 | `src/classification/mappings/crosswalk.rs` | 2 | 6 | FC-221 |  |
| FC-222 | `src/classification/schemes/mod.rs` | 2 | 6 | FC-221 |  |
| FC-226 | `src/standards/editions/validity.rs` | 2 | 8 | FC-227 | FC-142 |
| FC-228 | `src/standards/identity/mod.rs` | 2 | 6 | FC-227 |  |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | 2 | 6 | FC-244 |  |
| FC-243 | `src/internationalisation/dates/presentation.rs` | 2 | 6 | FC-244 | FC-183 |
| FC-245 | `src/internationalisation/locale/mod.rs` | 2 | 6 | FC-244 |  |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | 2 | 6 | FC-244 | FC-134 |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | 2 | 6 | FC-244 | FC-002 |
| FC-250 | `src/internationalisation/text/direction.rs` | 2 | 6 | FC-244 |  |
| FC-253 | `src/commodities/delivery/mod.rs` | 2 | 9 | FC-254 |  |
| FC-256 | `src/commodities/grades/specifications.rs` | 2 | 13 | FC-260 | FC-176 |
| FC-257 | `src/commodities/history/mapping.rs` | 2 | 6 | FC-260 |  |
| FC-259 | `src/commodities/identity/mod.rs` | 2 | 6 | FC-260 |  |
| FC-267 | `src/commodities/quantity/mod.rs` | 2 | 14 | FC-266 |  |
| FC-268 | `src/contracts/amendments/lineage.rs` | 2 | 6 | FC-273 |  |
| FC-271 | `src/contracts/evidence/validation.rs` | 2 | 9 | FC-273 | FC-115 |
| FC-272 | `src/contracts/identity/mod.rs` | 2 | 6 | FC-273 |  |
| FC-276 | `src/contracts/terms/contingencies.rs` | 2 | 6 | FC-273 |  |
| FC-278 | `src/contracts/terms/rights.rs` | 2 | 6 | FC-273 |  |
| FC-279 | `src/contracts/terms/schedules.rs` | 2 | 12 | FC-273 | FC-190 |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | 2 | 10 | FC-285 | FC-220 |
| FC-283 | `src/financial_instruments/history/revisions.rs` | 2 | 6 | FC-285 |  |
| FC-284 | `src/financial_instruments/identity/mod.rs` | 2 | 6 | FC-285 |  |
| FC-288 | `src/financial_instruments/terms/collective.rs` | 2 | 16 | FC-285 | FC-274 |
| FC-292 | `src/financial_instruments/terms/equity.rs` | 2 | 16 | FC-285 | FC-274 |
| FC-295 | `src/economic_events/effects/references.rs` | 2 | 6 | FC-301 |  |
| FC-296 | `src/economic_events/evidence/mod.rs` | 2 | 10 | FC-297 |  |
| FC-299 | `src/economic_events/facts/resources.rs` | 2 | 13 | FC-301 | FC-176 |
| FC-300 | `src/economic_events/identity/mod.rs` | 2 | 6 | FC-301 |  |
| FC-303 | `src/economic_events/relationships/causality.rs` | 2 | 6 | FC-301 |  |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | 2 | 11 | FC-305 |  |
| FC-307 | `src/economic_events/temporal/mod.rs` | 2 | 9 | FC-308 |  |
| FC-311 | `src/financial_math/curves/interpolation.rs` | 2 | 13 | FC-314 | FC-021 |
| FC-315 | `src/financial_math/rates/mod.rs` | 2 | 13 | FC-314 |  |
| FC-316 | `src/financial_math/results/mod.rs` | 2 | 10 | FC-317 |  |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | 2 | 13 | FC-314 | FC-125, FC-190 |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | 2 | 9 | FC-320 |  |
| FC-324 | `src/financial_math/time_value/discounting.rs` | 2 | 13 | FC-314 | FC-023 |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | 2 | 8 | FC-339 | FC-111 |
| FC-328 | `src/statistics/descriptive/mod.rs` | 2 | 9 | FC-329 |  |
| FC-330 | `src/statistics/distributions/continuous.rs` | 2 | 8 | FC-339 | FC-128 |
| FC-331 | `src/statistics/distributions/discrete.rs` | 2 | 4 | FC-339 | FC-008 |
| FC-334 | `src/statistics/estimation/regression.rs` | 2 | 9 | FC-329 | FC-022 |
| FC-338 | `src/statistics/probability/mod.rs` | 2 | 4 | FC-339 |  |
| FC-340 | `src/statistics/ranking/mod.rs` | 2 | 5 | FC-341 |  |
| FC-342 | `src/statistics/sampling/mod.rs` | 2 | 5 | FC-343 |  |
| FC-345 | `src/statistics/uncertainty/mod.rs` | 2 | 9 | FC-344 |  |
| FC-349 | `src/actuarial/assumptions/mod.rs` | 2 | 13 | FC-348 |  |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | 2 | 15 | FC-348 | FC-337 |
| FC-355 | `src/actuarial/life_tables/validation.rs` | 2 | 13 | FC-348 |  |
| FC-364 | `src/market_data/curves/observations.rs` | 2 | 20 | FC-370, FC-376 |  |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | 2 | 13 | FC-372 | FC-167 |
| FC-371 | `src/market_data/observations/mod.rs` | 2 | 20 | FC-370, FC-372 |  |
| FC-373 | `src/market_data/quality/eligibility.rs` | 2 | 14 | FC-372, FC-376 |  |
| FC-375 | `src/market_data/quotes/mod.rs` | 2 | 14 | FC-376 |  |
| FC-380 | `src/market_data/series/revisions.rs` | 2 | 20 | FC-370, FC-372 |  |
| FC-381 | `src/valuation/approaches/cost.rs` | 2 | 25 | FC-387 | FC-125, FC-176 |
| FC-382 | `src/valuation/approaches/income.rs` | 2 | 25 | FC-387 |  |
| FC-383 | `src/valuation/approaches/market.rs` | 2 | 25 | FC-387 | FC-369 |
| FC-386 | `src/valuation/history/reproduction.rs` | 2 | 25 | FC-387, FC-393 | FC-118 |
| FC-388 | `src/valuation/inputs/mod.rs` | 2 | 25 | FC-387 |  |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | 2 | 25 | FC-387 | FC-229 |
| FC-392 | `src/valuation/methods/mod.rs` | 2 | 14 | FC-393 |  |
| FC-396 | `src/valuation/pricing/options.rs` | 2 | 25 | FC-387 | FC-286, FC-337 |
| FC-397 | `src/valuation/results/mod.rs` | 2 | 11 | FC-398 |  |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | 2 | 15 | FC-393 | FC-337 |
| FC-411 | `examples/exact_money.rs` | 2 | 2 | FC-414 |  |
| FC-419 | `test_vectors/manifest.json` | 2 | 2 | FC-410 |  |
| FC-426 | `tests/conformance.rs` | 2 | 2 | FC-410 |  |
| FC-428 | `tests/cross_component.rs` | 2 | 2 | FC-410 |  |
| FC-437 | `tests/secret.rs` | 2 | 2 | FC-415 |  |
| FC-438 | `tests/specialists.rs` | 2 | 2 | FC-410 |  |
| FC-002 | `src/numeric/decimal/parsing.rs` | 3 | 3 | FC-001 |  |
| FC-003 | `src/numeric/decimal/comparison.rs` | 3 | 3 | FC-001 |  |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | 3 | 3 | FC-008 |  |
| FC-005 | `src/numeric/decimal/canonical.rs` | 3 | 3 | FC-001 |  |
| FC-009 | `src/numeric/fractions/ratio.rs` | 3 | 3 | FC-008 |  |
| FC-012 | `src/numeric/precision/exactness.rs` | 3 | 3 | FC-011 |  |
| FC-013 | `src/numeric/precision/representability.rs` | 3 | 3 | FC-008 |  |
| FC-017 | `src/numeric/rounding/residual.rs` | 3 | 3 | FC-008 |  |
| FC-021 | `src/numeric/approximation/interpolation.rs` | 3 | 3 | FC-008 |  |
| FC-024 | `src/monetary/representation/amount.rs` | 3 | 3 | FC-001 |  |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | 3 | 3 | FC-008 |  |
| FC-031 | `src/monetary/arithmetic/division.rs` | 3 | 3 | FC-008 |  |
| FC-034 | `src/monetary/conversion/quantized.rs` | 3 | 3 | FC-016 |  |
| FC-041 | `src/monetary/validation/scale.rs` | 3 | 3 | FC-014 |  |
| FC-055 | `src/primitives/identifiers/parsing.rs` | 3 | 3 | FC-053 |  |
| FC-056 | `src/primitives/identifiers/validation.rs` | 3 | 3 | FC-054 |  |
| FC-057 | `src/primitives/identifiers/generation.rs` | 3 | 3 | FC-053 |  |
| FC-059 | `src/primitives/versions/comparison.rs` | 3 | 3 | FC-058 |  |
| FC-060 | `src/primitives/versions/progression.rs` | 3 | 3 | FC-058 |  |
| FC-062 | `src/primitives/sequences/progression.rs` | 3 | 3 | FC-061 |  |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | 3 | 3 | FC-061 |  |
| FC-065 | `src/primitives/ranges/intervals.rs` | 3 | 3 | FC-064 |  |
| FC-066 | `src/primitives/values/comparison.rs` | 3 | 5 | FC-068 |  |
| FC-071 | `src/accumulation/keyed.rs` | 3 | 6 | FC-070 |  |
| FC-080 | `src/temporal/parsing.rs` | 3 | 3 | FC-076 | FC-075 |
| FC-081 | `src/temporal/clocks/contract.rs` | 3 | 4 | FC-076 | FC-077 |
| FC-085 | `src/cryptography/digest/representation.rs` | 3 | 3 | FC-084 |  |
| FC-093 | `src/encoding/canonical/integer.rs` | 3 | 3 | FC-007 |  |
| FC-097 | `src/encoding/structured/presence.rs` | 3 | 3 | FC-067 |  |
| FC-100 | `src/validation/presence.rs` | 3 | 3 | FC-067 |  |
| FC-109 | `src/compatibility/legacy_rounding.rs` | 3 | 3 | FC-016 |  |
| FC-116 | `src/encoding/binary/mod.rs` | 3 | 3 | FC-091 |  |
| FC-121 | `src/foundation/mod.rs` | 3 | 5 | FC-042, FC-043, FC-044, FC-045 |  |
| FC-131 | `src/numeric/integer/mod.rs` | 3 | 3 | FC-006, FC-007 |  |
| FC-157 | `src/currency/compatibility/legacy.rs` | 3 | 10 | FC-160, FC-166 |  |
| FC-159 | `src/currency/conversion/mod.rs` | 3 | 10 | FC-160, FC-161, FC-162 |  |
| FC-163 | `src/currency/denomination/mod.rs` | 3 | 10 | FC-164 |  |
| FC-168 | `src/units/conversion/affine.rs` | 3 | 10 | FC-175 | FC-130 |
| FC-170 | `src/units/conversion/linear.rs` | 3 | 10 | FC-175 | FC-130 |
| FC-174 | `src/units/identity/mod.rs` | 3 | 10 | FC-175 |  |
| FC-178 | `src/units/quantities/mod.rs` | 3 | 10 | FC-177 |  |
| FC-183 | `src/calendar/civil/validation.rs` | 3 | 3 | FC-075 |  |
| FC-192 | `src/calendar/temporal/zones.rs` | 3 | 3 | FC-076, FC-078 |  |
| FC-193 | `src/jurisdiction/applicability/context.rs` | 3 | 10 | FC-205, FC-206 |  |
| FC-196 | `src/jurisdiction/authority/mod.rs` | 3 | 10 | FC-195 |  |
| FC-203 | `src/jurisdiction/registry/validation.rs` | 3 | 10 | FC-199, FC-205 |  |
| FC-204 | `src/jurisdiction/territory/mod.rs` | 3 | 10 | FC-205 |  |
| FC-209 | `src/classification/codes/validation.rs` | 3 | 7 | FC-215, FC-221 |  |
| FC-211 | `src/classification/concepts/mod.rs` | 3 | 7 | FC-210 |  |
| FC-212 | `src/classification/extensions/mod.rs` | 3 | 7 | FC-213 |  |
| FC-214 | `src/classification/history/mod.rs` | 3 | 7 | FC-215 |  |
| FC-217 | `src/classification/labels/mod.rs` | 3 | 7 | FC-216 |  |
| FC-219 | `src/classification/mappings/mod.rs` | 3 | 7 | FC-218 |  |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | 3 | 9 | FC-199, FC-226 |  |
| FC-225 | `src/standards/editions/mod.rs` | 3 | 9 | FC-226 |  |
| FC-233 | `src/standards/provisions/references.rs` | 3 | 9 | FC-226 |  |
| FC-237 | `src/standards/relationships/supersession.rs` | 3 | 9 | FC-226 |  |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | 3 | 7 | FC-239 |  |
| FC-241 | `src/internationalisation/currency/presentation.rs` | 3 | 9 | FC-247 | FC-166 |
| FC-242 | `src/internationalisation/dates/mod.rs` | 3 | 7 | FC-243 |  |
| FC-248 | `src/internationalisation/numbers/mod.rs` | 3 | 7 | FC-247, FC-249 |  |
| FC-251 | `src/internationalisation/text/messages.rs` | 3 | 7 | FC-244, FC-247 |  |
| FC-255 | `src/commodities/grades/mod.rs` | 3 | 14 | FC-256 |  |
| FC-258 | `src/commodities/history/mod.rs` | 3 | 7 | FC-257 |  |
| FC-263 | `src/commodities/pricing/reference.rs` | 3 | 14 | FC-254, FC-256, FC-266 |  |
| FC-264 | `src/commodities/quality/evidence.rs` | 3 | 14 | FC-256 | FC-176 |
| FC-269 | `src/contracts/amendments/mod.rs` | 3 | 7 | FC-268 |  |
| FC-270 | `src/contracts/evidence/mod.rs` | 3 | 10 | FC-271 |  |
| FC-277 | `src/contracts/terms/mod.rs` | 3 | 14 | FC-275, FC-276, FC-278, FC-279 |  |
| FC-281 | `src/financial_instruments/classification/mod.rs` | 3 | 11 | FC-280 |  |
| FC-282 | `src/financial_instruments/history/mod.rs` | 3 | 7 | FC-283 |  |
| FC-293 | `src/financial_instruments/terms/mod.rs` | 3 | 17 | FC-287, FC-288, FC-289, FC-290, FC-291, FC-292 |  |
| FC-294 | `src/economic_events/effects/mod.rs` | 3 | 7 | FC-295 |  |
| FC-298 | `src/economic_events/facts/mod.rs` | 3 | 14 | FC-299 |  |
| FC-304 | `src/economic_events/relationships/mod.rs` | 3 | 7 | FC-303 |  |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | 3 | 14 | FC-324 | FC-125, FC-190 |
| FC-312 | `src/financial_math/curves/mod.rs` | 3 | 14 | FC-311 |  |
| FC-319 | `src/financial_math/schedules/mod.rs` | 3 | 14 | FC-318 |  |
| FC-325 | `src/financial_math/time_value/mod.rs` | 3 | 14 | FC-324 |  |
| FC-326 | `src/statistics/aggregation/mod.rs` | 3 | 9 | FC-327 |  |
| FC-332 | `src/statistics/distributions/mod.rs` | 3 | 9 | FC-330, FC-331 |  |
| FC-333 | `src/statistics/estimation/mod.rs` | 3 | 10 | FC-334 |  |
| FC-336 | `src/statistics/forecasting/time_series.rs` | 3 | 12 | FC-334, FC-344 | FC-190 |
| FC-353 | `src/actuarial/experience/mod.rs` | 3 | 16 | FC-352 |  |
| FC-354 | `src/actuarial/life_tables/mod.rs` | 3 | 14 | FC-355 |  |
| FC-362 | `src/actuarial/survival/transitions.rs` | 3 | 14 | FC-355 | FC-190 |
| FC-363 | `src/market_data/curves/mod.rs` | 3 | 21 | FC-364 |  |
| FC-366 | `src/market_data/datasets/portability.rs` | 3 | 21 | FC-380 | FC-113, FC-118 |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | 3 | 14 | FC-367 |  |
| FC-374 | `src/market_data/quality/mod.rs` | 3 | 15 | FC-373 |  |
| FC-377 | `src/market_data/selection/evidence.rs` | 3 | 21 | FC-373, FC-380 |  |
| FC-379 | `src/market_data/series/mod.rs` | 3 | 21 | FC-380 |  |
| FC-384 | `src/valuation/approaches/mod.rs` | 3 | 26 | FC-381, FC-382, FC-383 |  |
| FC-385 | `src/valuation/history/mod.rs` | 3 | 26 | FC-386 |  |
| FC-391 | `src/valuation/measurement/recoverable.rs` | 3 | 26 | FC-382, FC-383 | FC-229 |
| FC-395 | `src/valuation/pricing/mod.rs` | 3 | 26 | FC-396 |  |
| FC-399 | `src/valuation/uncertainty/mod.rs` | 3 | 16 | FC-400 |  |
| FC-010 | `src/numeric/fractions/percentage.rs` | 4 | 4 | FC-009 |  |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | 4 | 4 | FC-003 |  |
| FC-025 | `src/monetary/representation/currency_amount.rs` | 4 | 4 | FC-024 |  |
| FC-026 | `src/monetary/representation/signed_amount.rs` | 4 | 4 | FC-024 |  |
| FC-032 | `src/monetary/conversion/exact.rs` | 4 | 4 | FC-013 |  |
| FC-037 | `src/monetary/allocation/remainder.rs` | 4 | 4 | FC-017 |  |
| FC-039 | `src/monetary/validation/amount.rs` | 4 | 4 | FC-024 |  |
| FC-079 | `src/temporal/interval.rs` | 4 | 4 | FC-065 |  |
| FC-082 | `src/temporal/clocks/supplied.rs` | 4 | 5 | FC-081 |  |
| FC-083 | `src/temporal/clocks/system.rs` | 4 | 5 | FC-081 |  |
| FC-086 | `src/cryptography/digest/validation.rs` | 4 | 4 | FC-085 |  |
| FC-087 | `src/cryptography/hashing/sha256.rs` | 4 | 4 | FC-085 |  |
| FC-092 | `src/encoding/canonical/decimal.rs` | 4 | 4 | FC-005 |  |
| FC-096 | `src/encoding/structured/extraction.rs` | 4 | 4 | FC-097 |  |
| FC-099 | `src/validation/numeric.rs` | 4 | 4 | FC-013 |  |
| FC-101 | `src/validation/range.rs` | 4 | 4 | FC-065 |  |
| FC-105 | `src/compatibility/legacy_decimal.rs` | 4 | 4 | FC-002 |  |
| FC-107 | `src/compatibility/legacy_identifier.rs` | 4 | 4 | FC-055 |  |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | 4 | 4 | FC-080 |  |
| FC-111 | `src/accumulation/mod.rs` | 4 | 7 | FC-069, FC-070, FC-071, FC-072, FC-073, FC-074 |  |
| FC-129 | `src/numeric/decimal/mod.rs` | 4 | 4 | FC-001, FC-002, FC-003, FC-004, FC-005 |  |
| FC-133 | `src/numeric/precision/mod.rs` | 4 | 4 | FC-011, FC-012, FC-013, FC-014 |  |
| FC-134 | `src/numeric/rounding/mod.rs` | 4 | 4 | FC-015, FC-016, FC-017 |  |
| FC-135 | `src/primitives/identifiers/mod.rs` | 4 | 4 | FC-053, FC-054, FC-055, FC-056, FC-057 |  |
| FC-137 | `src/primitives/ranges/mod.rs` | 4 | 4 | FC-064, FC-065 |  |
| FC-138 | `src/primitives/sequences/mod.rs` | 4 | 4 | FC-061, FC-062, FC-063 |  |
| FC-139 | `src/primitives/values/mod.rs` | 4 | 6 | FC-066, FC-067, FC-068 |  |
| FC-140 | `src/primitives/versions/mod.rs` | 4 | 4 | FC-058, FC-059, FC-060 |  |
| FC-158 | `src/currency/compatibility/mod.rs` | 4 | 11 | FC-157 |  |
| FC-171 | `src/units/conversion/mod.rs` | 4 | 11 | FC-168, FC-169, FC-170 |  |
| FC-179 | `src/calendar/business/adjustment.rs` | 4 | 9 | FC-180, FC-183 |  |
| FC-182 | `src/calendar/civil/mod.rs` | 4 | 4 | FC-183 |  |
| FC-184 | `src/calendar/compatibility/legacy.rs` | 4 | 4 | FC-080, FC-183 |  |
| FC-186 | `src/calendar/day_count/conventions.rs` | 4 | 6 | FC-183 | FC-130 |
| FC-191 | `src/calendar/temporal/mod.rs` | 4 | 4 | FC-192 |  |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | 4 | 11 | FC-193 |  |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | 4 | 11 | FC-203 |  |
| FC-202 | `src/jurisdiction/registry/mod.rs` | 4 | 11 | FC-203 |  |
| FC-208 | `src/classification/codes/mod.rs` | 4 | 8 | FC-209 |  |
| FC-224 | `src/standards/adoption/mod.rs` | 4 | 10 | FC-223 |  |
| FC-230 | `src/standards/policy/evidence.rs` | 4 | 10 | FC-223, FC-233 |  |
| FC-232 | `src/standards/provisions/mod.rs` | 4 | 10 | FC-233 |  |
| FC-235 | `src/standards/registry/validation.rs` | 4 | 10 | FC-227, FC-233 |  |
| FC-236 | `src/standards/relationships/mod.rs` | 4 | 10 | FC-237 |  |
| FC-240 | `src/internationalisation/currency/mod.rs` | 4 | 10 | FC-241 |  |
| FC-252 | `src/internationalisation/text/mod.rs` | 4 | 8 | FC-250, FC-251 |  |
| FC-262 | `src/commodities/pricing/mod.rs` | 4 | 15 | FC-263 |  |
| FC-265 | `src/commodities/quality/mod.rs` | 4 | 15 | FC-264 |  |
| FC-274 | `src/contracts/mod.rs` | 4 | 15 | FC-269, FC-270, FC-272, FC-277 |  |
| FC-286 | `src/financial_instruments/mod.rs` | 4 | 18 | FC-281, FC-282, FC-284, FC-293 |  |
| FC-302 | `src/economic_events/mod.rs` | 4 | 15 | FC-294, FC-296, FC-298, FC-300, FC-304, FC-306, FC-307 |  |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | 4 | 15 | FC-310 |  |
| FC-322 | `src/financial_math/solvers/irr.rs` | 4 | 15 | FC-310 | FC-022 |
| FC-335 | `src/statistics/forecasting/mod.rs` | 4 | 13 | FC-336 |  |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | 4 | 15 | FC-362 |  |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | 4 | 16 | FC-362 | FC-125, FC-274 |
| FC-361 | `src/actuarial/survival/mod.rs` | 4 | 15 | FC-362 |  |
| FC-365 | `src/market_data/datasets/mod.rs` | 4 | 22 | FC-366 |  |
| FC-378 | `src/market_data/selection/mod.rs` | 4 | 22 | FC-377 |  |
| FC-390 | `src/valuation/measurement/mod.rs` | 4 | 27 | FC-389, FC-391 |  |
| FC-019 | `src/numeric/approximation/finite.rs` | 5 | 5 | FC-018 |  |
| FC-020 | `src/numeric/approximation/tolerance.rs` | 5 | 5 | FC-018 |  |
| FC-023 | `src/numeric/approximation/transcendental.rs` | 5 | 5 | FC-018 |  |
| FC-035 | `src/monetary/allocation/proportional.rs` | 5 | 5 | FC-037 |  |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | 5 | 5 | FC-025 |  |
| FC-088 | `src/cryptography/hashing/streaming.rs` | 5 | 5 | FC-087 |  |
| FC-098 | `src/encoding/structured/validation.rs` | 5 | 5 | FC-096 |  |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | 5 | 5 | FC-092 |  |
| FC-113 | `src/cryptography/digest/mod.rs` | 5 | 5 | FC-084, FC-085, FC-086 |  |
| FC-117 | `src/encoding/canonical/mod.rs` | 5 | 5 | FC-092, FC-093, FC-094, FC-095 |  |
| FC-126 | `src/monetary/representation/mod.rs` | 5 | 5 | FC-024, FC-025, FC-026 |  |
| FC-130 | `src/numeric/fractions/mod.rs` | 5 | 5 | FC-008, FC-009, FC-010 |  |
| FC-136 | `src/primitives/mod.rs` | 5 | 7 | FC-135, FC-137, FC-138, FC-139, FC-140 |  |
| FC-141 | `src/temporal/clocks/mod.rs` | 5 | 6 | FC-081, FC-082, FC-083 |  |
| FC-143 | `src/validation/mod.rs` | 5 | 5 | FC-099, FC-100, FC-101, FC-102, FC-103 |  |
| FC-155 | `src/numbers.rs` | 5 | 5 | FC-099 |  |
| FC-167 | `src/currency/mod.rs` | 5 | 12 | FC-158, FC-159, FC-163, FC-165 |  |
| FC-176 | `src/units/mod.rs` | 5 | 12 | FC-171, FC-173, FC-174, FC-178 |  |
| FC-181 | `src/calendar/business/mod.rs` | 5 | 10 | FC-179, FC-180 |  |
| FC-185 | `src/calendar/compatibility/mod.rs` | 5 | 5 | FC-184 |  |
| FC-187 | `src/calendar/day_count/mod.rs` | 5 | 7 | FC-186 |  |
| FC-188 | `src/calendar/intervals/boundaries.rs` | 5 | 5 | FC-079, FC-183 |  |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | 5 | 12 | FC-197 |  |
| FC-220 | `src/classification/mod.rs` | 5 | 9 | FC-208, FC-211, FC-212, FC-214, FC-217, FC-219, FC-222 |  |
| FC-231 | `src/standards/policy/mod.rs` | 5 | 11 | FC-230 |  |
| FC-234 | `src/standards/registry/mod.rs` | 5 | 11 | FC-235 |  |
| FC-246 | `src/internationalisation/mod.rs` | 5 | 11 | FC-238, FC-240, FC-242, FC-245, FC-248, FC-252 |  |
| FC-261 | `src/commodities/mod.rs` | 5 | 16 | FC-253, FC-255, FC-258, FC-259, FC-262, FC-265, FC-267 |  |
| FC-323 | `src/financial_math/solvers/mod.rs` | 5 | 16 | FC-322 |  |
| FC-337 | `src/statistics/mod.rs` | 5 | 14 | FC-326, FC-328, FC-332, FC-333, FC-335, FC-338, FC-340, FC-342, FC-345 |  |
| FC-347 | `src/actuarial/annuities/mod.rs` | 5 | 16 | FC-346 |  |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | 5 | 17 | FC-350 |  |
| FC-358 | `src/actuarial/models/projection.rs` | 5 | 17 | FC-350, FC-362 |  |
| FC-369 | `src/market_data/mod.rs` | 5 | 23 | FC-363, FC-365, FC-368, FC-371, FC-374, FC-375, FC-378, FC-379 |  |
| FC-394 | `src/valuation/mod.rs` | 5 | 28 | FC-384, FC-385, FC-388, FC-390, FC-392, FC-395, FC-397, FC-399 |  |
| FC-022 | `src/numeric/approximation/solvers.rs` | 6 | 6 | FC-020 |  |
| FC-027 | `src/monetary/arithmetic/addition.rs` | 6 | 6 | FC-040 |  |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | 6 | 6 | FC-040 |  |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | 6 | 6 | FC-040 |  |
| FC-036 | `src/monetary/allocation/weighted.rs` | 6 | 6 | FC-035 |  |
| FC-089 | `src/cryptography/hashing/verification.rs` | 6 | 6 | FC-088 |  |
| FC-108 | `src/compatibility/legacy_payload.rs` | 6 | 6 | FC-098 |  |
| FC-119 | `src/encoding/structured/mod.rs` | 6 | 6 | FC-096, FC-097, FC-098 |  |
| FC-127 | `src/monetary/validation/mod.rs` | 6 | 6 | FC-039, FC-040, FC-041 |  |
| FC-142 | `src/temporal/mod.rs` | 6 | 7 | FC-075, FC-076, FC-077, FC-078, FC-079, FC-080, FC-141 |  |
| FC-189 | `src/calendar/intervals/mod.rs` | 6 | 6 | FC-188 |  |
| FC-201 | `src/jurisdiction/mod.rs` | 6 | 13 | FC-194, FC-196, FC-198, FC-200, FC-202, FC-204, FC-207 |  |
| FC-229 | `src/standards/mod.rs` | 6 | 12 | FC-224, FC-225, FC-228, FC-231, FC-232, FC-234, FC-236 |  |
| FC-313 | `src/financial_math/mod.rs` | 6 | 17 | FC-309, FC-312, FC-315, FC-316, FC-319, FC-321, FC-323, FC-325 |  |
| FC-357 | `src/actuarial/models/mod.rs` | 6 | 18 | FC-358 |  |
| FC-359 | `src/actuarial/results/assurance.rs` | 6 | 18 | FC-348, FC-358 |  |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | 7 | 7 | FC-028 |  |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | 7 | 7 | FC-027 |  |
| FC-112 | `src/compatibility/mod.rs` | 7 | 7 | FC-104, FC-105, FC-106, FC-107, FC-108, FC-109, FC-110 |  |
| FC-114 | `src/cryptography/hashing/mod.rs` | 7 | 7 | FC-088, FC-089 |  |
| FC-118 | `src/encoding/mod.rs` | 7 | 7 | FC-116, FC-117, FC-119 |  |
| FC-123 | `src/monetary/arithmetic/mod.rs` | 7 | 7 | FC-027, FC-028, FC-029, FC-030, FC-031 |  |
| FC-128 | `src/numeric/approximation/mod.rs` | 7 | 7 | FC-018, FC-019, FC-020, FC-021, FC-022, FC-023 |  |
| FC-190 | `src/calendar/mod.rs` | 7 | 11 | FC-181, FC-182, FC-185, FC-187, FC-189, FC-191 |  |
| FC-360 | `src/actuarial/results/mod.rs` | 7 | 19 | FC-359 |  |
| FC-115 | `src/cryptography/mod.rs` | 8 | 8 | FC-113, FC-114 |  |
| FC-122 | `src/monetary/allocation/mod.rs` | 8 | 8 | FC-035, FC-036, FC-037, FC-038 |  |
| FC-124 | `src/monetary/conversion/mod.rs` | 8 | 8 | FC-032, FC-033, FC-034 |  |
| FC-132 | `src/numeric/mod.rs` | 8 | 8 | FC-128, FC-129, FC-130, FC-131, FC-133, FC-134 |  |
| FC-356 | `src/actuarial/mod.rs` | 8 | 20 | FC-347, FC-349, FC-351, FC-353, FC-354, FC-357, FC-360, FC-361 |  |
| FC-125 | `src/monetary/mod.rs` | 9 | 9 | FC-122, FC-123, FC-124, FC-126, FC-127 |  |

## Proposed numerical extensions (not admitted)

| Path | Conditional sequencing |
|---|---|
| `src/numeric/differentiation/scalar.rs` | After scalar function and enclosure binding |
| `src/numeric/differentiation/gradient.rs` | After scalar derivative and shape contracts |
| `src/numeric/differentiation/jacobian.rs` | After gradient and output shape contracts |
| `src/numeric/differentiation/hessian.rs` | After second derivative and matrix contracts |
| `src/numeric/linear_algebra/shape.rs` | After checked integers and budget contracts |
| `src/numeric/linear_algebra/matrix.rs` | After shape and scalar arithmetic |
| `src/numeric/linear_algebra/solve.rs` | After matrix and residual contracts |
| `src/numeric/linear_algebra/decomposition.rs` | After matrix and conditioning contracts |
| `src/numeric/optimisation/objective.rs` | After function and enclosure binding |
| `src/numeric/optimisation/constraints.rs` | After objective domain and tolerance binding |
| `src/numeric/optimisation/termination.rs` | After budget and convergence contracts |
| `src/numeric/differentiation/mod.rs` | Assemble qualified direct children; scaffold may precede implementation |
| `src/numeric/linear_algebra/mod.rs` | Assemble qualified direct children; scaffold may precede implementation |
| `src/numeric/optimisation/mod.rs` | Assemble qualified direct children; scaffold may precede implementation |

Optimisation search driver remains unassigned. No extension wave is authoritative until its dependencies are admitted. All 312 prerequisite anchors remain open; nine consumer cutovers pending. No source fetched or modified, no Rust tests executed.


## Batch 149 — Numerical extension admission decisions

Fourteen existing candidate paths conditionally retained; none admitted. Proposed fifteenth candidate `src/numeric/optimisation/search.rs` owns generic search, distinct from FC-022 root solving, FC-322 IRR and FC-334 regression. See `assurance/NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md`. Canonical register remains 487; no new edges or gate closure. Archive-based evidence only.


## Batch 170 — Collective consistency

See `assurance/COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md` for twelve proposed precedence decisions, implementation entry sequence and evidence record contract. Exact original row coverage 312/312; no closure, dependency admission or source changes. All seven gates remain open.


## Batch 177 — G7 handover
See `common/rust/crates/common/assurance/G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md` for the digest-bound six-gate evidence index, rejection criteria and implementation handover. All seven gates remain open. Independent review and explicit implementation authorisation are outstanding. No source or dependency admission; 487 canonical paths and 312 assessed prerequisites retain prior status.


## Batch 178 — Implementation work-package routing

See `common/rust/crates/common/assurance/FILE-LEVEL-IMPLEMENTATION-WORK-PACKAGES.md`. All 487 canonical identifier/path pairs match the inherited schedule; each work item retains its original acceptance counterexample. Twelve inherited conflict decisions remain proposed; no supersession or approval inferred. Nine baseline waves and 28 hypothetical waves remain provisional. No fresh source or Rust execution; all gates open.


## Batch 189 — Collective implementation handover

See `common/rust/crates/common/assurance/COLLECTIVE-IMPLEMENTATION-HANDOVER.md` for digest-bound index of nine canonical enrichment documents and one conditional extension document, exact 487 canonical identifier/path matches and 15 disjoint candidate paths. Structural verification only; no fresh repository retrieval, Rust execution or admission.
