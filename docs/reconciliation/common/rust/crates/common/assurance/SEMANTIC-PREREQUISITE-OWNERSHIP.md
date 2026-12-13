# Semantic prerequisite ownership — Batch 62

All 187 incomplete Batch 61 contracts examined. 312 individual remaining anchors classified. 0 rows have only classified non-import prerequisites; this does not certify implementation readiness. Provider candidates are not confirmed imports and must not be added to the verified graph. Existing Batch 61 graph and status remain unchanged pending owner review.

## Rules
- A module facade identifies a provider namespace, not a requirement to import every child. Confirm exported symbol, signature, feature flags and direction before accepting an edge.
- A specification is a normative prerequisite, not executable code. Tests and fixtures are verification edges; they cannot become production dependencies.
- External ledger authority is not a Common dependency. Consumer orchestration supplies evidence through typed contracts.
- Conditional allocation ownership requires an ADR; do not select monetary allocation for nonmonetary quantities by default.
- Broad anchors such as applicable FC contracts, canonical owner and qualified interfaces require explicit scope and symbol evidence. Do not fabricate a path.
- Review existing suffix matches using the same rules before recomputing SCCs. Distinguish assembly, compile, verification and runtime edges. Reject upward dependency from foundational arithmetic into specialist or domain code.

## Classification totals
- provider candidate: 135
- owner review: 67
- external boundary: 1
- design evidence: 58
- verification artifact candidate: 51

## Individual register
| ID | Candidate path | Anchor classification and target | Disposition |
|---|---|---|---|
| FC-042 | `src/foundation/types.rs` | numeric representation → provider candidate: FC-001 src/numeric/decimal/representation.rs | review pending |
| FC-043 | `src/foundation/semantics.rs` | version representation → provider candidate: FC-058 src/primitives/versions/representation.rs | review pending |
| FC-069 | `src/accumulation/sum.rs` | numeric/decimal arithmetic → provider candidate: FC-004 src/numeric/decimal/arithmetic.rs | review pending |
| FC-073 | `src/accumulation/ordered.rs` | primitives/sequences → provider candidate: FC-138 src/primitives/sequences/mod.rs | review pending |
| FC-077 | `src/temporal/duration.rs` | numeric representation → provider candidate: FC-001 src/numeric/decimal/representation.rs | review pending |
| FC-080 | `src/temporal/parsing.rs` | civil_date → provider candidate: FC-075 src/temporal/civil_date.rs | review pending |
| FC-081 | `src/temporal/clocks/contract.rs` | duration → provider candidate: FC-077 src/temporal/duration.rs | review pending |
| FC-104 | `src/compatibility/deprecated_exports.rs` | canonical owner → owner review: Exact interface or artifact binding required | review pending |
| FC-114 | `src/cryptography/hashing/mod.rs` | sha256 → owner review: Exact interface or artifact binding required | review pending |
| FC-116 | `src/encoding/binary/mod.rs` | base64 → owner review: Exact interface or artifact binding required | review pending |
| FC-144 | `src/clock.rs` | temporal/clocks → provider candidate: FC-141 src/temporal/clocks/mod.rs | review pending |
| FC-145 | `src/currencies.rs` | currency → provider candidate: FC-167 src/currency/mod.rs | review pending |
| FC-146 | `src/iso_currencies.rs` | currency → provider candidate: FC-167 src/currency/mod.rs | review pending |
| FC-147 | `src/dates.rs` | temporal → provider candidate: FC-142 src/temporal/mod.rs; calendar → provider candidate: FC-190 src/calendar/mod.rs | review pending |
| FC-149 | `src/fx.rs` | currency → provider candidate: FC-167 src/currency/mod.rs; monetary → provider candidate: FC-125 src/monetary/mod.rs | review pending |
| FC-150 | `src/hash.rs` | cryptography → provider candidate: FC-115 src/cryptography/mod.rs | review pending |
| FC-151 | `src/ids.rs` | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-152 | `src/ledger.rs` | primitives → provider candidate: FC-136 src/primitives/mod.rs; ledger-core external owner → external boundary: Ledger Core; no Common import permitted | review pending |
| FC-154 | `src/normal.rs` | encoding → provider candidate: FC-118 src/encoding/mod.rs; validation → provider candidate: FC-143 src/validation/mod.rs | review pending |
| FC-156 | `src/lib.rs` | All qualified direct modules → owner review: Exact interface or artifact binding required | review pending |
| FC-160 | `src/currency/conversion/rates.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | review pending |
| FC-161 | `src/currency/conversion/redenomination.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | review pending |
| FC-162 | `src/currency/conversion/rounding.rs` | numeric/rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs; monetary/conversion → provider candidate: FC-124 src/monetary/conversion/mod.rs | review pending |
| FC-164 | `src/currency/denomination/subdivision.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | review pending |
| FC-166 | `src/currency/identity/registry.rs` | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs; temporal → provider candidate: FC-142 src/temporal/mod.rs | review pending |
| FC-168 | `src/units/conversion/affine.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | review pending |
| FC-169 | `src/units/conversion/contextual.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | review pending |
| FC-170 | `src/units/conversion/linear.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | review pending |
| FC-172 | `src/units/dimensions/algebra.rs` | numeric/integer → provider candidate: FC-131 src/numeric/integer/mod.rs; primitives → provider candidate: FC-136 src/primitives/mod.rs | review pending |
| FC-175 | `src/units/identity/registry.rs` | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-177 | `src/units/quantities/allocation.rs` | monetary/allocation or shared numeric allocation after qualification → owner review: Exact interface or artifact binding required | review pending |
| FC-180 | `src/calendar/business/editions.rs` | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs; temporal → provider candidate: FC-142 src/temporal/mod.rs | review pending |
| FC-186 | `src/calendar/day_count/conventions.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | review pending |
| FC-199 | `src/jurisdiction/identity/authority.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | review pending |
| FC-221 | `src/classification/schemes/identity.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs; versions → provider candidate: FC-140 src/primitives/versions/mod.rs | review pending |
| FC-226 | `src/standards/editions/validity.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | review pending |
| FC-227 | `src/standards/identity/issuers.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-241 | `src/internationalisation/currency/presentation.rs` | currency registry → provider candidate: FC-166 src/currency/identity/registry.rs | review pending |
| FC-243 | `src/internationalisation/dates/presentation.rs` | calendar civil validation → provider candidate: FC-183 src/calendar/civil/validation.rs | review pending |
| FC-244 | `src/internationalisation/locale/identity.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Common numeric rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | review pending |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Common decimal parsing → provider candidate: FC-002 src/numeric/decimal/parsing.rs | review pending |
| FC-254 | `src/commodities/delivery/reference.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs; temporal → provider candidate: FC-142 src/temporal/mod.rs | review pending |
| FC-256 | `src/commodities/grades/specifications.rs` | Units → provider candidate: FC-176 src/units/mod.rs | review pending |
| FC-260 | `src/commodities/identity/registry.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-264 | `src/commodities/quality/evidence.rs` | Units → provider candidate: FC-176 src/units/mod.rs | review pending |
| FC-266 | `src/commodities/quantity/basis.rs` | Units → provider candidate: FC-176 src/units/mod.rs; Common numeric → provider candidate: FC-132 src/numeric/mod.rs | review pending |
| FC-271 | `src/contracts/evidence/validation.rs` | Common cryptography → provider candidate: FC-115 src/cryptography/mod.rs | review pending |
| FC-273 | `src/contracts/identity/revisions.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs; versions → provider candidate: FC-140 src/primitives/versions/mod.rs | review pending |
| FC-275 | `src/contracts/terms/consideration.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs; Units → provider candidate: FC-176 src/units/mod.rs | review pending |
| FC-279 | `src/contracts/terms/schedules.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | review pending |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | Classification → provider candidate: FC-220 src/classification/mod.rs | review pending |
| FC-285 | `src/financial_instruments/identity/registry.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs; Calendar → provider candidate: FC-190 src/calendar/mod.rs; Common Money → provider candidate: FC-125 src/monetary/mod.rs | review pending |
| FC-288 | `src/financial_instruments/terms/collective.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | review pending |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs; Common Money → provider candidate: FC-125 src/monetary/mod.rs | review pending |
| FC-290 | `src/financial_instruments/terms/debt.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs; Calendar → provider candidate: FC-190 src/calendar/mod.rs; Financial Mathematics → owner review: Exact interface or artifact binding required | review pending |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs; Common numeric → provider candidate: FC-132 src/numeric/mod.rs | review pending |
| FC-292 | `src/financial_instruments/terms/equity.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | review pending |
| FC-297 | `src/economic_events/evidence/provenance.rs` | Common cryptography → provider candidate: FC-115 src/cryptography/mod.rs | review pending |
| FC-299 | `src/economic_events/facts/resources.rs` | Units → provider candidate: FC-176 src/units/mod.rs | review pending |
| FC-301 | `src/economic_events/identity/occurrence.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | review pending |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | Classification → provider candidate: FC-220 src/classification/mod.rs | review pending |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | review pending |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs; Common Money → provider candidate: FC-125 src/monetary/mod.rs | review pending |
| FC-311 | `src/financial_math/curves/interpolation.rs` | Common numeric interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs | review pending |
| FC-314 | `src/financial_math/rates/conventions.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs; Common numeric → provider candidate: FC-132 src/numeric/mod.rs | review pending |
| FC-317 | `src/financial_math/results/quantisation.rs` | Common rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs; monetary conversion → provider candidate: FC-124 src/monetary/conversion/mod.rs | review pending |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs; Common Money → provider candidate: FC-125 src/monetary/mod.rs | review pending |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | Common numerical approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | review pending |
| FC-322 | `src/financial_math/solvers/irr.rs` | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | review pending |
| FC-324 | `src/financial_math/time_value/discounting.rs` | Common transcendental algorithms → provider candidate: FC-023 src/numeric/approximation/transcendental.rs | review pending |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | Common accumulation → provider candidate: FC-111 src/accumulation/mod.rs | review pending |
| FC-329 | `src/statistics/descriptive/moments.rs` | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs; accumulation → provider candidate: FC-111 src/accumulation/mod.rs | review pending |
| FC-330 | `src/statistics/distributions/continuous.rs` | Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | review pending |
| FC-331 | `src/statistics/distributions/discrete.rs` | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | review pending |
| FC-334 | `src/statistics/estimation/regression.rs` | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | review pending |
| FC-336 | `src/statistics/forecasting/time_series.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | review pending |
| FC-339 | `src/statistics/probability/weights.rs` | Common rational arithmetic → provider candidate: FC-008 src/numeric/fractions/rational.rs | review pending |
| FC-341 | `src/statistics/ranking/quantiles.rs` | Common comparison → owner review: Exact interface or artifact binding required; interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs | review pending |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | Common integers → provider candidate: FC-131 src/numeric/integer/mod.rs; distributions → owner review: Exact interface or artifact binding required | review pending |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | distributions → owner review: Exact interface or artifact binding required; Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | review pending |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | review pending |
| FC-348 | `src/actuarial/assumptions/editions.rs` | Common versions → provider candidate: FC-140 src/primitives/versions/mod.rs; Calendar → provider candidate: FC-190 src/calendar/mod.rs | review pending |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs; Common Money → provider candidate: FC-125 src/monetary/mod.rs | review pending |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | Statistics → provider candidate: FC-337 src/statistics/mod.rs | review pending |
| FC-355 | `src/actuarial/life_tables/validation.rs` | Statistics weights → owner review: Exact interface or artifact binding required | review pending |
| FC-362 | `src/actuarial/survival/transitions.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | review pending |
| FC-366 | `src/market_data/datasets/portability.rs` | Common encoding → provider candidate: FC-118 src/encoding/mod.rs; digests → provider candidate: FC-113 src/cryptography/digest/mod.rs | review pending |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | Currency → provider candidate: FC-167 src/currency/mod.rs | review pending |
| FC-370 | `src/market_data/observations/identity.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs; Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs | review pending |
| FC-372 | `src/market_data/observations/time.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs; Calendar → provider candidate: FC-190 src/calendar/mod.rs | review pending |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Currency → provider candidate: FC-167 src/currency/mod.rs; Units → provider candidate: FC-176 src/units/mod.rs; Common numeric → provider candidate: FC-132 src/numeric/mod.rs | review pending |
| FC-381 | `src/valuation/approaches/cost.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs; Units → provider candidate: FC-176 src/units/mod.rs | review pending |
| FC-382 | `src/valuation/approaches/income.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | review pending |
| FC-383 | `src/valuation/approaches/market.rs` | Market Data → provider candidate: FC-369 src/market_data/mod.rs | review pending |
| FC-386 | `src/valuation/history/reproduction.rs` | Common encoding → provider candidate: FC-118 src/encoding/mod.rs | review pending |
| FC-387 | `src/valuation/inputs/evidence.rs` | Market Data → provider candidate: FC-369 src/market_data/mod.rs; Currency → provider candidate: FC-167 src/currency/mod.rs; Units → provider candidate: FC-176 src/units/mod.rs; Calendar → provider candidate: FC-190 src/calendar/mod.rs | review pending |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Standards → provider candidate: FC-229 src/standards/mod.rs | review pending |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Standards → provider candidate: FC-229 src/standards/mod.rs | review pending |
| FC-393 | `src/valuation/methods/registry.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs; versions → provider candidate: FC-140 src/primitives/versions/mod.rs; Standards → provider candidate: FC-229 src/standards/mod.rs | review pending |
| FC-396 | `src/valuation/pricing/options.rs` | Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs; Financial Mathematics → owner review: Exact interface or artifact binding required; Statistics → provider candidate: FC-337 src/statistics/mod.rs | review pending |
| FC-398 | `src/valuation/results/quantisation.rs` | Common monetary → provider candidate: FC-125 src/monetary/mod.rs; rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | review pending |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required; Statistics → provider candidate: FC-337 src/statistics/mod.rs | review pending |
| FC-401 | `COMMON-DESIGN.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-402 | `Cargo.toml` | ADR-001/003 → owner review: Exact interface or artifact binding required; R1 → owner review: Exact interface or artifact binding required | review pending |
| FC-403 | `benches/accumulation.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified accumulation interfaces → owner review: Exact interface or artifact binding required | review pending |
| FC-404 | `benches/allocation.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified allocation interfaces → owner review: Exact interface or artifact binding required | review pending |
| FC-405 | `benches/encoding.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified encoding interfaces → owner review: Exact interface or artifact binding required | review pending |
| FC-406 | `benches/hashing.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified hashing interfaces → owner review: Exact interface or artifact binding required | review pending |
| FC-407 | `benches/identifiers.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified identifiers interfaces → owner review: Exact interface or artifact binding required | review pending |
| FC-408 | `benches/monetary.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified monetary interfaces → owner review: Exact interface or artifact binding required | review pending |
| FC-409 | `benches/numerical.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified numerical interfaces → owner review: Exact interface or artifact binding required | review pending |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-416 | `test_vectors/arithmetic/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-417 | `test_vectors/compatibility/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-418 | `test_vectors/cryptographic/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-420 | `test_vectors/monetary/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-421 | `test_vectors/temporal/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-422 | `tests/allocation/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-423 | `tests/arithmetic/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-424 | `tests/compatibility/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-425 | `tests/concurrency/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-427 | `tests/conformance/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-429 | `tests/cryptography/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-430 | `tests/determinism/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-431 | `tests/encoding/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-432 | `tests/identifiers/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-433 | `tests/monetary/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-434 | `tests/precision/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-435 | `tests/properties/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-436 | `tests/resource_limits/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-439 | `tests/temporal/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | review pending |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-441 | `test_vectors/currency/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-442 | `tests/currency/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-445 | `tests/financial_instruments/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-447 | `test_vectors/units/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-448 | `tests/units/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-450 | `test_vectors/commodities/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-451 | `tests/commodities/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-454 | `tests/jurisdiction/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-456 | `test_vectors/calendar/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-457 | `tests/calendar/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-459 | `test_vectors/classification/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-460 | `tests/classification/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-462 | `test_vectors/standards/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-463 | `tests/standards/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-465 | `test_vectors/market_data/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-466 | `tests/market_data/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-468 | `test_vectors/valuation/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-469 | `tests/valuation/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-471 | `test_vectors/financial_math/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-472 | `tests/financial_math/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-474 | `test_vectors/actuarial/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-475 | `tests/actuarial/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-477 | `test_vectors/economic_events/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-478 | `tests/economic_events/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-480 | `test_vectors/contracts/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-481 | `tests/contracts/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-483 | `test_vectors/statistics/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-484 | `tests/statistics/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | Common ownership register → owner review: Exact interface or artifact binding required; applicable FC contracts → owner review: Exact interface or artifact binding required | review pending |
| FC-486 | `test_vectors/internationalisation/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | review pending |
| FC-487 | `tests/internationalisation/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | review pending |

## Acceptance
For each candidate, record exact exported symbol, owner, consumer, dependency kind, feature configuration and evidence location. For design evidence record section and version; for tests record fixture identity and expected invariant. Only confirmed compile edges enter Cargo graph; only runtime edges enter initialization graph. No readiness promotion from this classification.


## Batch 63 — canonical interface and ownership reconciliation

See `assurance/CANONICAL-INTERFACE-BINDING.md` (135 individual proposed bindings) and `assurance/EXPLICIT-OWNERSHIP-DECISIONS.md` (67 individual dispositions). Fresh pinned source inspection confirms legacy Money and hash exports, not target exports. No dependency graph promotion; exact signatures, feature configuration and consumer compilation remain pending. Signed allocation residual termination is a priority regression case.


## Batch 96 — Individual prerequisite evidence audit

See `assurance/INDIVIDUAL-PREREQUISITE-EVIDENCE-AUDIT.md`: 187 incomplete contracts, 312 individual anchors, canonical consumer/provider path checks and evidence gates. FC-156 remains open against pinned root exports. No dependency or readiness promotion.
