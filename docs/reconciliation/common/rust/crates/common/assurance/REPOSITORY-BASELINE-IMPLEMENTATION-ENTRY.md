# Batch 190 — Repository baseline and implementation entry qualification

Fresh HEAD resolved to `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Prior pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. Two files fetched at refreshed commit, both identical to prior recorded blob IDs. No complete tree, workspace manifest, lockfile or resolved dependency graph retrieved. Do not infer absence of undeclared files.

| File | Git blob | Observed facts |
|---|---|---|
| Cargo.toml | e18af7884027933ae32f74721af173324037c3f8 | vimbai_common; workspace version, edition, license, authors; serde, serde_json, bigdecimal direct dependencies |
| src/lib.rs | 73ad8040a697df04af553b24bb660f5b624d1a4a | forbid unsafe_code; 12 public modules; three re-exported symbols; seven root functions |

## Public surface qualification

Existing public modules: clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers. Preserve imports pending consumer qualification. Reexports: service_id, Money, MoneyError. Root functions: py_round, py_round2, favorable_adverse, py_float_repr, with_id, secret_from_environment, secret_from. Existing numeric and specialist target modules are not declared by this root. This is not a filesystem inventory.

| Root function | Required migration evidence |
|---|---|
| py_round | Preserve historical binary rounding only at compatibility boundary; bound precision requests |
| py_round2 | Explicit presentation policy; no universal currency precision |
| favorable_adverse | Preserve existing zero classification only in compatibility; business policy supplied by consumer |
| py_float_repr | Test historical formatting and nonfinite values; never canonical monetary encoding |
| with_id | Distinguish non-object and overwritten identifier in strict API |
| secret_from_environment | Security/deployment ownership; qualify callers before relocation |
| secret_from | Preserve precedence and trimming only as approved compatibility; never expose secrets in evidence |

## Entry evidence still required

1. Retrieve complete Common tree and workspace manifest/lockfile at same commit; compare each path and record blob, file kind and status. Do not treat target paths as existing source.
2. Execute cargo metadata --locked --format-version 1 from workspace root; record package IDs, features, target conditions and resolved dependencies. If lockfile or toolchain unavailable, block rather than regenerate without approval.
3. Inventory all consumers and public imports, including feature-gated paths and reexports. Distinguish Cargo, module, semantic, verification and runtime edges.
4. Obtain approval for implementation scope and individual candidate admission; preserve existing Money identity and Ledger Core ownership.
5. Run baseline Rust checks and tests with discovery counts and log digests before edits; record failures without claiming readiness.

## Canonical path evidence routing

The following is a design register, not a tree comparison. Only manifest and root are directly retrieved in this batch. Legacy module declarations are evidence of public declarations, not proof of file contents. All other paths require tree/source inspection.

| Contract | Canonical path | Current evidence |
|---|---|---|
| FC-006 | `src/numeric/integer/checked.rs` | Not inspected at refreshed commit |
| FC-015 | `src/numeric/rounding/modes.rs` | Not inspected at refreshed commit |
| FC-042 | `src/foundation/types.rs` | Not inspected at refreshed commit |
| FC-043 | `src/foundation/semantics.rs` | Not inspected at refreshed commit |
| FC-046 | `src/errors/arithmetic.rs` | Not inspected at refreshed commit |
| FC-047 | `src/errors/compatibility.rs` | Not inspected at refreshed commit |
| FC-048 | `src/errors/conversion.rs` | Not inspected at refreshed commit |
| FC-049 | `src/errors/representation.rs` | Not inspected at refreshed commit |
| FC-050 | `src/errors/resource.rs` | Not inspected at refreshed commit |
| FC-051 | `src/errors/temporal.rs` | Not inspected at refreshed commit |
| FC-052 | `src/errors/validation.rs` | Not inspected at refreshed commit |
| FC-069 | `src/accumulation/sum.rs` | Not inspected at refreshed commit |
| FC-073 | `src/accumulation/ordered.rs` | Not inspected at refreshed commit |
| FC-077 | `src/temporal/duration.rs` | Not inspected at refreshed commit |
| FC-104 | `src/compatibility/deprecated_exports.rs` | Not inspected at refreshed commit |
| FC-144 | `src/clock.rs` | Public module declaration only |
| FC-145 | `src/currencies.rs` | Public module declaration only |
| FC-146 | `src/iso_currencies.rs` | Public module declaration only |
| FC-147 | `src/dates.rs` | Public module declaration only |
| FC-149 | `src/fx.rs` | Public module declaration only |
| FC-150 | `src/hash.rs` | Public module declaration only |
| FC-151 | `src/ids.rs` | Public module declaration only |
| FC-152 | `src/ledger.rs` | Public module declaration only |
| FC-154 | `src/normal.rs` | Public module declaration only |
| FC-156 | `src/lib.rs` | Directly retrieved at refreshed commit |
| FC-162 | `src/currency/conversion/rounding.rs` | Not inspected at refreshed commit |
| FC-166 | `src/currency/identity/registry.rs` | Not inspected at refreshed commit |
| FC-172 | `src/units/dimensions/algebra.rs` | Not inspected at refreshed commit |
| FC-180 | `src/calendar/business/editions.rs` | Not inspected at refreshed commit |
| FC-199 | `src/jurisdiction/identity/authority.rs` | Not inspected at refreshed commit |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | Not inspected at refreshed commit |
| FC-221 | `src/classification/schemes/identity.rs` | Not inspected at refreshed commit |
| FC-227 | `src/standards/identity/issuers.rs` | Not inspected at refreshed commit |
| FC-244 | `src/internationalisation/locale/identity.rs` | Not inspected at refreshed commit |
| FC-254 | `src/commodities/delivery/reference.rs` | Not inspected at refreshed commit |
| FC-260 | `src/commodities/identity/registry.rs` | Not inspected at refreshed commit |
| FC-266 | `src/commodities/quantity/basis.rs` | Not inspected at refreshed commit |
| FC-273 | `src/contracts/identity/revisions.rs` | Not inspected at refreshed commit |
| FC-275 | `src/contracts/terms/consideration.rs` | Not inspected at refreshed commit |
| FC-285 | `src/financial_instruments/identity/registry.rs` | Not inspected at refreshed commit |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | Not inspected at refreshed commit |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | Not inspected at refreshed commit |
| FC-290 | `src/financial_instruments/terms/debt.rs` | Not inspected at refreshed commit |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | Not inspected at refreshed commit |
| FC-297 | `src/economic_events/evidence/provenance.rs` | Not inspected at refreshed commit |
| FC-301 | `src/economic_events/identity/occurrence.rs` | Not inspected at refreshed commit |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | Not inspected at refreshed commit |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | Not inspected at refreshed commit |
| FC-314 | `src/financial_math/rates/conventions.rs` | Not inspected at refreshed commit |
| FC-317 | `src/financial_math/results/quantisation.rs` | Not inspected at refreshed commit |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | Not inspected at refreshed commit |
| FC-329 | `src/statistics/descriptive/moments.rs` | Not inspected at refreshed commit |
| FC-339 | `src/statistics/probability/weights.rs` | Not inspected at refreshed commit |
| FC-341 | `src/statistics/ranking/quantiles.rs` | Not inspected at refreshed commit |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | Not inspected at refreshed commit |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | Not inspected at refreshed commit |
| FC-348 | `src/actuarial/assumptions/editions.rs` | Not inspected at refreshed commit |
| FC-370 | `src/market_data/observations/identity.rs` | Not inspected at refreshed commit |
| FC-372 | `src/market_data/observations/time.rs` | Not inspected at refreshed commit |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Not inspected at refreshed commit |
| FC-387 | `src/valuation/inputs/evidence.rs` | Not inspected at refreshed commit |
| FC-393 | `src/valuation/methods/registry.rs` | Not inspected at refreshed commit |
| FC-398 | `src/valuation/results/quantisation.rs` | Not inspected at refreshed commit |
| FC-401 | `COMMON-DESIGN.md` | Not inspected at refreshed commit |
| FC-402 | `Cargo.toml` | Directly retrieved at refreshed commit |
| FC-403 | `benches/accumulation.rs` | Not inspected at refreshed commit |
| FC-404 | `benches/allocation.rs` | Not inspected at refreshed commit |
| FC-405 | `benches/encoding.rs` | Not inspected at refreshed commit |
| FC-406 | `benches/hashing.rs` | Not inspected at refreshed commit |
| FC-407 | `benches/identifiers.rs` | Not inspected at refreshed commit |
| FC-408 | `benches/monetary.rs` | Not inspected at refreshed commit |
| FC-409 | `benches/numerical.rs` | Not inspected at refreshed commit |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | Not inspected at refreshed commit |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Not inspected at refreshed commit |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | Not inspected at refreshed commit |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | Not inspected at refreshed commit |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | Not inspected at refreshed commit |
| FC-416 | `test_vectors/arithmetic/vectors.json` | Not inspected at refreshed commit |
| FC-417 | `test_vectors/compatibility/vectors.json` | Not inspected at refreshed commit |
| FC-418 | `test_vectors/cryptographic/vectors.json` | Not inspected at refreshed commit |
| FC-420 | `test_vectors/monetary/vectors.json` | Not inspected at refreshed commit |
| FC-421 | `test_vectors/temporal/vectors.json` | Not inspected at refreshed commit |
| FC-422 | `tests/allocation/cases.rs` | Not inspected at refreshed commit |
| FC-423 | `tests/arithmetic/cases.rs` | Not inspected at refreshed commit |
| FC-424 | `tests/compatibility/cases.rs` | Not inspected at refreshed commit |
| FC-425 | `tests/concurrency/cases.rs` | Not inspected at refreshed commit |
| FC-427 | `tests/conformance/cases.rs` | Not inspected at refreshed commit |
| FC-429 | `tests/cryptography/cases.rs` | Not inspected at refreshed commit |
| FC-430 | `tests/determinism/cases.rs` | Not inspected at refreshed commit |
| FC-431 | `tests/encoding/cases.rs` | Not inspected at refreshed commit |
| FC-432 | `tests/identifiers/cases.rs` | Not inspected at refreshed commit |
| FC-433 | `tests/monetary/cases.rs` | Not inspected at refreshed commit |
| FC-434 | `tests/precision/cases.rs` | Not inspected at refreshed commit |
| FC-435 | `tests/properties/cases.rs` | Not inspected at refreshed commit |
| FC-436 | `tests/resource_limits/cases.rs` | Not inspected at refreshed commit |
| FC-439 | `tests/temporal/cases.rs` | Not inspected at refreshed commit |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Not inspected at refreshed commit |
| FC-441 | `test_vectors/currency/vectors.json` | Not inspected at refreshed commit |
| FC-442 | `tests/currency/contracts.rs` | Not inspected at refreshed commit |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Not inspected at refreshed commit |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | Not inspected at refreshed commit |
| FC-445 | `tests/financial_instruments/contracts.rs` | Not inspected at refreshed commit |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | Not inspected at refreshed commit |
| FC-447 | `test_vectors/units/vectors.json` | Not inspected at refreshed commit |
| FC-448 | `tests/units/contracts.rs` | Not inspected at refreshed commit |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | Not inspected at refreshed commit |
| FC-450 | `test_vectors/commodities/vectors.json` | Not inspected at refreshed commit |
| FC-451 | `tests/commodities/contracts.rs` | Not inspected at refreshed commit |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Not inspected at refreshed commit |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | Not inspected at refreshed commit |
| FC-454 | `tests/jurisdiction/contracts.rs` | Not inspected at refreshed commit |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Not inspected at refreshed commit |
| FC-456 | `test_vectors/calendar/vectors.json` | Not inspected at refreshed commit |
| FC-457 | `tests/calendar/contracts.rs` | Not inspected at refreshed commit |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | Not inspected at refreshed commit |
| FC-459 | `test_vectors/classification/vectors.json` | Not inspected at refreshed commit |
| FC-460 | `tests/classification/contracts.rs` | Not inspected at refreshed commit |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | Not inspected at refreshed commit |
| FC-462 | `test_vectors/standards/vectors.json` | Not inspected at refreshed commit |
| FC-463 | `tests/standards/contracts.rs` | Not inspected at refreshed commit |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | Not inspected at refreshed commit |
| FC-465 | `test_vectors/market_data/vectors.json` | Not inspected at refreshed commit |
| FC-466 | `tests/market_data/contracts.rs` | Not inspected at refreshed commit |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | Not inspected at refreshed commit |
| FC-468 | `test_vectors/valuation/vectors.json` | Not inspected at refreshed commit |
| FC-469 | `tests/valuation/contracts.rs` | Not inspected at refreshed commit |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | Not inspected at refreshed commit |
| FC-471 | `test_vectors/financial_math/vectors.json` | Not inspected at refreshed commit |
| FC-472 | `tests/financial_math/contracts.rs` | Not inspected at refreshed commit |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Not inspected at refreshed commit |
| FC-474 | `test_vectors/actuarial/vectors.json` | Not inspected at refreshed commit |
| FC-475 | `tests/actuarial/contracts.rs` | Not inspected at refreshed commit |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Not inspected at refreshed commit |
| FC-477 | `test_vectors/economic_events/vectors.json` | Not inspected at refreshed commit |
| FC-478 | `tests/economic_events/contracts.rs` | Not inspected at refreshed commit |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | Not inspected at refreshed commit |
| FC-480 | `test_vectors/contracts/vectors.json` | Not inspected at refreshed commit |
| FC-481 | `tests/contracts/contracts.rs` | Not inspected at refreshed commit |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | Not inspected at refreshed commit |
| FC-483 | `test_vectors/statistics/vectors.json` | Not inspected at refreshed commit |
| FC-484 | `tests/statistics/contracts.rs` | Not inspected at refreshed commit |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | Not inspected at refreshed commit |
| FC-486 | `test_vectors/internationalisation/vectors.json` | Not inspected at refreshed commit |
| FC-487 | `tests/internationalisation/contracts.rs` | Not inspected at refreshed commit |
| FC-001 | `src/numeric/decimal/representation.rs` | Not inspected at refreshed commit |
| FC-007 | `src/numeric/integer/conversion.rs` | Not inspected at refreshed commit |
| FC-008 | `src/numeric/fractions/rational.rs` | Not inspected at refreshed commit |
| FC-011 | `src/numeric/precision/context.rs` | Not inspected at refreshed commit |
| FC-014 | `src/numeric/precision/scale.rs` | Not inspected at refreshed commit |
| FC-016 | `src/numeric/rounding/quantization.rs` | Not inspected at refreshed commit |
| FC-044 | `src/foundation/invariants.rs` | Not inspected at refreshed commit |
| FC-045 | `src/foundation/capabilities.rs` | Not inspected at refreshed commit |
| FC-053 | `src/primitives/identifiers/representation.rs` | Not inspected at refreshed commit |
| FC-054 | `src/primitives/identifiers/namespace.rs` | Not inspected at refreshed commit |
| FC-058 | `src/primitives/versions/representation.rs` | Not inspected at refreshed commit |
| FC-061 | `src/primitives/sequences/representation.rs` | Not inspected at refreshed commit |
| FC-064 | `src/primitives/ranges/bounds.rs` | Not inspected at refreshed commit |
| FC-067 | `src/primitives/values/presence.rs` | Not inspected at refreshed commit |
| FC-068 | `src/primitives/values/typed_value.rs` | Not inspected at refreshed commit |
| FC-070 | `src/accumulation/incremental.rs` | Not inspected at refreshed commit |
| FC-072 | `src/accumulation/merge.rs` | Not inspected at refreshed commit |
| FC-074 | `src/accumulation/signed_movement.rs` | Not inspected at refreshed commit |
| FC-075 | `src/temporal/civil_date.rs` | Not inspected at refreshed commit |
| FC-076 | `src/temporal/instant.rs` | Not inspected at refreshed commit |
| FC-078 | `src/temporal/offset.rs` | Not inspected at refreshed commit |
| FC-084 | `src/cryptography/digest/algorithm.rs` | Not inspected at refreshed commit |
| FC-090 | `src/encoding/binary/base64.rs` | Not inspected at refreshed commit |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | Not inspected at refreshed commit |
| FC-094 | `src/encoding/canonical/ordering.rs` | Not inspected at refreshed commit |
| FC-095 | `src/encoding/canonical/text.rs` | Not inspected at refreshed commit |
| FC-102 | `src/validation/resource_budget.rs` | Not inspected at refreshed commit |
| FC-103 | `src/validation/text.rs` | Not inspected at refreshed commit |
| FC-120 | `src/errors/mod.rs` | Not inspected at refreshed commit |
| FC-148 | `src/document_money.rs` | Public module declaration only |
| FC-153 | `src/money.rs` | Public module declaration only |
| FC-160 | `src/currency/conversion/rates.rs` | Not inspected at refreshed commit |
| FC-161 | `src/currency/conversion/redenomination.rs` | Not inspected at refreshed commit |
| FC-164 | `src/currency/denomination/subdivision.rs` | Not inspected at refreshed commit |
| FC-165 | `src/currency/identity/mod.rs` | Not inspected at refreshed commit |
| FC-169 | `src/units/conversion/contextual.rs` | Not inspected at refreshed commit |
| FC-173 | `src/units/dimensions/mod.rs` | Not inspected at refreshed commit |
| FC-175 | `src/units/identity/registry.rs` | Not inspected at refreshed commit |
| FC-177 | `src/units/quantities/allocation.rs` | Not inspected at refreshed commit |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | Not inspected at refreshed commit |
| FC-200 | `src/jurisdiction/identity/mod.rs` | Not inspected at refreshed commit |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | Not inspected at refreshed commit |
| FC-207 | `src/jurisdiction/validity/mod.rs` | Not inspected at refreshed commit |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Not inspected at refreshed commit |
| FC-213 | `src/classification/extensions/namespaces.rs` | Not inspected at refreshed commit |
| FC-215 | `src/classification/history/retirement.rs` | Not inspected at refreshed commit |
| FC-216 | `src/classification/labels/localisation.rs` | Not inspected at refreshed commit |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Not inspected at refreshed commit |
| FC-222 | `src/classification/schemes/mod.rs` | Not inspected at refreshed commit |
| FC-226 | `src/standards/editions/validity.rs` | Not inspected at refreshed commit |
| FC-228 | `src/standards/identity/mod.rs` | Not inspected at refreshed commit |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | Not inspected at refreshed commit |
| FC-243 | `src/internationalisation/dates/presentation.rs` | Not inspected at refreshed commit |
| FC-245 | `src/internationalisation/locale/mod.rs` | Not inspected at refreshed commit |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Not inspected at refreshed commit |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Not inspected at refreshed commit |
| FC-250 | `src/internationalisation/text/direction.rs` | Not inspected at refreshed commit |
| FC-253 | `src/commodities/delivery/mod.rs` | Not inspected at refreshed commit |
| FC-256 | `src/commodities/grades/specifications.rs` | Not inspected at refreshed commit |
| FC-257 | `src/commodities/history/mapping.rs` | Not inspected at refreshed commit |
| FC-259 | `src/commodities/identity/mod.rs` | Not inspected at refreshed commit |
| FC-267 | `src/commodities/quantity/mod.rs` | Not inspected at refreshed commit |
| FC-268 | `src/contracts/amendments/lineage.rs` | Not inspected at refreshed commit |
| FC-271 | `src/contracts/evidence/validation.rs` | Not inspected at refreshed commit |
| FC-272 | `src/contracts/identity/mod.rs` | Not inspected at refreshed commit |
| FC-276 | `src/contracts/terms/contingencies.rs` | Not inspected at refreshed commit |
| FC-278 | `src/contracts/terms/rights.rs` | Not inspected at refreshed commit |
| FC-279 | `src/contracts/terms/schedules.rs` | Not inspected at refreshed commit |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | Not inspected at refreshed commit |
| FC-283 | `src/financial_instruments/history/revisions.rs` | Not inspected at refreshed commit |
| FC-284 | `src/financial_instruments/identity/mod.rs` | Not inspected at refreshed commit |
| FC-288 | `src/financial_instruments/terms/collective.rs` | Not inspected at refreshed commit |
| FC-292 | `src/financial_instruments/terms/equity.rs` | Not inspected at refreshed commit |
| FC-295 | `src/economic_events/effects/references.rs` | Not inspected at refreshed commit |
| FC-296 | `src/economic_events/evidence/mod.rs` | Not inspected at refreshed commit |
| FC-299 | `src/economic_events/facts/resources.rs` | Not inspected at refreshed commit |
| FC-300 | `src/economic_events/identity/mod.rs` | Not inspected at refreshed commit |
| FC-303 | `src/economic_events/relationships/causality.rs` | Not inspected at refreshed commit |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | Not inspected at refreshed commit |
| FC-307 | `src/economic_events/temporal/mod.rs` | Not inspected at refreshed commit |
| FC-311 | `src/financial_math/curves/interpolation.rs` | Not inspected at refreshed commit |
| FC-315 | `src/financial_math/rates/mod.rs` | Not inspected at refreshed commit |
| FC-316 | `src/financial_math/results/mod.rs` | Not inspected at refreshed commit |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | Not inspected at refreshed commit |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | Not inspected at refreshed commit |
| FC-324 | `src/financial_math/time_value/discounting.rs` | Not inspected at refreshed commit |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | Not inspected at refreshed commit |
| FC-328 | `src/statistics/descriptive/mod.rs` | Not inspected at refreshed commit |
| FC-330 | `src/statistics/distributions/continuous.rs` | Not inspected at refreshed commit |
| FC-331 | `src/statistics/distributions/discrete.rs` | Not inspected at refreshed commit |
| FC-334 | `src/statistics/estimation/regression.rs` | Not inspected at refreshed commit |
| FC-338 | `src/statistics/probability/mod.rs` | Not inspected at refreshed commit |
| FC-340 | `src/statistics/ranking/mod.rs` | Not inspected at refreshed commit |
| FC-342 | `src/statistics/sampling/mod.rs` | Not inspected at refreshed commit |
| FC-345 | `src/statistics/uncertainty/mod.rs` | Not inspected at refreshed commit |
| FC-349 | `src/actuarial/assumptions/mod.rs` | Not inspected at refreshed commit |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | Not inspected at refreshed commit |
| FC-355 | `src/actuarial/life_tables/validation.rs` | Not inspected at refreshed commit |
| FC-364 | `src/market_data/curves/observations.rs` | Not inspected at refreshed commit |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | Not inspected at refreshed commit |
| FC-371 | `src/market_data/observations/mod.rs` | Not inspected at refreshed commit |
| FC-373 | `src/market_data/quality/eligibility.rs` | Not inspected at refreshed commit |
| FC-375 | `src/market_data/quotes/mod.rs` | Not inspected at refreshed commit |
| FC-380 | `src/market_data/series/revisions.rs` | Not inspected at refreshed commit |
| FC-381 | `src/valuation/approaches/cost.rs` | Not inspected at refreshed commit |
| FC-382 | `src/valuation/approaches/income.rs` | Not inspected at refreshed commit |
| FC-383 | `src/valuation/approaches/market.rs` | Not inspected at refreshed commit |
| FC-386 | `src/valuation/history/reproduction.rs` | Not inspected at refreshed commit |
| FC-388 | `src/valuation/inputs/mod.rs` | Not inspected at refreshed commit |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Not inspected at refreshed commit |
| FC-392 | `src/valuation/methods/mod.rs` | Not inspected at refreshed commit |
| FC-396 | `src/valuation/pricing/options.rs` | Not inspected at refreshed commit |
| FC-397 | `src/valuation/results/mod.rs` | Not inspected at refreshed commit |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Not inspected at refreshed commit |
| FC-411 | `examples/exact_money.rs` | Not inspected at refreshed commit |
| FC-419 | `test_vectors/manifest.json` | Not inspected at refreshed commit |
| FC-426 | `tests/conformance.rs` | Not inspected at refreshed commit |
| FC-428 | `tests/cross_component.rs` | Not inspected at refreshed commit |
| FC-437 | `tests/secret.rs` | Not inspected at refreshed commit |
| FC-438 | `tests/specialists.rs` | Not inspected at refreshed commit |
| FC-002 | `src/numeric/decimal/parsing.rs` | Not inspected at refreshed commit |
| FC-003 | `src/numeric/decimal/comparison.rs` | Not inspected at refreshed commit |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | Not inspected at refreshed commit |
| FC-005 | `src/numeric/decimal/canonical.rs` | Not inspected at refreshed commit |
| FC-009 | `src/numeric/fractions/ratio.rs` | Not inspected at refreshed commit |
| FC-012 | `src/numeric/precision/exactness.rs` | Not inspected at refreshed commit |
| FC-013 | `src/numeric/precision/representability.rs` | Not inspected at refreshed commit |
| FC-017 | `src/numeric/rounding/residual.rs` | Not inspected at refreshed commit |
| FC-021 | `src/numeric/approximation/interpolation.rs` | Not inspected at refreshed commit |
| FC-024 | `src/monetary/representation/amount.rs` | Not inspected at refreshed commit |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Not inspected at refreshed commit |
| FC-031 | `src/monetary/arithmetic/division.rs` | Not inspected at refreshed commit |
| FC-034 | `src/monetary/conversion/quantized.rs` | Not inspected at refreshed commit |
| FC-041 | `src/monetary/validation/scale.rs` | Not inspected at refreshed commit |
| FC-055 | `src/primitives/identifiers/parsing.rs` | Not inspected at refreshed commit |
| FC-056 | `src/primitives/identifiers/validation.rs` | Not inspected at refreshed commit |
| FC-057 | `src/primitives/identifiers/generation.rs` | Not inspected at refreshed commit |
| FC-059 | `src/primitives/versions/comparison.rs` | Not inspected at refreshed commit |
| FC-060 | `src/primitives/versions/progression.rs` | Not inspected at refreshed commit |
| FC-062 | `src/primitives/sequences/progression.rs` | Not inspected at refreshed commit |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | Not inspected at refreshed commit |
| FC-065 | `src/primitives/ranges/intervals.rs` | Not inspected at refreshed commit |
| FC-066 | `src/primitives/values/comparison.rs` | Not inspected at refreshed commit |
| FC-071 | `src/accumulation/keyed.rs` | Not inspected at refreshed commit |
| FC-080 | `src/temporal/parsing.rs` | Not inspected at refreshed commit |
| FC-081 | `src/temporal/clocks/contract.rs` | Not inspected at refreshed commit |
| FC-085 | `src/cryptography/digest/representation.rs` | Not inspected at refreshed commit |
| FC-093 | `src/encoding/canonical/integer.rs` | Not inspected at refreshed commit |
| FC-097 | `src/encoding/structured/presence.rs` | Not inspected at refreshed commit |
| FC-100 | `src/validation/presence.rs` | Not inspected at refreshed commit |
| FC-109 | `src/compatibility/legacy_rounding.rs` | Not inspected at refreshed commit |
| FC-116 | `src/encoding/binary/mod.rs` | Not inspected at refreshed commit |
| FC-121 | `src/foundation/mod.rs` | Not inspected at refreshed commit |
| FC-131 | `src/numeric/integer/mod.rs` | Not inspected at refreshed commit |
| FC-157 | `src/currency/compatibility/legacy.rs` | Not inspected at refreshed commit |
| FC-159 | `src/currency/conversion/mod.rs` | Not inspected at refreshed commit |
| FC-163 | `src/currency/denomination/mod.rs` | Not inspected at refreshed commit |
| FC-168 | `src/units/conversion/affine.rs` | Not inspected at refreshed commit |
| FC-170 | `src/units/conversion/linear.rs` | Not inspected at refreshed commit |
| FC-174 | `src/units/identity/mod.rs` | Not inspected at refreshed commit |
| FC-178 | `src/units/quantities/mod.rs` | Not inspected at refreshed commit |
| FC-183 | `src/calendar/civil/validation.rs` | Not inspected at refreshed commit |
| FC-192 | `src/calendar/temporal/zones.rs` | Not inspected at refreshed commit |
| FC-193 | `src/jurisdiction/applicability/context.rs` | Not inspected at refreshed commit |
| FC-196 | `src/jurisdiction/authority/mod.rs` | Not inspected at refreshed commit |
| FC-203 | `src/jurisdiction/registry/validation.rs` | Not inspected at refreshed commit |
| FC-204 | `src/jurisdiction/territory/mod.rs` | Not inspected at refreshed commit |
| FC-209 | `src/classification/codes/validation.rs` | Not inspected at refreshed commit |
| FC-211 | `src/classification/concepts/mod.rs` | Not inspected at refreshed commit |
| FC-212 | `src/classification/extensions/mod.rs` | Not inspected at refreshed commit |
| FC-214 | `src/classification/history/mod.rs` | Not inspected at refreshed commit |
| FC-217 | `src/classification/labels/mod.rs` | Not inspected at refreshed commit |
| FC-219 | `src/classification/mappings/mod.rs` | Not inspected at refreshed commit |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Not inspected at refreshed commit |
| FC-225 | `src/standards/editions/mod.rs` | Not inspected at refreshed commit |
| FC-233 | `src/standards/provisions/references.rs` | Not inspected at refreshed commit |
| FC-237 | `src/standards/relationships/supersession.rs` | Not inspected at refreshed commit |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | Not inspected at refreshed commit |
| FC-241 | `src/internationalisation/currency/presentation.rs` | Not inspected at refreshed commit |
| FC-242 | `src/internationalisation/dates/mod.rs` | Not inspected at refreshed commit |
| FC-248 | `src/internationalisation/numbers/mod.rs` | Not inspected at refreshed commit |
| FC-251 | `src/internationalisation/text/messages.rs` | Not inspected at refreshed commit |
| FC-255 | `src/commodities/grades/mod.rs` | Not inspected at refreshed commit |
| FC-258 | `src/commodities/history/mod.rs` | Not inspected at refreshed commit |
| FC-263 | `src/commodities/pricing/reference.rs` | Not inspected at refreshed commit |
| FC-264 | `src/commodities/quality/evidence.rs` | Not inspected at refreshed commit |
| FC-269 | `src/contracts/amendments/mod.rs` | Not inspected at refreshed commit |
| FC-270 | `src/contracts/evidence/mod.rs` | Not inspected at refreshed commit |
| FC-277 | `src/contracts/terms/mod.rs` | Not inspected at refreshed commit |
| FC-281 | `src/financial_instruments/classification/mod.rs` | Not inspected at refreshed commit |
| FC-282 | `src/financial_instruments/history/mod.rs` | Not inspected at refreshed commit |
| FC-293 | `src/financial_instruments/terms/mod.rs` | Not inspected at refreshed commit |
| FC-294 | `src/economic_events/effects/mod.rs` | Not inspected at refreshed commit |
| FC-298 | `src/economic_events/facts/mod.rs` | Not inspected at refreshed commit |
| FC-304 | `src/economic_events/relationships/mod.rs` | Not inspected at refreshed commit |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | Not inspected at refreshed commit |
| FC-312 | `src/financial_math/curves/mod.rs` | Not inspected at refreshed commit |
| FC-319 | `src/financial_math/schedules/mod.rs` | Not inspected at refreshed commit |
| FC-325 | `src/financial_math/time_value/mod.rs` | Not inspected at refreshed commit |
| FC-326 | `src/statistics/aggregation/mod.rs` | Not inspected at refreshed commit |
| FC-332 | `src/statistics/distributions/mod.rs` | Not inspected at refreshed commit |
| FC-333 | `src/statistics/estimation/mod.rs` | Not inspected at refreshed commit |
| FC-336 | `src/statistics/forecasting/time_series.rs` | Not inspected at refreshed commit |
| FC-353 | `src/actuarial/experience/mod.rs` | Not inspected at refreshed commit |
| FC-354 | `src/actuarial/life_tables/mod.rs` | Not inspected at refreshed commit |
| FC-362 | `src/actuarial/survival/transitions.rs` | Not inspected at refreshed commit |
| FC-363 | `src/market_data/curves/mod.rs` | Not inspected at refreshed commit |
| FC-366 | `src/market_data/datasets/portability.rs` | Not inspected at refreshed commit |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | Not inspected at refreshed commit |
| FC-374 | `src/market_data/quality/mod.rs` | Not inspected at refreshed commit |
| FC-377 | `src/market_data/selection/evidence.rs` | Not inspected at refreshed commit |
| FC-379 | `src/market_data/series/mod.rs` | Not inspected at refreshed commit |
| FC-384 | `src/valuation/approaches/mod.rs` | Not inspected at refreshed commit |
| FC-385 | `src/valuation/history/mod.rs` | Not inspected at refreshed commit |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Not inspected at refreshed commit |
| FC-395 | `src/valuation/pricing/mod.rs` | Not inspected at refreshed commit |
| FC-399 | `src/valuation/uncertainty/mod.rs` | Not inspected at refreshed commit |
| FC-010 | `src/numeric/fractions/percentage.rs` | Not inspected at refreshed commit |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | Not inspected at refreshed commit |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Not inspected at refreshed commit |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Not inspected at refreshed commit |
| FC-032 | `src/monetary/conversion/exact.rs` | Not inspected at refreshed commit |
| FC-037 | `src/monetary/allocation/remainder.rs` | Not inspected at refreshed commit |
| FC-039 | `src/monetary/validation/amount.rs` | Not inspected at refreshed commit |
| FC-079 | `src/temporal/interval.rs` | Not inspected at refreshed commit |
| FC-082 | `src/temporal/clocks/supplied.rs` | Not inspected at refreshed commit |
| FC-083 | `src/temporal/clocks/system.rs` | Not inspected at refreshed commit |
| FC-086 | `src/cryptography/digest/validation.rs` | Not inspected at refreshed commit |
| FC-087 | `src/cryptography/hashing/sha256.rs` | Not inspected at refreshed commit |
| FC-092 | `src/encoding/canonical/decimal.rs` | Not inspected at refreshed commit |
| FC-096 | `src/encoding/structured/extraction.rs` | Not inspected at refreshed commit |
| FC-099 | `src/validation/numeric.rs` | Not inspected at refreshed commit |
| FC-101 | `src/validation/range.rs` | Not inspected at refreshed commit |
| FC-105 | `src/compatibility/legacy_decimal.rs` | Not inspected at refreshed commit |
| FC-107 | `src/compatibility/legacy_identifier.rs` | Not inspected at refreshed commit |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | Not inspected at refreshed commit |
| FC-111 | `src/accumulation/mod.rs` | Not inspected at refreshed commit |
| FC-129 | `src/numeric/decimal/mod.rs` | Not inspected at refreshed commit |
| FC-133 | `src/numeric/precision/mod.rs` | Not inspected at refreshed commit |
| FC-134 | `src/numeric/rounding/mod.rs` | Not inspected at refreshed commit |
| FC-135 | `src/primitives/identifiers/mod.rs` | Not inspected at refreshed commit |
| FC-137 | `src/primitives/ranges/mod.rs` | Not inspected at refreshed commit |
| FC-138 | `src/primitives/sequences/mod.rs` | Not inspected at refreshed commit |
| FC-139 | `src/primitives/values/mod.rs` | Not inspected at refreshed commit |
| FC-140 | `src/primitives/versions/mod.rs` | Not inspected at refreshed commit |
| FC-158 | `src/currency/compatibility/mod.rs` | Not inspected at refreshed commit |
| FC-171 | `src/units/conversion/mod.rs` | Not inspected at refreshed commit |
| FC-179 | `src/calendar/business/adjustment.rs` | Not inspected at refreshed commit |
| FC-182 | `src/calendar/civil/mod.rs` | Not inspected at refreshed commit |
| FC-184 | `src/calendar/compatibility/legacy.rs` | Not inspected at refreshed commit |
| FC-186 | `src/calendar/day_count/conventions.rs` | Not inspected at refreshed commit |
| FC-191 | `src/calendar/temporal/mod.rs` | Not inspected at refreshed commit |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | Not inspected at refreshed commit |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | Not inspected at refreshed commit |
| FC-202 | `src/jurisdiction/registry/mod.rs` | Not inspected at refreshed commit |
| FC-208 | `src/classification/codes/mod.rs` | Not inspected at refreshed commit |
| FC-224 | `src/standards/adoption/mod.rs` | Not inspected at refreshed commit |
| FC-230 | `src/standards/policy/evidence.rs` | Not inspected at refreshed commit |
| FC-232 | `src/standards/provisions/mod.rs` | Not inspected at refreshed commit |
| FC-235 | `src/standards/registry/validation.rs` | Not inspected at refreshed commit |
| FC-236 | `src/standards/relationships/mod.rs` | Not inspected at refreshed commit |
| FC-240 | `src/internationalisation/currency/mod.rs` | Not inspected at refreshed commit |
| FC-252 | `src/internationalisation/text/mod.rs` | Not inspected at refreshed commit |
| FC-262 | `src/commodities/pricing/mod.rs` | Not inspected at refreshed commit |
| FC-265 | `src/commodities/quality/mod.rs` | Not inspected at refreshed commit |
| FC-274 | `src/contracts/mod.rs` | Not inspected at refreshed commit |
| FC-286 | `src/financial_instruments/mod.rs` | Not inspected at refreshed commit |
| FC-302 | `src/economic_events/mod.rs` | Not inspected at refreshed commit |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | Not inspected at refreshed commit |
| FC-322 | `src/financial_math/solvers/irr.rs` | Not inspected at refreshed commit |
| FC-335 | `src/statistics/forecasting/mod.rs` | Not inspected at refreshed commit |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | Not inspected at refreshed commit |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | Not inspected at refreshed commit |
| FC-361 | `src/actuarial/survival/mod.rs` | Not inspected at refreshed commit |
| FC-365 | `src/market_data/datasets/mod.rs` | Not inspected at refreshed commit |
| FC-378 | `src/market_data/selection/mod.rs` | Not inspected at refreshed commit |
| FC-390 | `src/valuation/measurement/mod.rs` | Not inspected at refreshed commit |
| FC-019 | `src/numeric/approximation/finite.rs` | Not inspected at refreshed commit |
| FC-020 | `src/numeric/approximation/tolerance.rs` | Not inspected at refreshed commit |
| FC-023 | `src/numeric/approximation/transcendental.rs` | Not inspected at refreshed commit |
| FC-035 | `src/monetary/allocation/proportional.rs` | Not inspected at refreshed commit |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Not inspected at refreshed commit |
| FC-088 | `src/cryptography/hashing/streaming.rs` | Not inspected at refreshed commit |
| FC-098 | `src/encoding/structured/validation.rs` | Not inspected at refreshed commit |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | Not inspected at refreshed commit |
| FC-113 | `src/cryptography/digest/mod.rs` | Not inspected at refreshed commit |
| FC-117 | `src/encoding/canonical/mod.rs` | Not inspected at refreshed commit |
| FC-126 | `src/monetary/representation/mod.rs` | Not inspected at refreshed commit |
| FC-130 | `src/numeric/fractions/mod.rs` | Not inspected at refreshed commit |
| FC-136 | `src/primitives/mod.rs` | Not inspected at refreshed commit |
| FC-141 | `src/temporal/clocks/mod.rs` | Not inspected at refreshed commit |
| FC-143 | `src/validation/mod.rs` | Not inspected at refreshed commit |
| FC-155 | `src/numbers.rs` | Public module declaration only |
| FC-167 | `src/currency/mod.rs` | Not inspected at refreshed commit |
| FC-176 | `src/units/mod.rs` | Not inspected at refreshed commit |
| FC-181 | `src/calendar/business/mod.rs` | Not inspected at refreshed commit |
| FC-185 | `src/calendar/compatibility/mod.rs` | Not inspected at refreshed commit |
| FC-187 | `src/calendar/day_count/mod.rs` | Not inspected at refreshed commit |
| FC-188 | `src/calendar/intervals/boundaries.rs` | Not inspected at refreshed commit |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | Not inspected at refreshed commit |
| FC-220 | `src/classification/mod.rs` | Not inspected at refreshed commit |
| FC-231 | `src/standards/policy/mod.rs` | Not inspected at refreshed commit |
| FC-234 | `src/standards/registry/mod.rs` | Not inspected at refreshed commit |
| FC-246 | `src/internationalisation/mod.rs` | Not inspected at refreshed commit |
| FC-261 | `src/commodities/mod.rs` | Not inspected at refreshed commit |
| FC-323 | `src/financial_math/solvers/mod.rs` | Not inspected at refreshed commit |
| FC-337 | `src/statistics/mod.rs` | Not inspected at refreshed commit |
| FC-347 | `src/actuarial/annuities/mod.rs` | Not inspected at refreshed commit |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | Not inspected at refreshed commit |
| FC-358 | `src/actuarial/models/projection.rs` | Not inspected at refreshed commit |
| FC-369 | `src/market_data/mod.rs` | Not inspected at refreshed commit |
| FC-394 | `src/valuation/mod.rs` | Not inspected at refreshed commit |
| FC-022 | `src/numeric/approximation/solvers.rs` | Not inspected at refreshed commit |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Not inspected at refreshed commit |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Not inspected at refreshed commit |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Not inspected at refreshed commit |
| FC-036 | `src/monetary/allocation/weighted.rs` | Not inspected at refreshed commit |
| FC-089 | `src/cryptography/hashing/verification.rs` | Not inspected at refreshed commit |
| FC-108 | `src/compatibility/legacy_payload.rs` | Not inspected at refreshed commit |
| FC-119 | `src/encoding/structured/mod.rs` | Not inspected at refreshed commit |
| FC-127 | `src/monetary/validation/mod.rs` | Not inspected at refreshed commit |
| FC-142 | `src/temporal/mod.rs` | Not inspected at refreshed commit |
| FC-189 | `src/calendar/intervals/mod.rs` | Not inspected at refreshed commit |
| FC-201 | `src/jurisdiction/mod.rs` | Not inspected at refreshed commit |
| FC-229 | `src/standards/mod.rs` | Not inspected at refreshed commit |
| FC-313 | `src/financial_math/mod.rs` | Not inspected at refreshed commit |
| FC-357 | `src/actuarial/models/mod.rs` | Not inspected at refreshed commit |
| FC-359 | `src/actuarial/results/assurance.rs` | Not inspected at refreshed commit |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Not inspected at refreshed commit |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Not inspected at refreshed commit |
| FC-112 | `src/compatibility/mod.rs` | Not inspected at refreshed commit |
| FC-114 | `src/cryptography/hashing/mod.rs` | Not inspected at refreshed commit |
| FC-118 | `src/encoding/mod.rs` | Not inspected at refreshed commit |
| FC-123 | `src/monetary/arithmetic/mod.rs` | Not inspected at refreshed commit |
| FC-128 | `src/numeric/approximation/mod.rs` | Not inspected at refreshed commit |
| FC-190 | `src/calendar/mod.rs` | Not inspected at refreshed commit |
| FC-360 | `src/actuarial/results/mod.rs` | Not inspected at refreshed commit |
| FC-115 | `src/cryptography/mod.rs` | Not inspected at refreshed commit |
| FC-122 | `src/monetary/allocation/mod.rs` | Not inspected at refreshed commit |
| FC-124 | `src/monetary/conversion/mod.rs` | Not inspected at refreshed commit |
| FC-132 | `src/numeric/mod.rs` | Not inspected at refreshed commit |
| FC-356 | `src/actuarial/mod.rs` | Not inspected at refreshed commit |
| FC-125 | `src/monetary/mod.rs` | Not inspected at refreshed commit |


## Batch 191 — Tree reconciliation

See `assurance/COMPLETE-REPOSITORY-TREE-RECONCILIATION.md` under Common. Complete pinned tree: 32 files, 18 directories; 16/487 canonical paths present, 471 absent; 16 additional existing specialist design documents preserved by proposed policy. All 15 numerical candidates absent and conditional. Tree evidence supersedes Batch 190 path-presence uncertainty, not source or readiness qualification. No source edits or gate closure.


## Batch 192 — Static workspace baseline

See `common/rust/crates/common/assurance/WORKSPACE-LOCKFILE-CONSUMER-BASELINE.md` for fresh pinned manifest and lockfile evidence, 452 package records and 63 direct lockfile reverse references. FC-402 and G1/G3/G5 remain open pending resolved Cargo metadata, consumer manifests/imports and executed Rust verification. No dependency admission or source change.
