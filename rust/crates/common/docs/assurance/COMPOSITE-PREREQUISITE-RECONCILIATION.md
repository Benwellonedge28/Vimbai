# Composite prerequisite reconciliation — Batch 61

Re-examined all 283 unresolved anchors from Batch 60. Fully matched 96; partially matched 52; still open 135. Combined provisional graph: 573 edges, 0 cyclic strongly connected components. These are semantic design relationships, not Rust imports.

## Resolution rules
Split explicit semicolon, comma and conjunction lists; resolve module declarations against direct children; resolve explicit paths first within the specialist namespace, then Common root, then unique suffix. Do not expand broad capabilities into arbitrary files. A partial match is not a completed prerequisite. Module declaration edges represent assembly, not runtime initialization. Any ambiguous or missing path requires owner review. Existing Batch 60 edges are retained provisionally, including potential false suffix matches; no global acyclicity claim is made.

## Reconciliation register
| ID | Path | Original anchor | Matched edges | Remaining anchor | Status |
|---|---|---|---|---|---|
| FC-042 | src/foundation/types.rs | numeric representation | — | numeric representation | open |
| FC-043 | src/foundation/semantics.rs | version representation | — | version representation | open |
| FC-069 | src/accumulation/sum.rs | numeric/decimal arithmetic | — | numeric/decimal arithmetic | open |
| FC-073 | src/accumulation/ordered.rs | primitives/sequences | — | primitives/sequences | open |
| FC-077 | src/temporal/duration.rs | numeric representation | — | numeric representation | open |
| FC-080 | src/temporal/parsing.rs | temporal/instant and civil_date | FC-076 | civil_date | partial |
| FC-081 | src/temporal/clocks/contract.rs | temporal/instant and duration | FC-076 | duration | partial |
| FC-104 | src/compatibility/deprecated_exports.rs | canonical owner | — | canonical owner | open |
| FC-111 | src/accumulation/mod.rs | incremental, keyed, merge, ordered, signed_movement, sum | FC-069, FC-070, FC-071, FC-072, FC-073, FC-074 | — | resolved |
| FC-112 | src/compatibility/mod.rs | deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp | FC-104, FC-105, FC-106, FC-107, FC-108, FC-109, FC-110 | — | resolved |
| FC-113 | src/cryptography/digest/mod.rs | algorithm, representation, validation | FC-084, FC-085, FC-086 | — | resolved |
| FC-114 | src/cryptography/hashing/mod.rs | sha256, streaming, verification | FC-088, FC-089 | sha256 | partial |
| FC-115 | src/cryptography/mod.rs | digest, hashing | FC-113, FC-114 | — | resolved |
| FC-116 | src/encoding/binary/mod.rs | base64, hexadecimal | FC-091 | base64 | partial |
| FC-117 | src/encoding/canonical/mod.rs | decimal, integer, ordering, text | FC-092, FC-093, FC-094, FC-095 | — | resolved |
| FC-118 | src/encoding/mod.rs | binary, canonical, structured | FC-116, FC-117, FC-119 | — | resolved |
| FC-119 | src/encoding/structured/mod.rs | extraction, presence, validation | FC-096, FC-097, FC-098 | — | resolved |
| FC-120 | src/errors/mod.rs | arithmetic, compatibility, conversion, representation, resource, temporal, validation | FC-046, FC-047, FC-048, FC-049, FC-050, FC-051, FC-052 | — | resolved |
| FC-121 | src/foundation/mod.rs | capabilities, invariants, semantics, types | FC-042, FC-043, FC-044, FC-045 | — | resolved |
| FC-122 | src/monetary/allocation/mod.rs | proportional, reconciliation, remainder, weighted | FC-035, FC-036, FC-037, FC-038 | — | resolved |
| FC-123 | src/monetary/arithmetic/mod.rs | addition, comparison, division, multiplication, subtraction | FC-027, FC-028, FC-029, FC-030, FC-031 | — | resolved |
| FC-124 | src/monetary/conversion/mod.rs | exact, loss_detection, quantized | FC-032, FC-033, FC-034 | — | resolved |
| FC-125 | src/monetary/mod.rs | allocation, arithmetic, conversion, representation, validation | FC-122, FC-123, FC-124, FC-126, FC-127 | — | resolved |
| FC-126 | src/monetary/representation/mod.rs | amount, currency_amount, signed_amount | FC-024, FC-025, FC-026 | — | resolved |
| FC-127 | src/monetary/validation/mod.rs | amount, currency_compatibility, scale | FC-039, FC-040, FC-041 | — | resolved |
| FC-128 | src/numeric/approximation/mod.rs | error_bounds, finite, interpolation, solvers, tolerance, transcendental | FC-018, FC-019, FC-020, FC-021, FC-022, FC-023 | — | resolved |
| FC-129 | src/numeric/decimal/mod.rs | arithmetic, canonical, comparison, parsing, representation | FC-001, FC-002, FC-003, FC-004, FC-005 | — | resolved |
| FC-130 | src/numeric/fractions/mod.rs | percentage, ratio, rational | FC-008, FC-009, FC-010 | — | resolved |
| FC-131 | src/numeric/integer/mod.rs | checked, conversion | FC-006, FC-007 | — | resolved |
| FC-132 | src/numeric/mod.rs | approximation, decimal, fractions, integer, precision, rounding | FC-128, FC-129, FC-130, FC-131, FC-133, FC-134 | — | resolved |
| FC-133 | src/numeric/precision/mod.rs | context, exactness, representability, scale | FC-011, FC-012, FC-013, FC-014 | — | resolved |
| FC-134 | src/numeric/rounding/mod.rs | modes, quantization, residual | FC-015, FC-016, FC-017 | — | resolved |
| FC-135 | src/primitives/identifiers/mod.rs | generation, namespace, parsing, representation, validation | FC-053, FC-054, FC-055, FC-056, FC-057 | — | resolved |
| FC-136 | src/primitives/mod.rs | identifiers, ranges, sequences, values, versions | FC-135, FC-137, FC-138, FC-139, FC-140 | — | resolved |
| FC-137 | src/primitives/ranges/mod.rs | bounds, intervals | FC-064, FC-065 | — | resolved |
| FC-138 | src/primitives/sequences/mod.rs | exhaustion, progression, representation | FC-061, FC-062, FC-063 | — | resolved |
| FC-139 | src/primitives/values/mod.rs | comparison, presence, typed_value | FC-066, FC-067, FC-068 | — | resolved |
| FC-140 | src/primitives/versions/mod.rs | comparison, progression, representation | FC-058, FC-059, FC-060 | — | resolved |
| FC-141 | src/temporal/clocks/mod.rs | contract, supplied, system | FC-081, FC-082, FC-083 | — | resolved |
| FC-142 | src/temporal/mod.rs | civil_date, clocks, duration, instant, interval, offset, parsing | FC-075, FC-076, FC-077, FC-078, FC-079, FC-080, FC-141 | — | resolved |
| FC-143 | src/validation/mod.rs | numeric, presence, range, resource_budget, text | FC-099, FC-100, FC-101, FC-102, FC-103 | — | resolved |
| FC-144 | src/clock.rs | temporal/clocks | — | temporal/clocks | open |
| FC-145 | src/currencies.rs | currency | — | currency | open |
| FC-146 | src/iso_currencies.rs | currency | — | currency | open |
| FC-147 | src/dates.rs | temporal; calendar | — | temporal; calendar | open |
| FC-149 | src/fx.rs | currency; monetary | — | currency; monetary | open |
| FC-150 | src/hash.rs | cryptography | — | cryptography | open |
| FC-151 | src/ids.rs | primitives/identifiers | — | primitives/identifiers | open |
| FC-152 | src/ledger.rs | primitives; ledger-core external owner | — | primitives; ledger-core external owner | open |
| FC-154 | src/normal.rs | encoding; validation | — | encoding; validation | open |
| FC-156 | src/lib.rs | All qualified direct modules | — | All qualified direct modules | open |
| FC-157 | src/currency/compatibility/legacy.rs | identity/registry.rs; conversion/rates.rs | FC-160, FC-166 | — | resolved |
| FC-159 | src/currency/conversion/mod.rs | src/currency/conversion/rates.rs; src/currency/conversion/redenomination.rs; src/currency/conversion/rounding.rs | FC-160, FC-161, FC-162 | — | resolved |
| FC-160 | src/currency/conversion/rates.rs | numeric/fractions; currency/identity/registry.rs | FC-166 | numeric/fractions | partial |
| FC-161 | src/currency/conversion/redenomination.rs | currency/identity/registry.rs; numeric/fractions | FC-166 | numeric/fractions | partial |
| FC-162 | src/currency/conversion/rounding.rs | numeric/rounding; monetary/conversion | — | numeric/rounding; monetary/conversion | open |
| FC-164 | src/currency/denomination/subdivision.rs | numeric/fractions; currency/identity/registry.rs | FC-166 | numeric/fractions | partial |
| FC-166 | src/currency/identity/registry.rs | primitives/identifiers; temporal | — | primitives/identifiers; temporal | open |
| FC-167 | src/currency/mod.rs | src/currency/compatibility/mod.rs; src/currency/conversion/mod.rs; src/currency/denomination/mod.rs; src/currency/identity/mod.rs | FC-158, FC-159, FC-163, FC-165 | — | resolved |
| FC-168 | src/units/conversion/affine.rs | units/identity/registry.rs; numeric/fractions | FC-175 | numeric/fractions | partial |
| FC-169 | src/units/conversion/contextual.rs | units/dimensions/algebra.rs; numeric/fractions | FC-172 | numeric/fractions | partial |
| FC-170 | src/units/conversion/linear.rs | units/identity/registry.rs; numeric/fractions | FC-175 | numeric/fractions | partial |
| FC-171 | src/units/conversion/mod.rs | src/units/conversion/affine.rs; src/units/conversion/contextual.rs; src/units/conversion/linear.rs | FC-168, FC-169, FC-170 | — | resolved |
| FC-172 | src/units/dimensions/algebra.rs | numeric/integer; primitives | — | numeric/integer; primitives | open |
| FC-175 | src/units/identity/registry.rs | primitives/identifiers; units/dimensions/algebra.rs | FC-172 | primitives/identifiers | partial |
| FC-176 | src/units/mod.rs | src/units/conversion/mod.rs; src/units/dimensions/mod.rs; src/units/identity/mod.rs; src/units/quantities/mod.rs | FC-171, FC-173, FC-174, FC-178 | — | resolved |
| FC-177 | src/units/quantities/allocation.rs | monetary/allocation or shared numeric allocation after qualification; units/dimensions/algebra.rs | FC-172 | monetary/allocation or shared numeric allocation after qualification | partial |
| FC-179 | src/calendar/business/adjustment.rs | calendar/business/editions.rs; calendar/civil/validation.rs | FC-180, FC-183 | — | resolved |
| FC-180 | src/calendar/business/editions.rs | primitives/identifiers; temporal | — | primitives/identifiers; temporal | open |
| FC-181 | src/calendar/business/mod.rs | src/calendar/business/adjustment.rs; src/calendar/business/editions.rs | FC-179, FC-180 | — | resolved |
| FC-183 | src/calendar/civil/validation.rs | temporal/civil_date.rs | FC-075 | — | resolved |
| FC-184 | src/calendar/compatibility/legacy.rs | calendar/civil/validation.rs; temporal/parsing.rs | FC-080, FC-183 | — | resolved |
| FC-186 | src/calendar/day_count/conventions.rs | calendar/civil/validation.rs; numeric/fractions | FC-183 | numeric/fractions | partial |
| FC-188 | src/calendar/intervals/boundaries.rs | temporal/interval.rs; calendar/civil/validation.rs | FC-079, FC-183 | — | resolved |
| FC-190 | src/calendar/mod.rs | src/calendar/business/mod.rs; src/calendar/civil/mod.rs; src/calendar/compatibility/mod.rs; src/calendar/day_count/mod.rs; src/calendar/intervals/mod.rs; src/calendar/temporal/mod.rs | FC-181, FC-182, FC-185, FC-187, FC-189, FC-191 | — | resolved |
| FC-192 | src/calendar/temporal/zones.rs | temporal/instant.rs; temporal/offset.rs | FC-076, FC-078 | — | resolved |
| FC-193 | src/jurisdiction/applicability/context.rs | territory/relationships.rs; validity/bitemporal.rs | FC-205, FC-206 | — | resolved |
| FC-195 | src/jurisdiction/authority/instruments.rs | identity/authority.rs; validity/bitemporal.rs | FC-199, FC-206 | — | resolved |
| FC-197 | src/jurisdiction/compatibility/mapping.rs | registry/validation.rs | FC-203 | — | resolved |
| FC-199 | src/jurisdiction/identity/authority.rs | Common identifiers | — | Common identifiers | open |
| FC-201 | src/jurisdiction/mod.rs | src/jurisdiction/applicability/mod.rs; src/jurisdiction/authority/mod.rs; src/jurisdiction/compatibility/mod.rs; src/jurisdiction/identity/mod.rs; src/jurisdiction/registry/mod.rs; src/jurisdiction/territory/mod.rs; src/jurisdiction/validity/mod.rs | FC-194, FC-196, FC-198, FC-200, FC-202, FC-204, FC-207 | — | resolved |
| FC-203 | src/jurisdiction/registry/validation.rs | identity/authority.rs; territory/relationships.rs | FC-199, FC-205 | — | resolved |
| FC-205 | src/jurisdiction/territory/relationships.rs | Common identifiers; validity/bitemporal.rs | FC-206 | Common identifiers | partial |
| FC-206 | src/jurisdiction/validity/bitemporal.rs | Common temporal | — | Common temporal | open |
| FC-209 | src/classification/codes/validation.rs | schemes/identity.rs; history/retirement.rs | FC-215, FC-221 | — | resolved |
| FC-210 | src/classification/concepts/hierarchy.rs | schemes/identity.rs | FC-221 | — | resolved |
| FC-213 | src/classification/extensions/namespaces.rs | schemes/identity.rs | FC-221 | — | resolved |
| FC-215 | src/classification/history/retirement.rs | schemes/identity.rs | FC-221 | — | resolved |
| FC-216 | src/classification/labels/localisation.rs | schemes/identity.rs; internationalisation/locale/identity.rs | FC-221, FC-244 | — | resolved |
| FC-218 | src/classification/mappings/crosswalk.rs | schemes/identity.rs | FC-221 | — | resolved |
| FC-220 | src/classification/mod.rs | src/classification/codes/mod.rs; src/classification/concepts/mod.rs; src/classification/extensions/mod.rs; src/classification/history/mod.rs; src/classification/labels/mod.rs; src/classification/mappings/mod.rs; src/classification/schemes/mod.rs | FC-208, FC-211, FC-212, FC-214, FC-217, FC-219, FC-222 | — | resolved |
| FC-221 | src/classification/schemes/identity.rs | Common identifiers and versions | — | Common identifiers; versions | open |
| FC-223 | src/standards/adoption/jurisdiction.rs | editions/validity.rs; jurisdiction/identity/authority.rs | FC-199, FC-226 | — | resolved |
| FC-226 | src/standards/editions/validity.rs | identity/issuers.rs; Common temporal | FC-227 | Common temporal | partial |
| FC-227 | src/standards/identity/issuers.rs | Common identifiers | — | Common identifiers | open |
| FC-229 | src/standards/mod.rs | src/standards/adoption/mod.rs; src/standards/editions/mod.rs; src/standards/identity/mod.rs; src/standards/policy/mod.rs; src/standards/provisions/mod.rs; src/standards/registry/mod.rs; src/standards/relationships/mod.rs | FC-224, FC-225, FC-228, FC-231, FC-232, FC-234, FC-236 | — | resolved |
| FC-230 | src/standards/policy/evidence.rs | provisions/references.rs; adoption/jurisdiction.rs | FC-223, FC-233 | — | resolved |
| FC-233 | src/standards/provisions/references.rs | editions/validity.rs | FC-226 | — | resolved |
| FC-235 | src/standards/registry/validation.rs | identity/issuers.rs; provisions/references.rs | FC-227, FC-233 | — | resolved |
| FC-237 | src/standards/relationships/supersession.rs | editions/validity.rs | FC-226 | — | resolved |
| FC-239 | src/internationalisation/compatibility/versions.rs | locale/identity.rs | FC-244 | — | resolved |
| FC-241 | src/internationalisation/currency/presentation.rs | currency registry; numbers/formatting.rs | FC-247 | currency registry | partial |
| FC-243 | src/internationalisation/dates/presentation.rs | calendar civil validation; locale/identity.rs | FC-244 | calendar civil validation | partial |
| FC-244 | src/internationalisation/locale/identity.rs | Common identifiers | — | Common identifiers | open |
| FC-246 | src/internationalisation/mod.rs | src/internationalisation/compatibility/mod.rs; src/internationalisation/currency/mod.rs; src/internationalisation/dates/mod.rs; src/internationalisation/locale/mod.rs; src/internationalisation/numbers/mod.rs; src/internationalisation/text/mod.rs | FC-238, FC-240, FC-242, FC-245, FC-248, FC-252 | — | resolved |
| FC-247 | src/internationalisation/numbers/formatting.rs | Common numeric rounding; locale/identity.rs | FC-244 | Common numeric rounding | partial |
| FC-248 | src/internationalisation/numbers/mod.rs | src/internationalisation/numbers/formatting.rs; src/internationalisation/numbers/parsing.rs | FC-247, FC-249 | — | resolved |
| FC-249 | src/internationalisation/numbers/parsing.rs | Common decimal parsing; locale/identity.rs | FC-244 | Common decimal parsing | partial |
| FC-250 | src/internationalisation/text/direction.rs | locale/identity.rs | FC-244 | — | resolved |
| FC-251 | src/internationalisation/text/messages.rs | locale/identity.rs; numbers/formatting.rs | FC-244, FC-247 | — | resolved |
| FC-252 | src/internationalisation/text/mod.rs | src/internationalisation/text/direction.rs; src/internationalisation/text/messages.rs | FC-250, FC-251 | — | resolved |
| FC-254 | src/commodities/delivery/reference.rs | Common identifiers and temporal | — | Common identifiers; temporal | open |
| FC-256 | src/commodities/grades/specifications.rs | identity/registry.rs; Units | FC-260 | Units | partial |
| FC-257 | src/commodities/history/mapping.rs | identity/registry.rs | FC-260 | — | resolved |
| FC-260 | src/commodities/identity/registry.rs | Common identifiers | — | Common identifiers | open |
| FC-261 | src/commodities/mod.rs | src/commodities/delivery/mod.rs; src/commodities/grades/mod.rs; src/commodities/history/mod.rs; src/commodities/identity/mod.rs; src/commodities/pricing/mod.rs; src/commodities/quality/mod.rs; src/commodities/quantity/mod.rs | FC-253, FC-255, FC-258, FC-259, FC-262, FC-265, FC-267 | — | resolved |
| FC-263 | src/commodities/pricing/reference.rs | grades/specifications.rs; delivery/reference.rs; quantity/basis.rs | FC-254, FC-256, FC-266 | — | resolved |
| FC-264 | src/commodities/quality/evidence.rs | grades/specifications.rs; Units | FC-256 | Units | partial |
| FC-266 | src/commodities/quantity/basis.rs | Units; Common numeric | — | Units; Common numeric | open |
| FC-268 | src/contracts/amendments/lineage.rs | identity/revisions.rs | FC-273 | — | resolved |
| FC-271 | src/contracts/evidence/validation.rs | identity/revisions.rs; Common cryptography | FC-273 | Common cryptography | partial |
| FC-273 | src/contracts/identity/revisions.rs | Common identifiers and versions | — | Common identifiers; versions | open |
| FC-274 | src/contracts/mod.rs | src/contracts/amendments/mod.rs; src/contracts/evidence/mod.rs; src/contracts/identity/mod.rs; src/contracts/terms/mod.rs | FC-269, FC-270, FC-272, FC-277 | — | resolved |
| FC-275 | src/contracts/terms/consideration.rs | Common Money; Units | — | Common Money; Units | open |
| FC-276 | src/contracts/terms/contingencies.rs | identity/revisions.rs | FC-273 | — | resolved |
| FC-277 | src/contracts/terms/mod.rs | src/contracts/terms/consideration.rs; src/contracts/terms/contingencies.rs; src/contracts/terms/rights.rs; src/contracts/terms/schedules.rs | FC-275, FC-276, FC-278, FC-279 | — | resolved |
| FC-278 | src/contracts/terms/rights.rs | identity/revisions.rs | FC-273 | — | resolved |
| FC-279 | src/contracts/terms/schedules.rs | Calendar; identity/revisions.rs | FC-273 | Calendar | partial |
| FC-280 | src/financial_instruments/classification/evidence.rs | identity/registry.rs; Classification | FC-285 | Classification | partial |
| FC-283 | src/financial_instruments/history/revisions.rs | identity/registry.rs | FC-285 | — | resolved |
| FC-285 | src/financial_instruments/identity/registry.rs | Common identifiers | — | Common identifiers | open |
| FC-286 | src/financial_instruments/mod.rs | src/financial_instruments/classification/mod.rs; src/financial_instruments/history/mod.rs; src/financial_instruments/identity/mod.rs; src/financial_instruments/terms/mod.rs | FC-281, FC-282, FC-284, FC-293 | — | resolved |
| FC-287 | src/financial_instruments/terms/cash_flows.rs | Contracts; Calendar; Common Money | — | Contracts; Calendar; Common Money | open |
| FC-288 | src/financial_instruments/terms/collective.rs | Contracts; identity/registry.rs | FC-285 | Contracts | partial |
| FC-289 | src/financial_instruments/terms/contingent.rs | Contracts; Common Money | — | Contracts; Common Money | open |
| FC-290 | src/financial_instruments/terms/debt.rs | Contracts; Calendar; Financial Mathematics | — | Contracts; Calendar; Financial Mathematics | open |
| FC-291 | src/financial_instruments/terms/derivatives.rs | Contracts; Common numeric | — | Contracts; Common numeric | open |
| FC-292 | src/financial_instruments/terms/equity.rs | Contracts; identity/registry.rs | FC-285 | Contracts | partial |
| FC-293 | src/financial_instruments/terms/mod.rs | src/financial_instruments/terms/cash_flows.rs; src/financial_instruments/terms/collective.rs; src/financial_instruments/terms/contingent.rs; src/financial_instruments/terms/debt.rs; src/financial_instruments/terms/derivatives.rs; src/financial_instruments/terms/equity.rs | FC-287, FC-288, FC-289, FC-290, FC-291, FC-292 | — | resolved |
| FC-295 | src/economic_events/effects/references.rs | identity/occurrence.rs | FC-301 | — | resolved |
| FC-297 | src/economic_events/evidence/provenance.rs | Common cryptography | — | Common cryptography | open |
| FC-299 | src/economic_events/facts/resources.rs | Units; identity/occurrence.rs | FC-301 | Units | partial |
| FC-301 | src/economic_events/identity/occurrence.rs | Common identifiers | — | Common identifiers | open |
| FC-302 | src/economic_events/mod.rs | src/economic_events/effects/mod.rs; src/economic_events/evidence/mod.rs; src/economic_events/facts/mod.rs; src/economic_events/identity/mod.rs; src/economic_events/relationships/mod.rs; src/economic_events/taxonomy/mod.rs; src/economic_events/temporal/mod.rs | FC-294, FC-296, FC-298, FC-300, FC-304, FC-306, FC-307 | — | resolved |
| FC-303 | src/economic_events/relationships/causality.rs | identity/occurrence.rs | FC-301 | — | resolved |
| FC-305 | src/economic_events/taxonomy/kinds.rs | Classification | — | Classification | open |
| FC-308 | src/economic_events/temporal/occurrence.rs | Common temporal | — | Common temporal | open |
| FC-310 | src/financial_math/cash_flows/present_value.rs | Calendar; Common Money; time_value/discounting.rs | FC-324 | Calendar; Common Money | partial |
| FC-311 | src/financial_math/curves/interpolation.rs | Common numeric interpolation; rates/conventions.rs | FC-314 | Common numeric interpolation | partial |
| FC-313 | src/financial_math/mod.rs | src/financial_math/cash_flows/mod.rs; src/financial_math/curves/mod.rs; src/financial_math/rates/mod.rs; src/financial_math/results/mod.rs; src/financial_math/schedules/mod.rs; src/financial_math/sensitivity/mod.rs; src/financial_math/solvers/mod.rs; src/financial_math/time_value/mod.rs | FC-309, FC-312, FC-315, FC-316, FC-319, FC-321, FC-323, FC-325 | — | resolved |
| FC-314 | src/financial_math/rates/conventions.rs | Calendar; Common numeric | — | Calendar; Common numeric | open |
| FC-317 | src/financial_math/results/quantisation.rs | Common rounding and monetary conversion | — | Common rounding; monetary conversion | open |
| FC-318 | src/financial_math/schedules/amortisation.rs | Calendar; Common Money; rates/conventions.rs | FC-314 | Calendar; Common Money | partial |
| FC-320 | src/financial_math/sensitivity/derivatives.rs | Common numerical approximation | — | Common numerical approximation | open |
| FC-322 | src/financial_math/solvers/irr.rs | Common solvers; cash_flows/present_value.rs | FC-310 | Common solvers | partial |
| FC-324 | src/financial_math/time_value/discounting.rs | rates/conventions.rs; Common transcendental algorithms | FC-314 | Common transcendental algorithms | partial |
| FC-327 | src/statistics/aggregation/scenarios.rs | probability/weights.rs; Common accumulation | FC-339 | Common accumulation | partial |
| FC-329 | src/statistics/descriptive/moments.rs | Common rational and accumulation | — | Common rational; accumulation | open |
| FC-330 | src/statistics/distributions/continuous.rs | Common approximation; probability/weights.rs | FC-339 | Common approximation | partial |
| FC-331 | src/statistics/distributions/discrete.rs | probability/weights.rs; Common rational | FC-339 | Common rational | partial |
| FC-332 | src/statistics/distributions/mod.rs | src/statistics/distributions/continuous.rs; src/statistics/distributions/discrete.rs | FC-330, FC-331 | — | resolved |
| FC-334 | src/statistics/estimation/regression.rs | Common solvers; descriptive/moments.rs | FC-329 | Common solvers | partial |
| FC-336 | src/statistics/forecasting/time_series.rs | estimation/regression.rs; uncertainty/intervals.rs; Calendar | FC-334, FC-344 | Calendar | partial |
| FC-337 | src/statistics/mod.rs | src/statistics/aggregation/mod.rs; src/statistics/descriptive/mod.rs; src/statistics/distributions/mod.rs; src/statistics/estimation/mod.rs; src/statistics/forecasting/mod.rs; src/statistics/probability/mod.rs; src/statistics/ranking/mod.rs; src/statistics/sampling/mod.rs; src/statistics/uncertainty/mod.rs | FC-326, FC-328, FC-332, FC-333, FC-335, FC-338, FC-340, FC-342, FC-345 | — | resolved |
| FC-339 | src/statistics/probability/weights.rs | Common rational arithmetic | — | Common rational arithmetic | open |
| FC-341 | src/statistics/ranking/quantiles.rs | Common comparison and interpolation | — | Common comparison; interpolation | open |
| FC-343 | src/statistics/sampling/reproducibility.rs | Common integers; distributions | — | Common integers; distributions | open |
| FC-344 | src/statistics/uncertainty/intervals.rs | distributions; Common approximation | — | distributions; Common approximation | open |
| FC-346 | src/actuarial/annuities/life_contingent.rs | survival/transitions.rs; Financial Mathematics | FC-362 | Financial Mathematics | partial |
| FC-348 | src/actuarial/assumptions/editions.rs | Common versions; Calendar | — | Common versions; Calendar | open |
| FC-350 | src/actuarial/cash_flows/contingencies.rs | survival/transitions.rs; Contracts; Common Money | FC-362 | Contracts; Common Money | partial |
| FC-352 | src/actuarial/experience/assumption_changes.rs | Statistics; assumptions/editions.rs | FC-348 | Statistics | partial |
| FC-355 | src/actuarial/life_tables/validation.rs | Statistics weights; assumptions/editions.rs | FC-348 | Statistics weights | partial |
| FC-356 | src/actuarial/mod.rs | src/actuarial/annuities/mod.rs; src/actuarial/assumptions/mod.rs; src/actuarial/cash_flows/mod.rs; src/actuarial/experience/mod.rs; src/actuarial/life_tables/mod.rs; src/actuarial/models/mod.rs; src/actuarial/results/mod.rs; src/actuarial/survival/mod.rs | FC-347, FC-349, FC-351, FC-353, FC-354, FC-357, FC-360, FC-361 | — | resolved |
| FC-358 | src/actuarial/models/projection.rs | survival/transitions.rs; cash_flows/contingencies.rs | FC-350, FC-362 | — | resolved |
| FC-359 | src/actuarial/results/assurance.rs | assumptions/editions.rs; models/projection.rs | FC-348, FC-358 | — | resolved |
| FC-362 | src/actuarial/survival/transitions.rs | life_tables/validation.rs; Calendar | FC-355 | Calendar | partial |
| FC-364 | src/market_data/curves/observations.rs | observations/identity.rs; quotes/normalisation.rs | FC-370, FC-376 | — | resolved |
| FC-366 | src/market_data/datasets/portability.rs | Common encoding and digests; series/revisions.rs | FC-380 | Common encoding; digests | partial |
| FC-367 | src/market_data/exchange_rates/authority.rs | Currency; observations/time.rs | FC-372 | Currency | partial |
| FC-369 | src/market_data/mod.rs | src/market_data/curves/mod.rs; src/market_data/datasets/mod.rs; src/market_data/exchange_rates/mod.rs; src/market_data/observations/mod.rs; src/market_data/quality/mod.rs; src/market_data/quotes/mod.rs; src/market_data/selection/mod.rs; src/market_data/series/mod.rs | FC-363, FC-365, FC-368, FC-371, FC-374, FC-375, FC-378, FC-379 | — | resolved |
| FC-370 | src/market_data/observations/identity.rs | Common identifiers; Financial Instruments | — | Common identifiers; Financial Instruments | open |
| FC-371 | src/market_data/observations/mod.rs | src/market_data/observations/identity.rs; src/market_data/observations/time.rs | FC-370, FC-372 | — | resolved |
| FC-372 | src/market_data/observations/time.rs | Common temporal; Calendar | — | Common temporal; Calendar | open |
| FC-373 | src/market_data/quality/eligibility.rs | observations/time.rs; quotes/normalisation.rs | FC-372, FC-376 | — | resolved |
| FC-376 | src/market_data/quotes/normalisation.rs | Currency; Units; Common numeric | — | Currency; Units; Common numeric | open |
| FC-377 | src/market_data/selection/evidence.rs | quality/eligibility.rs; series/revisions.rs | FC-373, FC-380 | — | resolved |
| FC-380 | src/market_data/series/revisions.rs | observations/identity.rs; observations/time.rs | FC-370, FC-372 | — | resolved |
| FC-381 | src/valuation/approaches/cost.rs | Common Money; Units; inputs/evidence.rs | FC-387 | Common Money; Units | partial |
| FC-382 | src/valuation/approaches/income.rs | Financial Mathematics; inputs/evidence.rs | FC-387 | Financial Mathematics | partial |
| FC-383 | src/valuation/approaches/market.rs | Market Data; inputs/evidence.rs | FC-387 | Market Data | partial |
| FC-384 | src/valuation/approaches/mod.rs | src/valuation/approaches/cost.rs; src/valuation/approaches/income.rs; src/valuation/approaches/market.rs | FC-381, FC-382, FC-383 | — | resolved |
| FC-386 | src/valuation/history/reproduction.rs | methods/registry.rs; inputs/evidence.rs; Common encoding | FC-387, FC-393 | Common encoding | partial |
| FC-387 | src/valuation/inputs/evidence.rs | Market Data; Currency; Units; Calendar | — | Market Data; Currency; Units; Calendar | open |
| FC-389 | src/valuation/measurement/hierarchy.rs | Standards; inputs/evidence.rs | FC-387 | Standards | partial |
| FC-390 | src/valuation/measurement/mod.rs | src/valuation/measurement/hierarchy.rs; src/valuation/measurement/recoverable.rs | FC-389, FC-391 | — | resolved |
| FC-391 | src/valuation/measurement/recoverable.rs | approaches/income.rs; approaches/market.rs; Standards | FC-382, FC-383 | Standards | partial |
| FC-393 | src/valuation/methods/registry.rs | Common identifiers and versions; Standards | — | Common identifiers; versions; Standards | open |
| FC-394 | src/valuation/mod.rs | src/valuation/approaches/mod.rs; src/valuation/history/mod.rs; src/valuation/inputs/mod.rs; src/valuation/measurement/mod.rs; src/valuation/methods/mod.rs; src/valuation/pricing/mod.rs; src/valuation/results/mod.rs; src/valuation/uncertainty/mod.rs | FC-384, FC-385, FC-388, FC-390, FC-392, FC-395, FC-397, FC-399 | — | resolved |
| FC-396 | src/valuation/pricing/options.rs | Financial Instruments; Financial Mathematics; Statistics; inputs/evidence.rs | FC-387 | Financial Instruments; Financial Mathematics; Statistics | partial |
| FC-398 | src/valuation/results/quantisation.rs | Common monetary and rounding | — | Common monetary; rounding | open |
| FC-400 | src/valuation/uncertainty/sensitivity.rs | Financial Mathematics; Statistics; methods/registry.rs | FC-393 | Financial Mathematics; Statistics | partial |
| FC-401 | COMMON-DESIGN.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-402 | Cargo.toml | ADR-001/003 and R1 | — | ADR-001/003; R1 | open |
| FC-403 | benches/accumulation.rs | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified accumulation interfaces | — | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified accumulation interfaces | open |
| FC-404 | benches/allocation.rs | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified allocation interfaces | — | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified allocation interfaces | open |
| FC-405 | benches/encoding.rs | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified encoding interfaces | — | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified encoding interfaces | open |
| FC-406 | benches/hashing.rs | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified hashing interfaces | — | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified hashing interfaces | open |
| FC-407 | benches/identifiers.rs | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified identifiers interfaces | — | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified identifiers interfaces | open |
| FC-408 | benches/monetary.rs | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified monetary interfaces | — | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified monetary interfaces | open |
| FC-409 | benches/numerical.rs | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified numerical interfaces | — | specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified numerical interfaces | open |
| FC-410 | conformance/PORTABLE-CONFORMANCE.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-412 | specifications/CANONICAL-ENCODING.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-413 | specifications/EXACT-NUMERIC-SEMANTICS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-414 | specifications/MONETARY-SEMANTICS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-415 | specifications/RESOURCE-AND-FAILURE-MODEL.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-416 | test_vectors/arithmetic/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-417 | test_vectors/compatibility/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-418 | test_vectors/cryptographic/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-420 | test_vectors/monetary/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-421 | test_vectors/temporal/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-422 | tests/allocation/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-423 | tests/arithmetic/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-424 | tests/compatibility/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-425 | tests/concurrency/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-427 | tests/conformance/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-429 | tests/cryptography/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-430 | tests/determinism/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-431 | tests/encoding/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-432 | tests/identifiers/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-433 | tests/monetary/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-434 | tests/precision/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-435 | tests/properties/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-436 | tests/resource_limits/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-439 | tests/temporal/cases.rs | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs | open |
| FC-440 | specifications/currency/IDENTITY-AND-DENOMINATION.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-441 | test_vectors/currency/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-442 | tests/currency/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-443 | specifications/financial_instruments/PAYOFF-SEMANTICS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-444 | test_vectors/financial_instruments/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-445 | tests/financial_instruments/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-446 | specifications/units/DIMENSIONAL-ALGEBRA.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-447 | test_vectors/units/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-448 | tests/units/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-449 | specifications/commodities/REFERENCE-SEMANTICS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-450 | test_vectors/commodities/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-451 | tests/commodities/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-452 | specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-453 | test_vectors/jurisdiction/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-454 | tests/jurisdiction/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-455 | specifications/calendar/TEMPORAL-CONVENTIONS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-456 | test_vectors/calendar/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-457 | tests/calendar/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-458 | specifications/classification/SCHEME-SEMANTICS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-459 | test_vectors/classification/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-460 | tests/classification/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-461 | specifications/standards/EDITION-AND-ADOPTION.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-462 | test_vectors/standards/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-463 | tests/standards/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-464 | specifications/market_data/OBSERVATION-PROVENANCE.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-465 | test_vectors/market_data/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-466 | tests/market_data/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-467 | specifications/valuation/MEASUREMENT-MODELS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-468 | test_vectors/valuation/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-469 | tests/valuation/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-470 | specifications/financial_math/FINANCIAL-MODELS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-471 | test_vectors/financial_math/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-472 | tests/financial_math/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-473 | specifications/actuarial/LIFE-CONTINGENT-MODELS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-474 | test_vectors/actuarial/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-475 | tests/actuarial/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-476 | specifications/economic_events/OCCURRENCE-SEMANTICS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-477 | test_vectors/economic_events/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-478 | tests/economic_events/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-479 | specifications/contracts/TERM-SEMANTICS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-480 | test_vectors/contracts/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-481 | tests/contracts/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-482 | specifications/statistics/STATISTICAL-MODELS.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-483 | test_vectors/statistics/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-484 | tests/statistics/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |
| FC-485 | specifications/internationalisation/PRESENTATION.md | Common ownership register; applicable FC contracts | — | Common ownership register; applicable FC contracts | open |
| FC-486 | test_vectors/internationalisation/vectors.json | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | — | conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json | open |
| FC-487 | tests/internationalisation/contracts.rs | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | — | conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs | open |

## Cycle review
No cyclic strongly connected components detected in the extracted graph.

## Acceptance and next steps
For every remaining anchor, identify the canonical public interface and its owner; distinguish assembly, test, build and runtime edges. Validate all proposed edges against actual imports and Cargo metadata when implementation exists. Reject reverse dependencies from Common into ledger or domains. Verify every module child exists before enabling its declaration. Preserve compatibility exports until consumer migration is verified. No readiness promotion follows from this register.


## Batch 62 — Semantic prerequisite ownership
All 187 incomplete contracts classified in `SEMANTIC-PREREQUISITE-OWNERSHIP.md`: {'provider candidate': 135, 'owner review': 67, 'external boundary': 1, 'design evidence': 58, 'verification artifact candidate': 51}. Provider candidates require symbol-level review; non-import evidence is excluded from compile graph. Batch 61 graph and readiness status remain provisional.


## Batch 76 closure review
Retain 52 partial and 135 open contracts until actual symbol and owner evidence is approved. See `assurance/ARCHITECTURAL-CLOSURE-GAP-REASSESSMENT.md` under Common.


## Batch 96 — Individual prerequisite evidence audit

See `assurance/INDIVIDUAL-PREREQUISITE-EVIDENCE-AUDIT.md`: 187 incomplete contracts, 312 individual anchors, canonical consumer/provider path checks and evidence gates. FC-156 remains open against pinned root exports. No dependency or readiness promotion.
