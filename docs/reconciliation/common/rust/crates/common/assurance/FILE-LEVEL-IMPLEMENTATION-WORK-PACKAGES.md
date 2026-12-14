# Batch 178 — File-level implementation work packages

Archive-derived proposed handover; no fresh source retrieval, implementation approval, Rust execution or gate closure. Approved governance outranks this proposal. Historical documents remain unchanged except explicit appended cross-references.

## Conflict routing

The following inherited conflicts remain proposed resolutions, not supersessions. Approval must identify affected FCs, exact superseded clause, replacement, reviewer and effective edition.

| Conflict | Proposed controlling decision | Required evidence | Gate |
|---|---|---|---|
| 487 canonical versus 502 combined paths | Keep 487 canonical; 15 candidates require separate admission | Owner approval, exact path and feature graph | G1 |
| Money versus CurrencyAmount | Preserve existing Money representation; currency-qualified amount composes Money, never replaces it | Rust type identity and consumer compilation | G1/G2 |
| Bounded versus Enclosure | One uncertainty representation with aliases or views only after type review | Single owner, conversion and bound tests | G1 |
| Legacy fallback versus strict APIs | Preserve compatibility at named adapter boundary; strict paths return typed failures | Call-site inventory and negative tests | G2/G5 |
| Six-decimal wire versus internal precision | Wire edition defines boundary; internal exact value is not silently quantised | Exact lexical round trips and residual tests | G2 |
| 573 baseline versus 135 candidate edges | Neither graph is actual imports; candidates remain unadmitted | Cargo, module, semantic and test graphs separately checked | G3 |
| 312 assessed versus closed | Assessment coverage is not closure; all 312 remain open | Owner approval and executable evidence per row | G3 |
| Shared harness versus specialist tests | Harness executes; specialist owns expected semantics; fixtures never production data | Independent vectors and target runs | G4 |
| Historical bytes versus canonical migration | Retain original bytes and edition; new encoding only through explicit migration | Historical replay and digest comparisons | G5 |
| Resource limits versus unlimited operation | Caller-configurable budgets; checked arithmetic; no silent truncation | Exhaustion, cancellation and concurrency tests | G6 |
| Reference checks versus Rust correctness | Reference checks are supporting evidence only | Pinned Rust toolchain, target, features and results | G7 |
| Common versus Ledger Core | Common supplies primitives; no reverse import or authoritative posting | Actual dependency graph and integration tests | G3/G5 |
## Work packages
Each row inherits its full canonical responsibility, invariant, failure and acceptance clauses from COMMON-DESIGN.md. Wave is a provisional graph position, not a build order or authorisation. Before editing: refresh source and actual dependencies; bind exact provider symbols; write regression tests; implement in Safe Rust; compile consumers; capture evidence per G7. Candidate edges are not imports.
| Contract | Path | Baseline wave | Hypothetical wave | Provisional providers | Unadmitted candidates | Required acceptance |
|---|---|---:|---:|---|---|---|
| FC-006 | `src/numeric/integer/checked.rs` | 1 | 1 |  |  | Maximum bounded integer plus one never wraps. |
| FC-015 | `src/numeric/rounding/modes.rs` | 1 | 1 |  |  | Half-even and half-away distinguish 2.5. |
| FC-042 | `src/foundation/types.rs` | 1 | 3 |  | FC-001 | Reject constructing a monetary value through a generic unchecked scalar. |
| FC-043 | `src/foundation/semantics.rs` | 1 | 3 |  | FC-058 | Reject interpreting an unknown precision convention as exact. |
| FC-046 | `src/errors/arithmetic.rs` | 1 | 1 |  |  | Division by zero distinct from nonconvergence. |
| FC-047 | `src/errors/compatibility.rs` | 1 | 1 |  |  | Unknown format remains unsupported. |
| FC-048 | `src/errors/conversion.rs` | 1 | 1 |  |  | Precision loss distinct from currency mismatch. |
| FC-049 | `src/errors/representation.rs` | 1 | 1 |  |  | Malformed decimal does not leak original sensitive text. |
| FC-050 | `src/errors/resource.rs` | 1 | 1 |  |  | Memory budget failure is not zero result. |
| FC-051 | `src/errors/temporal.rs` | 1 | 1 |  |  | Ambiguous local time not silently resolved. |
| FC-052 | `src/errors/validation.rs` | 1 | 1 |  |  | Missing evidence differs from false predicate. |
| FC-069 | `src/accumulation/sum.rs` | 1 | 4 |  | FC-004 | Cancellation of large opposite amounts retains small residual. |
| FC-073 | `src/accumulation/ordered.rs` | 1 | 5 |  | FC-138 | Reordered transport cannot establish ledger order. |
| FC-077 | `src/temporal/duration.rs` | 1 | 3 |  | FC-001 | One month cannot silently become 30 days. |
| FC-104 | `src/compatibility/deprecated_exports.rs` | 1 | 1 |  |  | Legacy and canonical exact operations agree. |
| FC-144 | `src/clock.rs` | 1 | 7 |  | FC-141 | Supplied clock replay deterministic |
| FC-145 | `src/currencies.rs` | 1 | 13 |  | FC-167 | Reused code cannot merge identities |
| FC-146 | `src/iso_currencies.rs` | 1 | 13 |  | FC-167 | Non-ISO currency remains representable |
| FC-147 | `src/dates.rs` | 1 | 12 |  | FC-142, FC-190 | Unzoned instant rejected |
| FC-149 | `src/fx.rs` | 1 | 13 |  | FC-125, FC-167 | Inverted pair requires explicit orientation |
| FC-150 | `src/hash.rs` | 1 | 9 |  | FC-115 | Historical bytes hash unchanged |
| FC-151 | `src/ids.rs` | 1 | 5 |  | FC-135 | Equal labels in distinct scopes remain distinct |
| FC-152 | `src/ledger.rs` | 1 | 8 |  | FC-136 | No dependency from Common to ledger-core |
| FC-154 | `src/normal.rs` | 1 | 8 |  | FC-118, FC-143 | Historical lexeme preserved separately |
| FC-156 | `src/lib.rs` | 1 | 1 |  |  | Compile-fail test rejects private imports |
| FC-162 | `src/currency/conversion/rounding.rs` | 1 | 9 |  | FC-124, FC-134 | 1/3 at quantum 0.01 yields 0.33 and residual 1/300 under nearest |
| FC-166 | `src/currency/identity/registry.rs` | 1 | 8 |  | FC-135, FC-142 | Two historical currencies sharing code remain distinct |
| FC-172 | `src/units/dimensions/algebra.rs` | 1 | 8 |  | FC-131, FC-136 | Length times length gives area; length plus time fails |
| FC-180 | `src/calendar/business/editions.rs` | 1 | 8 |  | FC-135, FC-142 | Friday can be nonworking in one edition and working in another |
| FC-199 | `src/jurisdiction/identity/authority.rs` | 1 | 5 |  | FC-135 | Renamed authority retains identity |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | 1 | 8 |  | FC-142 | Later correction excluded from earlier as-known query |
| FC-221 | `src/classification/schemes/identity.rs` | 1 | 5 |  | FC-135, FC-140 | Same code in two editions may differ |
| FC-227 | `src/standards/identity/issuers.rs` | 1 | 5 |  | FC-135 | Renamed issuer retains ID |
| FC-244 | `src/internationalisation/locale/identity.rs` | 1 | 5 |  | FC-135 | Missing locale fails absent explicit fallback |
| FC-254 | `src/commodities/delivery/reference.rs` | 1 | 8 |  | FC-135, FC-142 | Different delivery locations remain distinct |
| FC-260 | `src/commodities/identity/registry.rs` | 1 | 5 |  | FC-135 | Same name different grades not merged |
| FC-266 | `src/commodities/quantity/basis.rs` | 1 | 13 |  | FC-132, FC-176 | Wet mass cannot silently become dry mass |
| FC-273 | `src/contracts/identity/revisions.rs` | 1 | 5 |  | FC-135, FC-140 | Same contract retains multiple revisions |
| FC-275 | `src/contracts/terms/consideration.rs` | 1 | 13 |  | FC-125, FC-176 | Noncash consideration remains noncash |
| FC-285 | `src/financial_instruments/identity/registry.rs` | 1 | 5 |  | FC-135 | Reused ticker not merged |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | 1 | 16 |  | FC-125, FC-190, FC-274 | Unresolved coupon not zero |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | 1 | 16 |  | FC-125, FC-274 | Guarantee not automatically paid |
| FC-290 | `src/financial_instruments/terms/debt.rs` | 1 | 16 |  | FC-190, FC-274 | Floating coupon without fixing unresolved |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | 1 | 16 |  | FC-132, FC-274 | Option payoff at strike exactly zero |
| FC-297 | `src/economic_events/evidence/provenance.rs` | 1 | 9 |  | FC-115 | Conflicting observations retained |
| FC-301 | `src/economic_events/identity/occurrence.rs` | 1 | 5 |  | FC-135 | Two identical amounts may be distinct occurrences |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | 1 | 10 |  | FC-220 | New kind extensible without hardcoded enum |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | 1 | 8 |  | FC-142 | Late recording preserves effective date |
| FC-314 | `src/financial_math/rates/conventions.rs` | 1 | 12 |  | FC-132, FC-190 | Zero rate converts exactly to zero |
| FC-317 | `src/financial_math/results/quantisation.rs` | 1 | 9 |  | FC-124, FC-134 | Half-even tie resolves only with sufficient evidence |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | 1 | 8 |  | FC-128 | Linear payoff slope exact away from kink |
| FC-329 | `src/statistics/descriptive/moments.rs` | 1 | 8 |  | FC-008, FC-111 | Population variance of 1 and 3 equals 1 |
| FC-339 | `src/statistics/probability/weights.rs` | 1 | 3 |  | FC-008 | Weights 1/3 and 2/3 sum exactly to one |
| FC-341 | `src/statistics/ranking/quantiles.rs` | 1 | 4 |  | FC-021 | Median of 1 and 3 under midpoint convention is 2 |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | 1 | 4 |  | FC-131 | Same seed and stream reproduce draws independent of partition |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | 1 | 8 |  | FC-128 | Coverage outside zero to one rejected |
| FC-348 | `src/actuarial/assumptions/editions.rs` | 1 | 12 |  | FC-140, FC-190 | Revised mortality retains earlier valuation basis |
| FC-370 | `src/market_data/observations/identity.rs` | 1 | 19 |  | FC-135, FC-286 | Two providers quoting same price remain distinct |
| FC-372 | `src/market_data/observations/time.rs` | 1 | 12 |  | FC-142, FC-190 | Late publication excluded from earlier as-known query |
| FC-376 | `src/market_data/quotes/normalisation.rs` | 1 | 13 |  | FC-132, FC-167, FC-176 | Bid 99 ask 101 preserved separately |
| FC-387 | `src/valuation/inputs/evidence.rs` | 1 | 24 |  | FC-167, FC-176, FC-190, FC-369 | Missing discount rate fails rather than zero |
| FC-393 | `src/valuation/methods/registry.rs` | 1 | 13 |  | FC-135, FC-140, FC-229 | Unknown method fails explicitly |
| FC-398 | `src/valuation/results/quantisation.rs` | 1 | 10 |  | FC-125, FC-134 | Interval straddling rounding boundary remains unresolved |
| FC-401 | `COMMON-DESIGN.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |
| FC-402 | `Cargo.toml` | 1 | 1 |  |  | Cargo metadata and locked builds resolve approved targets; no duplicate test registration |
| FC-403 | `benches/accumulation.rs` | 1 | 1 |  |  | partitioned exact sums equal serial sum; failed update preserves prior state |
| FC-404 | `benches/allocation.rs` | 1 | 1 |  |  | signed allocation conserves exact total; deterministic residual tie handling |
| FC-405 | `benches/encoding.rs` | 1 | 1 |  |  | duplicate fields reject; null, absent and zero remain distinct |
| FC-406 | `benches/hashing.rs` | 1 | 1 |  |  | chunked and single-pass digest agree for same bytes |
| FC-407 | `benches/identifiers.rs` | 1 | 1 |  |  | same local ID in different namespaces remains distinct |
| FC-408 | `benches/monetary.rs` | 1 | 1 |  |  | USD plus EUR rejects; 0.0000001 preserved internally |
| FC-409 | `benches/numerical.rs` | 1 | 1 |  |  | solver convergence bounds verified; nonconvergence reported |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval |
| FC-416 | `test_vectors/arithmetic/vectors.json` | 1 | 1 |  |  | 0.1 + 0.2 equals 0.3; division by zero fails |
| FC-417 | `test_vectors/compatibility/vectors.json` | 1 | 1 |  |  | historical bytes remain unchanged; unknown edition rejects |
| FC-418 | `test_vectors/cryptographic/vectors.json` | 1 | 1 |  |  | known digest vectors match independent oracle; unknown algorithm rejects |
| FC-420 | `test_vectors/monetary/vectors.json` | 1 | 1 |  |  | USD plus EUR rejects; 0.0000001 preserved internally |
| FC-421 | `test_vectors/temporal/vectors.json` | 1 | 1 |  |  | adjacent half-open intervals do not double count; ambiguous local time rejects |
| FC-422 | `tests/allocation/cases.rs` | 1 | 1 |  |  | signed allocation conserves exact total; deterministic residual tie handling |
| FC-423 | `tests/arithmetic/cases.rs` | 1 | 1 |  |  | 0.1 + 0.2 equals 0.3; division by zero fails |
| FC-424 | `tests/compatibility/cases.rs` | 1 | 1 |  |  | historical bytes remain unchanged; unknown edition rejects |
| FC-425 | `tests/concurrency/cases.rs` | 1 | 1 |  |  | failed concurrent update cannot publish partial state; partition sums equal exact serial sum |
| FC-427 | `tests/conformance/cases.rs` | 1 | 1 |  |  | missing or duplicate case ID blocks coverage |
| FC-429 | `tests/cryptography/cases.rs` | 1 | 1 |  |  | known digest vectors match independent oracle; interrupted stream has no final digest |
| FC-430 | `tests/determinism/cases.rs` | 1 | 1 |  |  | pinned input and edition produce identical canonical bytes across targets |
| FC-431 | `tests/encoding/cases.rs` | 1 | 1 |  |  | duplicate fields reject; null, absent and zero remain distinct |
| FC-432 | `tests/identifiers/cases.rs` | 1 | 1 |  |  | same local ID in different namespaces remains distinct |
| FC-433 | `tests/monetary/cases.rs` | 1 | 1 |  |  | USD plus EUR rejects; 0.0000001 preserved internally |
| FC-434 | `tests/precision/cases.rs` | 1 | 1 |  |  | 1/3 remains rational or explicitly bounded; no silent rounding |
| FC-435 | `tests/properties/cases.rs` | 1 | 1 |  |  | exact associativity and allocation conservation; no approximate associativity assumption |
| FC-436 | `tests/resource_limits/cases.rs` | 1 | 1 |  |  | huge exponent under small budget rejects before expansion; cancellation leaves no success |
| FC-439 | `tests/temporal/cases.rs` | 1 | 1 |  |  | adjacent half-open intervals do not double count; ambiguous local time rejects |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational |
| FC-441 | `test_vectors/currency/vectors.json` | 1 | 1 |  |  | historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational |
| FC-442 | `tests/currency/contracts.rs` | 1 | 1 |  |  | historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; call at strike returns zero; missing fixing remains unresolved |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | 1 | 1 |  |  | call at strike returns zero; missing fixing remains unresolved |
| FC-445 | `tests/financial_instruments/contracts.rs` | 1 | 1 |  |  | call at strike returns zero; missing fixing remains unresolved |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; 1 metre equals 100 centimetres; incompatible dimensions reject |
| FC-447 | `test_vectors/units/vectors.json` | 1 | 1 |  |  | 1 metre equals 100 centimetres; incompatible dimensions reject |
| FC-448 | `tests/units/contracts.rs` | 1 | 1 |  |  | 1 metre equals 100 centimetres; incompatible dimensions reject |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; wet-to-dry conversion without moisture evidence rejects |
| FC-450 | `test_vectors/commodities/vectors.json` | 1 | 1 |  |  | wet-to-dry conversion without moisture evidence rejects |
| FC-451 | `tests/commodities/contracts.rs` | 1 | 1 |  |  | wet-to-dry conversion without moisture evidence rejects |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; overlapping authority claims remain distinct; historical as-known query unchanged |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | 1 | 1 |  |  | overlapping authority claims remain distinct; historical as-known query unchanged |
| FC-454 | `tests/jurisdiction/contracts.rs` | 1 | 1 |  |  | overlapping authority claims remain distinct; historical as-known query unchanged |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; 1900 leap day rejects; ACT/365F one day equals 1/365 |
| FC-456 | `test_vectors/calendar/vectors.json` | 1 | 1 |  |  | 1900 leap day rejects; ACT/365F one day equals 1/365 |
| FC-457 | `tests/calendar/contracts.rs` | 1 | 1 |  |  | 1900 leap day rejects; ACT/365F one day equals 1/365 |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; code 001 preserves zeros; cyclic hierarchy rejects |
| FC-459 | `test_vectors/classification/vectors.json` | 1 | 1 |  |  | code 001 preserves zeros; cyclic hierarchy rejects |
| FC-460 | `tests/classification/contracts.rs` | 1 | 1 |  |  | code 001 preserves zeros; cyclic hierarchy rejects |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; partial supersession retains unaffected provision |
| FC-462 | `test_vectors/standards/vectors.json` | 1 | 1 |  |  | partial supersession retains unaffected provision |
| FC-463 | `tests/standards/contracts.rs` | 1 | 1 |  |  | partial supersession retains unaffected provision |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view |
| FC-465 | `test_vectors/market_data/vectors.json` | 1 | 1 |  |  | bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view |
| FC-466 | `tests/market_data/contracts.rs` | 1 | 1 |  |  | bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved |
| FC-468 | `test_vectors/valuation/vectors.json` | 1 | 1 |  |  | 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved |
| FC-469 | `tests/valuation/contracts.rs` | 1 | 1 |  |  | 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; zero rate factor equals 1; multiple IRR roots not silently collapsed |
| FC-471 | `test_vectors/financial_math/vectors.json` | 1 | 1 |  |  | zero rate factor equals 1; multiple IRR roots not silently collapsed |
| FC-472 | `tests/financial_math/contracts.rs` | 1 | 1 |  |  | zero rate factor equals 1; multiple IRR roots not silently collapsed |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; certain survival reduces to ordinary annuity; invalid probability rejects |
| FC-474 | `test_vectors/actuarial/vectors.json` | 1 | 1 |  |  | certain survival reduces to ordinary annuity; invalid probability rejects |
| FC-475 | `tests/actuarial/contracts.rs` | 1 | 1 |  |  | certain survival reduces to ordinary annuity; invalid probability rejects |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects |
| FC-477 | `test_vectors/economic_events/vectors.json` | 1 | 1 |  |  | equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects |
| FC-478 | `tests/economic_events/contracts.rs` | 1 | 1 |  |  | equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; unknown condition does not activate obligation; original revision retained |
| FC-480 | `test_vectors/contracts/vectors.json` | 1 | 1 |  |  | unknown condition does not activate obligation; original revision retained |
| FC-481 | `tests/contracts/contracts.rs` | 1 | 1 |  |  | unknown condition does not activate obligation; original revision retained |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; population variance of 1 and 3 equals 1; empty sample rejects |
| FC-483 | `test_vectors/statistics/vectors.json` | 1 | 1 |  |  | population variance of 1 and 3 equals 1; empty sample rejects |
| FC-484 | `tests/statistics/contracts.rs` | 1 | 1 |  |  | population variance of 1 and 3 equals 1; empty sample rejects |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | 1 | 1 |  |  | Document exists in archive; SHA-256 verified; normative changes traceable; ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged |
| FC-486 | `test_vectors/internationalisation/vectors.json` | 1 | 1 |  |  | ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged |
| FC-487 | `tests/internationalisation/contracts.rs` | 1 | 1 |  |  | ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged |
| FC-001 | `src/numeric/decimal/representation.rs` | 2 | 2 | FC-006 |  | Equal values with different scales compare equal; huge coefficient survives. |
| FC-007 | `src/numeric/integer/conversion.rs` | 2 | 2 | FC-006 |  | Negative to unsigned fails. |
| FC-008 | `src/numeric/fractions/rational.rs` | 2 | 2 | FC-006 |  | 2/6 equals 1/3; zero denominator rejected. |
| FC-011 | `src/numeric/precision/context.rs` | 2 | 2 | FC-015 |  | Concurrent contexts cannot change each other. |
| FC-014 | `src/numeric/precision/scale.rs` | 2 | 2 | FC-006 |  | Extreme scale difference fails explicitly. |
| FC-016 | `src/numeric/rounding/quantization.rs` | 2 | 2 | FC-015 |  | Negative ties obey selected mode. |
| FC-044 | `src/foundation/invariants.rs` | 2 | 2 | FC-052 |  | One failed predicate cannot yield success. |
| FC-045 | `src/foundation/capabilities.rs` | 2 | 4 | FC-043 |  | Reject unsupported exact conversion instead of rounding. |
| FC-053 | `src/primitives/identifiers/representation.rs` | 2 | 2 | FC-049 |  | Same bytes in two namespaces remain distinct. |
| FC-054 | `src/primitives/identifiers/namespace.rs` | 2 | 2 | FC-052 |  | Book identifier cannot authorize access. |
| FC-058 | `src/primitives/versions/representation.rs` | 2 | 2 | FC-049 |  | Reject negative version component where unsigned required. |
| FC-061 | `src/primitives/sequences/representation.rs` | 2 | 2 | FC-049 |  | Different scopes remain distinct. |
| FC-064 | `src/primitives/ranges/bounds.rs` | 2 | 2 | FC-049 |  | Unbounded lower endpoint differs from zero. |
| FC-067 | `src/primitives/values/presence.rs` | 2 | 2 | FC-049 |  | Unknown amount not replaced with zero. |
| FC-068 | `src/primitives/values/typed_value.rs` | 2 | 4 | FC-042 |  | Generic wrapper cannot manufacture validated Money. |
| FC-070 | `src/accumulation/incremental.rs` | 2 | 5 | FC-069 |  | Rejected currency input leaves total unchanged. |
| FC-072 | `src/accumulation/merge.rs` | 2 | 5 | FC-069 |  | Different partitionings yield identical exact total. |
| FC-074 | `src/accumulation/signed_movement.rs` | 2 | 5 | FC-069 |  | Net zero does not prove valid double entry. |
| FC-075 | `src/temporal/civil_date.rs` | 2 | 2 | FC-051 |  | Reject February 30 in Gregorian calendar. |
| FC-076 | `src/temporal/instant.rs` | 2 | 2 | FC-051 |  | Equal instants do not establish transaction identity. |
| FC-078 | `src/temporal/offset.rs` | 2 | 2 | FC-051 |  | Same offset does not imply same zone. |
| FC-084 | `src/cryptography/digest/algorithm.rs` | 2 | 2 | FC-047 |  | Unknown algorithm cannot fall back to SHA-256. |
| FC-090 | `src/encoding/binary/base64.rs` | 2 | 2 | FC-049 |  | Reject noncanonical padding in strict mode. |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | 2 | 2 | FC-049 |  | 00ff round trips exactly. |
| FC-094 | `src/encoding/canonical/ordering.rs` | 2 | 2 | FC-052 |  | Input permutation gives identical order. |
| FC-095 | `src/encoding/canonical/text.rs` | 2 | 2 | FC-049 |  | Distinct composed and decomposed forms remain distinct unless policy explicitly normalizes. |
| FC-102 | `src/validation/resource_budget.rs` | 2 | 2 | FC-050 |  | Exhausted budget returns failure not truncated result. |
| FC-103 | `src/validation/text.rs` | 2 | 2 | FC-049 |  | Unexpected trailing character rejected. |
| FC-120 | `src/errors/mod.rs` | 2 | 2 | FC-046, FC-047, FC-048, FC-049, FC-050, FC-051, FC-052 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-148 | `src/document_money.rs` | 2 | 2 | FC-408 |  | Excess precision retained internally |
| FC-153 | `src/money.rs` | 2 | 2 | FC-408 |  | 0.1 plus 0.2 exactly 0.3 |
| FC-160 | `src/currency/conversion/rates.rs` | 2 | 9 | FC-166 | FC-130 | 2 target per source converts 3 to 6, inverse only explicitly |
| FC-161 | `src/currency/conversion/redenomination.rs` | 2 | 9 | FC-166 | FC-130 | 1000 old to 1 new preserves original 1000 record |
| FC-164 | `src/currency/denomination/subdivision.rs` | 2 | 9 | FC-166 | FC-130 | 1 major = 12 minor is valid |
| FC-165 | `src/currency/identity/mod.rs` | 2 | 9 | FC-166 |  | Compile checks resolve each child once and reject private imports |
| FC-169 | `src/units/conversion/contextual.rs` | 2 | 9 | FC-172 | FC-130 | Litres to kilograms fails without density |
| FC-173 | `src/units/dimensions/mod.rs` | 2 | 9 | FC-172 |  | Compile checks resolve each child once and reject private imports |
| FC-175 | `src/units/identity/registry.rs` | 2 | 9 | FC-172 | FC-135 | US and imperial gallon resolve separately |
| FC-177 | `src/units/quantities/allocation.rs` | 2 | 9 | FC-172 |  | Three shares of 1 metre sum to exactly 1 metre |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | 2 | 9 | FC-199, FC-206 |  | Repealed instrument remains historically addressable |
| FC-200 | `src/jurisdiction/identity/mod.rs` | 2 | 6 | FC-199 |  | Compile checks resolve each child once and reject private imports |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | 2 | 9 | FC-206 | FC-135 | Disputed territory retains competing claims |
| FC-207 | `src/jurisdiction/validity/mod.rs` | 2 | 9 | FC-206 |  | Compile checks resolve each child once and reject private imports |
| FC-210 | `src/classification/concepts/hierarchy.rs` | 2 | 6 | FC-221 |  | Diamond hierarchy valid; self-parent rejected |
| FC-213 | `src/classification/extensions/namespaces.rs` | 2 | 6 | FC-221 |  | Two owners may reuse local code without collision |
| FC-215 | `src/classification/history/retirement.rs` | 2 | 6 | FC-221 |  | Split successor requires explicit mapping |
| FC-216 | `src/classification/labels/localisation.rs` | 2 | 6 | FC-221, FC-244 |  | Two concepts may share label |
| FC-218 | `src/classification/mappings/crosswalk.rs` | 2 | 6 | FC-221 |  | One-to-many mapping cannot silently choose first |
| FC-222 | `src/classification/schemes/mod.rs` | 2 | 6 | FC-221 |  | Compile checks resolve each child once and reject private imports |
| FC-226 | `src/standards/editions/validity.rs` | 2 | 8 | FC-227 | FC-142 | Published future edition not yet effective |
| FC-228 | `src/standards/identity/mod.rs` | 2 | 6 | FC-227 |  | Compile checks resolve each child once and reject private imports |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | 2 | 6 | FC-244 |  | Old grouping rules reproduce original presentation |
| FC-243 | `src/internationalisation/dates/presentation.rs` | 2 | 6 | FC-244 | FC-183 | Same date displays differently without changing value |
| FC-245 | `src/internationalisation/locale/mod.rs` | 2 | 6 | FC-244 |  | Compile checks resolve each child once and reject private imports |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | 2 | 6 | FC-244 | FC-134 | 0.0000001 retained despite shorter display |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | 2 | 6 | FC-244 | FC-002 | 1,234 requires explicit locale |
| FC-250 | `src/internationalisation/text/direction.rs` | 2 | 6 | FC-244 |  | Mixed RTL and numeric identifier preserves logical order |
| FC-253 | `src/commodities/delivery/mod.rs` | 2 | 9 | FC-254 |  | Compile checks resolve each child once and reject private imports |
| FC-256 | `src/commodities/grades/specifications.rs` | 2 | 13 | FC-260 | FC-176 | Changed grade thresholds retain old edition |
| FC-257 | `src/commodities/history/mapping.rs` | 2 | 6 | FC-260 |  | Reused code resolves only with evidence |
| FC-259 | `src/commodities/identity/mod.rs` | 2 | 6 | FC-260 |  | Compile checks resolve each child once and reject private imports |
| FC-267 | `src/commodities/quantity/mod.rs` | 2 | 14 | FC-266 |  | Compile checks resolve each child once and reject private imports |
| FC-268 | `src/contracts/amendments/lineage.rs` | 2 | 6 | FC-273 |  | Backdated amendment preserves earlier knowledge |
| FC-271 | `src/contracts/evidence/validation.rs` | 2 | 9 | FC-273 | FC-115 | Matching digest alone cannot establish consent |
| FC-272 | `src/contracts/identity/mod.rs` | 2 | 6 | FC-273 |  | Compile checks resolve each child once and reject private imports |
| FC-276 | `src/contracts/terms/contingencies.rs` | 2 | 6 | FC-273 |  | Unknown trigger cannot activate payment |
| FC-278 | `src/contracts/terms/rights.rs` | 2 | 6 | FC-273 |  | Right and obligation retain distinct directions |
| FC-279 | `src/contracts/terms/schedules.rs` | 2 | 12 | FC-273 | FC-190 | Holiday adjustment uses pinned calendar |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | 2 | 10 | FC-285 | FC-220 | Multiple candidates remain visible |
| FC-283 | `src/financial_instruments/history/revisions.rs` | 2 | 6 | FC-285 |  | Earlier as-known terms remain reproducible |
| FC-284 | `src/financial_instruments/identity/mod.rs` | 2 | 6 | FC-285 |  | Compile checks resolve each child once and reject private imports |
| FC-288 | `src/financial_instruments/terms/collective.rs` | 2 | 16 | FC-285 | FC-274 | Redemption restriction retained |
| FC-292 | `src/financial_instruments/terms/equity.rs` | 2 | 16 | FC-285 | FC-274 | Preferred and ordinary rights distinct |
| FC-295 | `src/economic_events/effects/references.rs` | 2 | 6 | FC-301 |  | Proposed effect not committed |
| FC-296 | `src/economic_events/evidence/mod.rs` | 2 | 10 | FC-297 |  | Compile checks resolve each child once and reject private imports |
| FC-299 | `src/economic_events/facts/resources.rs` | 2 | 13 | FC-301 | FC-176 | Physical movement not automatically expense |
| FC-300 | `src/economic_events/identity/mod.rs` | 2 | 6 | FC-301 |  | Compile checks resolve each child once and reject private imports |
| FC-303 | `src/economic_events/relationships/causality.rs` | 2 | 6 | FC-301 |  | Later observation may describe earlier cause |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | 2 | 11 | FC-305 |  | Compile checks resolve each child once and reject private imports |
| FC-307 | `src/economic_events/temporal/mod.rs` | 2 | 9 | FC-308 |  | Compile checks resolve each child once and reject private imports |
| FC-311 | `src/financial_math/curves/interpolation.rs` | 2 | 13 | FC-314 | FC-021 | Exact knot query returns original value |
| FC-315 | `src/financial_math/rates/mod.rs` | 2 | 13 | FC-314 |  | Compile checks resolve each child once and reject private imports |
| FC-316 | `src/financial_math/results/mod.rs` | 2 | 10 | FC-317 |  | Compile checks resolve each child once and reject private imports |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | 2 | 13 | FC-314 | FC-125, FC-190 | Zero-interest equal principal schedule conserves principal |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | 2 | 9 | FC-320 |  | Compile checks resolve each child once and reject private imports |
| FC-324 | `src/financial_math/time_value/discounting.rs` | 2 | 13 | FC-314 | FC-023 | Zero rate yields factor one |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | 2 | 8 | FC-339 | FC-111 | Equal weights on 2 and 4 yield 3 |
| FC-328 | `src/statistics/descriptive/mod.rs` | 2 | 9 | FC-329 |  | Compile checks resolve each child once and reject private imports |
| FC-330 | `src/statistics/distributions/continuous.rs` | 2 | 8 | FC-339 | FC-128 | CDF bounds remain within zero and one |
| FC-331 | `src/statistics/distributions/discrete.rs` | 2 | 4 | FC-339 | FC-008 | Fair two-outcome mass is 1/2 each |
| FC-334 | `src/statistics/estimation/regression.rs` | 2 | 9 | FC-329 | FC-022 | Constant predictor with intercept reports rank deficiency |
| FC-338 | `src/statistics/probability/mod.rs` | 2 | 4 | FC-339 |  | Compile checks resolve each child once and reject private imports |
| FC-340 | `src/statistics/ranking/mod.rs` | 2 | 5 | FC-341 |  | Compile checks resolve each child once and reject private imports |
| FC-342 | `src/statistics/sampling/mod.rs` | 2 | 5 | FC-343 |  | Compile checks resolve each child once and reject private imports |
| FC-345 | `src/statistics/uncertainty/mod.rs` | 2 | 9 | FC-344 |  | Compile checks resolve each child once and reject private imports |
| FC-349 | `src/actuarial/assumptions/mod.rs` | 2 | 13 | FC-348 |  | Compile checks resolve each child once and reject private imports |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | 2 | 15 | FC-348 | FC-337 | Zero exposure yields undefined rate not zero |
| FC-355 | `src/actuarial/life_tables/validation.rs` | 2 | 13 | FC-348 |  | qx greater than one rejected |
| FC-364 | `src/market_data/curves/observations.rs` | 2 | 20 | FC-370, FC-376 |  | Duplicate maturity with conflicting values is unresolved |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | 2 | 13 | FC-372 | FC-167 | Market quote alone cannot become approved posting rate |
| FC-371 | `src/market_data/observations/mod.rs` | 2 | 20 | FC-370, FC-372 |  | Compile checks resolve each child once and reject private imports |
| FC-373 | `src/market_data/quality/eligibility.rs` | 2 | 14 | FC-372, FC-376 |  | Expired quote rejected under supplied policy |
| FC-375 | `src/market_data/quotes/mod.rs` | 2 | 14 | FC-376 |  | Compile checks resolve each child once and reject private imports |
| FC-380 | `src/market_data/series/revisions.rs` | 2 | 20 | FC-370, FC-372 |  | Earlier as-known query returns earlier revision |
| FC-381 | `src/valuation/approaches/cost.rs` | 2 | 25 | FC-387 | FC-125, FC-176 | Cost 100 less qualified adjustment 20 equals 80 |
| FC-382 | `src/valuation/approaches/income.rs` | 2 | 25 | FC-387 |  | 100 at factor 4/5 yields 80 |
| FC-383 | `src/valuation/approaches/market.rs` | 2 | 25 | FC-387 | FC-369 | Unqualified comparable excluded with reason |
| FC-386 | `src/valuation/history/reproduction.rs` | 2 | 25 | FC-387, FC-393 | FC-118 | Later quote cannot change pinned historical result |
| FC-388 | `src/valuation/inputs/mod.rs` | 2 | 25 | FC-387 |  | Compile checks resolve each child once and reject private imports |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | 2 | 25 | FC-387 | FC-229 | Significant unobservable input cannot be labelled observable solely by other inputs |
| FC-392 | `src/valuation/methods/mod.rs` | 2 | 14 | FC-393 |  | Compile checks resolve each child once and reject private imports |
| FC-396 | `src/valuation/pricing/options.rs` | 2 | 25 | FC-387 | FC-286, FC-337 | At expiry call payoff equals max(spot-strike,0) |
| FC-397 | `src/valuation/results/mod.rs` | 2 | 11 | FC-398 |  | Compile checks resolve each child once and reject private imports |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | 2 | 15 | FC-393 | FC-337 | Linear model slope reproduces exact coefficient |
| FC-411 | `examples/exact_money.rs` | 2 | 2 | FC-414 |  | 0.1 plus 0.2 equals 0.3; cross-currency addition rejects |
| FC-419 | `test_vectors/manifest.json` | 2 | 2 | FC-410 |  | Reject omitted, duplicate or altered dataset |
| FC-426 | `tests/conformance.rs` | 2 | 2 | FC-410 |  | Enumerate every foundational group and reject missing cases |
| FC-428 | `tests/cross_component.rs` | 2 | 2 | FC-410 |  | Currency conversion and temporal discounting preserve exact evidence and reject incompatible inputs |
| FC-437 | `tests/secret.rs` | 2 | 2 | FC-415 |  | Synthetic marker absent from error/debug output where confidentiality required |
| FC-438 | `tests/specialists.rs` | 2 | 2 | FC-410 |  | All sixteen groups discovered and executed |
| FC-002 | `src/numeric/decimal/parsing.rs` | 3 | 3 | FC-001 |  | Reject NaN, infinity and ambiguous separators. |
| FC-003 | `src/numeric/decimal/comparison.rs` | 3 | 3 | FC-001 |  | Compare negative values and unequal scales without rounding. |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | 3 | 3 | FC-008 |  | 1/3 remains rational; 0.1+0.2 equals 0.3. |
| FC-005 | `src/numeric/decimal/canonical.rs` | 3 | 3 | FC-001 |  | Negative zero and trailing zeros normalize under same version. |
| FC-009 | `src/numeric/fractions/ratio.rs` | 3 | 3 | FC-008 |  | 0/0 is not zero. |
| FC-012 | `src/numeric/precision/exactness.rs` | 3 | 3 | FC-011 |  | Rounded 1/3 never marked exact. |
| FC-013 | `src/numeric/precision/representability.rs` | 3 | 3 | FC-008 |  | 1/8 terminates; 1/3 does not. |
| FC-017 | `src/numeric/rounding/residual.rs` | 3 | 3 | FC-008 |  | Residual reconstructs original 1/3 exactly. |
| FC-021 | `src/numeric/approximation/interpolation.rs` | 3 | 3 | FC-008 |  | Linear midpoint exact; duplicate abscissa rejected. |
| FC-024 | `src/monetary/representation/amount.rs` | 3 | 3 | FC-001 |  | More than six fractional places retained internally. |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | 3 | 3 | FC-008 |  | Multiply 0.01 by 1/3 retains exact intermediate. |
| FC-031 | `src/monetary/arithmetic/division.rs` | 3 | 3 | FC-008 |  | Division by zero typed failure. |
| FC-034 | `src/monetary/conversion/quantized.rs` | 3 | 3 | FC-016 |  | Six-place boundary rejects or explicitly quantizes per version. |
| FC-041 | `src/monetary/validation/scale.rs` | 3 | 3 | FC-014 |  | Trailing zero accepted if lossless; nonzero excess rejected. |
| FC-055 | `src/primitives/identifiers/parsing.rs` | 3 | 3 | FC-053 |  | Reject trailing unexpected bytes. |
| FC-056 | `src/primitives/identifiers/validation.rs` | 3 | 3 | FC-054 |  | Structurally valid unknown account is not verified existent. |
| FC-057 | `src/primitives/identifiers/generation.rs` | 3 | 3 | FC-053 |  | Repeated supplied entropy cannot guarantee uniqueness. |
| FC-059 | `src/primitives/versions/comparison.rs` | 3 | 3 | FC-058 |  | Opaque revision cannot be compared numerically. |
| FC-060 | `src/primitives/versions/progression.rs` | 3 | 3 | FC-058 |  | Maximum bounded version fails on increment. |
| FC-062 | `src/primitives/sequences/progression.rs` | 3 | 3 | FC-061 |  | Concurrent callers may propose same successor; DB resolves. |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | 3 | 3 | FC-061 |  | Maximum bounded sequence never wraps to genesis. |
| FC-065 | `src/primitives/ranges/intervals.rs` | 3 | 3 | FC-064 |  | Adjacent half-open intervals do not overlap. |
| FC-066 | `src/primitives/values/comparison.rs` | 3 | 5 | FC-068 |  | USD and EUR cannot be ordered as amounts. |
| FC-071 | `src/accumulation/keyed.rs` | 3 | 6 | FC-070 |  | Identical account labels in different scopes remain separate. |
| FC-080 | `src/temporal/parsing.rs` | 3 | 3 | FC-076 | FC-075 | Reject ambiguous local timestamp when instant required. |
| FC-081 | `src/temporal/clocks/contract.rs` | 3 | 4 | FC-076 | FC-077 | Wall clock cannot supply monotonic elapsed guarantee. |
| FC-085 | `src/cryptography/digest/representation.rs` | 3 | 3 | FC-084 |  | Equal bytes under distinct algorithms are not equal digests. |
| FC-093 | `src/encoding/canonical/integer.rs` | 3 | 3 | FC-007 |  | Negative one differs from positive one. |
| FC-097 | `src/encoding/structured/presence.rs` | 3 | 3 | FC-067 |  | Missing field differs from explicit null. |
| FC-100 | `src/validation/presence.rs` | 3 | 3 | FC-067 |  | Absent required amount rejected. |
| FC-109 | `src/compatibility/legacy_rounding.rs` | 3 | 3 | FC-016 |  | Tie cases reproduce declared historical mode. |
| FC-116 | `src/encoding/binary/mod.rs` | 3 | 3 | FC-091 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-121 | `src/foundation/mod.rs` | 3 | 5 | FC-042, FC-043, FC-044, FC-045 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-131 | `src/numeric/integer/mod.rs` | 3 | 3 | FC-006, FC-007 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-157 | `src/currency/compatibility/legacy.rs` | 3 | 10 | FC-160, FC-166 |  | Reused code without date fails |
| FC-159 | `src/currency/conversion/mod.rs` | 3 | 10 | FC-160, FC-161, FC-162 |  | Compile checks resolve each child once and reject private imports |
| FC-163 | `src/currency/denomination/mod.rs` | 3 | 10 | FC-164 |  | Compile checks resolve each child once and reject private imports |
| FC-168 | `src/units/conversion/affine.rs` | 3 | 10 | FC-175 | FC-130 | 0 Celsius maps to 273.15 kelvin; difference 1 maps to 1 |
| FC-170 | `src/units/conversion/linear.rs` | 3 | 10 | FC-175 | FC-130 | 1 metre to 100 centimetres and back is exact |
| FC-174 | `src/units/identity/mod.rs` | 3 | 10 | FC-175 |  | Compile checks resolve each child once and reject private imports |
| FC-178 | `src/units/quantities/mod.rs` | 3 | 10 | FC-177 |  | Compile checks resolve each child once and reject private imports |
| FC-183 | `src/calendar/civil/validation.rs` | 3 | 3 | FC-075 |  | Gregorian 1900-02-29 fails; 2000-02-29 succeeds |
| FC-192 | `src/calendar/temporal/zones.rs` | 3 | 3 | FC-076, FC-078 |  | DST overlap requires explicit choice |
| FC-193 | `src/jurisdiction/applicability/context.rs` | 3 | 10 | FC-205, FC-206 |  | Overlapping authorities remain distinct |
| FC-196 | `src/jurisdiction/authority/mod.rs` | 3 | 10 | FC-195 |  | Compile checks resolve each child once and reject private imports |
| FC-203 | `src/jurisdiction/registry/validation.rs` | 3 | 10 | FC-199, FC-205 |  | Conflicting same-edition ID fails |
| FC-204 | `src/jurisdiction/territory/mod.rs` | 3 | 10 | FC-205 |  | Compile checks resolve each child once and reject private imports |
| FC-209 | `src/classification/codes/validation.rs` | 3 | 7 | FC-215, FC-221 |  | Leading zeros preserved |
| FC-211 | `src/classification/concepts/mod.rs` | 3 | 7 | FC-210 |  | Compile checks resolve each child once and reject private imports |
| FC-212 | `src/classification/extensions/mod.rs` | 3 | 7 | FC-213 |  | Compile checks resolve each child once and reject private imports |
| FC-214 | `src/classification/history/mod.rs` | 3 | 7 | FC-215 |  | Compile checks resolve each child once and reject private imports |
| FC-217 | `src/classification/labels/mod.rs` | 3 | 7 | FC-216 |  | Compile checks resolve each child once and reject private imports |
| FC-219 | `src/classification/mappings/mod.rs` | 3 | 7 | FC-218 |  | Compile checks resolve each child once and reject private imports |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | 3 | 9 | FC-199, FC-226 |  | Different jurisdictions adopt on different dates |
| FC-225 | `src/standards/editions/mod.rs` | 3 | 9 | FC-226 |  | Compile checks resolve each child once and reject private imports |
| FC-233 | `src/standards/provisions/references.rs` | 3 | 9 | FC-226 |  | Same paragraph number in two editions distinct |
| FC-237 | `src/standards/relationships/supersession.rs` | 3 | 9 | FC-226 |  | Partial supersession retains unaffected provisions |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | 3 | 7 | FC-239 |  | Compile checks resolve each child once and reject private imports |
| FC-241 | `src/internationalisation/currency/presentation.rs` | 3 | 9 | FC-247 | FC-166 | Ambiguous dollar symbol not identity |
| FC-242 | `src/internationalisation/dates/mod.rs` | 3 | 7 | FC-243 |  | Compile checks resolve each child once and reject private imports |
| FC-248 | `src/internationalisation/numbers/mod.rs` | 3 | 7 | FC-247, FC-249 |  | Compile checks resolve each child once and reject private imports |
| FC-251 | `src/internationalisation/text/messages.rs` | 3 | 7 | FC-244, FC-247 |  | Missing amount argument fails rather than displaying zero |
| FC-255 | `src/commodities/grades/mod.rs` | 3 | 14 | FC-256 |  | Compile checks resolve each child once and reject private imports |
| FC-258 | `src/commodities/history/mod.rs` | 3 | 7 | FC-257 |  | Compile checks resolve each child once and reject private imports |
| FC-263 | `src/commodities/pricing/reference.rs` | 3 | 14 | FC-254, FC-256, FC-266 |  | Price per tonne not price per kilogram |
| FC-264 | `src/commodities/quality/evidence.rs` | 3 | 14 | FC-256 | FC-176 | Missing moisture measurement remains unresolved |
| FC-269 | `src/contracts/amendments/mod.rs` | 3 | 7 | FC-268 |  | Compile checks resolve each child once and reject private imports |
| FC-270 | `src/contracts/evidence/mod.rs` | 3 | 10 | FC-271 |  | Compile checks resolve each child once and reject private imports |
| FC-277 | `src/contracts/terms/mod.rs` | 3 | 14 | FC-275, FC-276, FC-278, FC-279 |  | Compile checks resolve each child once and reject private imports |
| FC-281 | `src/financial_instruments/classification/mod.rs` | 3 | 11 | FC-280 |  | Compile checks resolve each child once and reject private imports |
| FC-282 | `src/financial_instruments/history/mod.rs` | 3 | 7 | FC-283 |  | Compile checks resolve each child once and reject private imports |
| FC-293 | `src/financial_instruments/terms/mod.rs` | 3 | 17 | FC-287, FC-288, FC-289, FC-290, FC-291, FC-292 |  | Compile checks resolve each child once and reject private imports |
| FC-294 | `src/economic_events/effects/mod.rs` | 3 | 7 | FC-295 |  | Compile checks resolve each child once and reject private imports |
| FC-298 | `src/economic_events/facts/mod.rs` | 3 | 14 | FC-299 |  | Compile checks resolve each child once and reject private imports |
| FC-304 | `src/economic_events/relationships/mod.rs` | 3 | 7 | FC-303 |  | Compile checks resolve each child once and reject private imports |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | 3 | 14 | FC-324 | FC-125, FC-190 | 100 discounted by 4/5 equals 80 |
| FC-312 | `src/financial_math/curves/mod.rs` | 3 | 14 | FC-311 |  | Compile checks resolve each child once and reject private imports |
| FC-319 | `src/financial_math/schedules/mod.rs` | 3 | 14 | FC-318 |  | Compile checks resolve each child once and reject private imports |
| FC-325 | `src/financial_math/time_value/mod.rs` | 3 | 14 | FC-324 |  | Compile checks resolve each child once and reject private imports |
| FC-326 | `src/statistics/aggregation/mod.rs` | 3 | 9 | FC-327 |  | Compile checks resolve each child once and reject private imports |
| FC-332 | `src/statistics/distributions/mod.rs` | 3 | 9 | FC-330, FC-331 |  | Compile checks resolve each child once and reject private imports |
| FC-333 | `src/statistics/estimation/mod.rs` | 3 | 10 | FC-334 |  | Compile checks resolve each child once and reject private imports |
| FC-336 | `src/statistics/forecasting/time_series.rs` | 3 | 12 | FC-334, FC-344 | FC-190 | Training cutoff excludes later observations |
| FC-353 | `src/actuarial/experience/mod.rs` | 3 | 16 | FC-352 |  | Compile checks resolve each child once and reject private imports |
| FC-354 | `src/actuarial/life_tables/mod.rs` | 3 | 14 | FC-355 |  | Compile checks resolve each child once and reject private imports |
| FC-362 | `src/actuarial/survival/transitions.rs` | 3 | 14 | FC-355 | FC-190 | Survival over two periods equals product of conditional survivals |
| FC-363 | `src/market_data/curves/mod.rs` | 3 | 21 | FC-364 |  | Compile checks resolve each child once and reject private imports |
| FC-366 | `src/market_data/datasets/portability.rs` | 3 | 21 | FC-380 | FC-113, FC-118 | Truncated dataset cannot verify |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | 3 | 14 | FC-367 |  | Compile checks resolve each child once and reject private imports |
| FC-374 | `src/market_data/quality/mod.rs` | 3 | 15 | FC-373 |  | Compile checks resolve each child once and reject private imports |
| FC-377 | `src/market_data/selection/evidence.rs` | 3 | 21 | FC-373, FC-380 |  | Equal priority conflicting quotes remain unresolved |
| FC-379 | `src/market_data/series/mod.rs` | 3 | 21 | FC-380 |  | Compile checks resolve each child once and reject private imports |
| FC-384 | `src/valuation/approaches/mod.rs` | 3 | 26 | FC-381, FC-382, FC-383 |  | Compile checks resolve each child once and reject private imports |
| FC-385 | `src/valuation/history/mod.rs` | 3 | 26 | FC-386 |  | Compile checks resolve each child once and reject private imports |
| FC-391 | `src/valuation/measurement/recoverable.rs` | 3 | 26 | FC-382, FC-383 | FC-229 | Under max rule 80 and 90 select 90 |
| FC-395 | `src/valuation/pricing/mod.rs` | 3 | 26 | FC-396 |  | Compile checks resolve each child once and reject private imports |
| FC-399 | `src/valuation/uncertainty/mod.rs` | 3 | 16 | FC-400 |  | Compile checks resolve each child once and reject private imports |
| FC-010 | `src/numeric/fractions/percentage.rs` | 4 | 4 | FC-009 |  | 1/8 converts to 12.5 percent exactly. |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | 4 | 4 | FC-003 |  | Reject inverted interval. |
| FC-025 | `src/monetary/representation/currency_amount.rs` | 4 | 4 | FC-024 |  | Same code reused historically does not imply same currency. |
| FC-026 | `src/monetary/representation/signed_amount.rs` | 4 | 4 | FC-024 |  | Negative values retained without imposing ledger side rules. |
| FC-032 | `src/monetary/conversion/exact.rs` | 4 | 4 | FC-013 |  | Reject lossy fixed-scale conversion. |
| FC-037 | `src/monetary/allocation/remainder.rs` | 4 | 4 | FC-017 |  | Permutation preserves recipient results. |
| FC-039 | `src/monetary/validation/amount.rs` | 4 | 4 | FC-024 |  | Negative amount valid as generic Money. |
| FC-079 | `src/temporal/interval.rs` | 4 | 4 | FC-065 |  | Adjacent half-open reporting windows avoid double counting. |
| FC-082 | `src/temporal/clocks/supplied.rs` | 4 | 5 | FC-081 |  | Replay produces identical observations. |
| FC-083 | `src/temporal/clocks/system.rs` | 4 | 5 | FC-081 |  | Clock rollback does not establish reversed ledger sequence. |
| FC-086 | `src/cryptography/digest/validation.rs` | 4 | 4 | FC-085 |  | Valid digest alone cannot authenticate a ledger. |
| FC-087 | `src/cryptography/hashing/sha256.rs` | 4 | 4 | FC-085 |  | Empty input matches published SHA-256 vector. |
| FC-092 | `src/encoding/canonical/decimal.rs` | 4 | 4 | FC-005 |  | Equivalent decimals encode equally under value canonical scheme. |
| FC-096 | `src/encoding/structured/extraction.rs` | 4 | 4 | FC-097 |  | Malformed amount cannot become zero. |
| FC-099 | `src/validation/numeric.rs` | 4 | 4 | FC-013 |  | Large valid amount accepted within resource budget. |
| FC-101 | `src/validation/range.rs` | 4 | 4 | FC-065 |  | Upper endpoint excluded for half-open interval. |
| FC-105 | `src/compatibility/legacy_decimal.rs` | 4 | 4 | FC-002 |  | Unknown binary approximation cannot be asserted exact original decimal. |
| FC-107 | `src/compatibility/legacy_identifier.rs` | 4 | 4 | FC-055 |  | Same legacy label across books remains distinct. |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | 4 | 4 | FC-080 |  | Unzoned timestamp cannot silently become UTC. |
| FC-111 | `src/accumulation/mod.rs` | 4 | 7 | FC-069, FC-070, FC-071, FC-072, FC-073, FC-074 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-129 | `src/numeric/decimal/mod.rs` | 4 | 4 | FC-001, FC-002, FC-003, FC-004, FC-005 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-133 | `src/numeric/precision/mod.rs` | 4 | 4 | FC-011, FC-012, FC-013, FC-014 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-134 | `src/numeric/rounding/mod.rs` | 4 | 4 | FC-015, FC-016, FC-017 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-135 | `src/primitives/identifiers/mod.rs` | 4 | 4 | FC-053, FC-054, FC-055, FC-056, FC-057 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-137 | `src/primitives/ranges/mod.rs` | 4 | 4 | FC-064, FC-065 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-138 | `src/primitives/sequences/mod.rs` | 4 | 4 | FC-061, FC-062, FC-063 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-139 | `src/primitives/values/mod.rs` | 4 | 6 | FC-066, FC-067, FC-068 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-140 | `src/primitives/versions/mod.rs` | 4 | 4 | FC-058, FC-059, FC-060 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-158 | `src/currency/compatibility/mod.rs` | 4 | 11 | FC-157 |  | Compile checks resolve each child once and reject private imports |
| FC-171 | `src/units/conversion/mod.rs` | 4 | 11 | FC-168, FC-169, FC-170 |  | Compile checks resolve each child once and reject private imports |
| FC-179 | `src/calendar/business/adjustment.rs` | 4 | 9 | FC-180, FC-183 |  | Month-end holiday with next business day next month uses preceding under modified following |
| FC-182 | `src/calendar/civil/mod.rs` | 4 | 4 | FC-183 |  | Compile checks resolve each child once and reject private imports |
| FC-184 | `src/calendar/compatibility/legacy.rs` | 4 | 4 | FC-080, FC-183 |  | 2025-02-30 rejected without rewriting input |
| FC-186 | `src/calendar/day_count/conventions.rs` | 4 | 6 | FC-183 | FC-130 | ACT/365F for one day returns 1/365 |
| FC-191 | `src/calendar/temporal/mod.rs` | 4 | 4 | FC-192 |  | Compile checks resolve each child once and reject private imports |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | 4 | 11 | FC-193 |  | Compile checks resolve each child once and reject private imports |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | 4 | 11 | FC-203 |  | Reused code without date fails |
| FC-202 | `src/jurisdiction/registry/mod.rs` | 4 | 11 | FC-203 |  | Compile checks resolve each child once and reject private imports |
| FC-208 | `src/classification/codes/mod.rs` | 4 | 8 | FC-209 |  | Compile checks resolve each child once and reject private imports |
| FC-224 | `src/standards/adoption/mod.rs` | 4 | 10 | FC-223 |  | Compile checks resolve each child once and reject private imports |
| FC-230 | `src/standards/policy/evidence.rs` | 4 | 10 | FC-223, FC-233 |  | Reference alone cannot certify compliance |
| FC-232 | `src/standards/provisions/mod.rs` | 4 | 10 | FC-233 |  | Compile checks resolve each child once and reject private imports |
| FC-235 | `src/standards/registry/validation.rs` | 4 | 10 | FC-227, FC-233 |  | Unknown issuer rejected |
| FC-236 | `src/standards/relationships/mod.rs` | 4 | 10 | FC-237 |  | Compile checks resolve each child once and reject private imports |
| FC-240 | `src/internationalisation/currency/mod.rs` | 4 | 10 | FC-241 |  | Compile checks resolve each child once and reject private imports |
| FC-252 | `src/internationalisation/text/mod.rs` | 4 | 8 | FC-250, FC-251 |  | Compile checks resolve each child once and reject private imports |
| FC-262 | `src/commodities/pricing/mod.rs` | 4 | 15 | FC-263 |  | Compile checks resolve each child once and reject private imports |
| FC-265 | `src/commodities/quality/mod.rs` | 4 | 15 | FC-264 |  | Compile checks resolve each child once and reject private imports |
| FC-274 | `src/contracts/mod.rs` | 4 | 15 | FC-269, FC-270, FC-272, FC-277 |  | Compile checks resolve each child once and reject private imports |
| FC-286 | `src/financial_instruments/mod.rs` | 4 | 18 | FC-281, FC-282, FC-284, FC-293 |  | Compile checks resolve each child once and reject private imports |
| FC-302 | `src/economic_events/mod.rs` | 4 | 15 | FC-294, FC-296, FC-298, FC-300, FC-304, FC-306, FC-307 |  | Compile checks resolve each child once and reject private imports |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | 4 | 15 | FC-310 |  | Compile checks resolve each child once and reject private imports |
| FC-322 | `src/financial_math/solvers/irr.rs` | 4 | 15 | FC-310 | FC-022 | Flows -100,230,-132 have roots 10% and 20% for equal periods |
| FC-335 | `src/statistics/forecasting/mod.rs` | 4 | 13 | FC-336 |  | Compile checks resolve each child once and reject private imports |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | 4 | 15 | FC-362 |  | Certain survival reduces to ordinary annuity |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | 4 | 16 | FC-362 | FC-125, FC-274 | Zero event probability gives zero expected benefit |
| FC-361 | `src/actuarial/survival/mod.rs` | 4 | 15 | FC-362 |  | Compile checks resolve each child once and reject private imports |
| FC-365 | `src/market_data/datasets/mod.rs` | 4 | 22 | FC-366 |  | Compile checks resolve each child once and reject private imports |
| FC-378 | `src/market_data/selection/mod.rs` | 4 | 22 | FC-377 |  | Compile checks resolve each child once and reject private imports |
| FC-390 | `src/valuation/measurement/mod.rs` | 4 | 27 | FC-389, FC-391 |  | Compile checks resolve each child once and reject private imports |
| FC-019 | `src/numeric/approximation/finite.rs` | 5 | 5 | FC-018 |  | Overflow cannot become infinity. |
| FC-020 | `src/numeric/approximation/tolerance.rs` | 5 | 5 | FC-018 |  | Zero tolerance cannot accept nonzero residual. |
| FC-023 | `src/numeric/approximation/transcendental.rs` | 5 | 5 | FC-018 |  | log(1)=0; log(0) rejected. |
| FC-035 | `src/monetary/allocation/proportional.rs` | 5 | 5 | FC-037 |  | Split 0.01 across three recipients conserves total. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | 5 | 5 | FC-025 |  | Reused code does not imply compatibility. |
| FC-088 | `src/cryptography/hashing/streaming.rs` | 5 | 5 | FC-087 |  | Interrupted stream never returns complete digest. |
| FC-098 | `src/encoding/structured/validation.rs` | 5 | 5 | FC-096 |  | Duplicate amount keys rejected. |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | 5 | 5 | FC-092 |  | 1.00 historical bytes retained separately from value 1. |
| FC-113 | `src/cryptography/digest/mod.rs` | 5 | 5 | FC-084, FC-085, FC-086 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-117 | `src/encoding/canonical/mod.rs` | 5 | 5 | FC-092, FC-093, FC-094, FC-095 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-126 | `src/monetary/representation/mod.rs` | 5 | 5 | FC-024, FC-025, FC-026 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-130 | `src/numeric/fractions/mod.rs` | 5 | 5 | FC-008, FC-009, FC-010 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-136 | `src/primitives/mod.rs` | 5 | 7 | FC-135, FC-137, FC-138, FC-139, FC-140 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-141 | `src/temporal/clocks/mod.rs` | 5 | 6 | FC-081, FC-082, FC-083 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-143 | `src/validation/mod.rs` | 5 | 5 | FC-099, FC-100, FC-101, FC-102, FC-103 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-155 | `src/numbers.rs` | 5 | 5 | FC-099 |  | 1/3 never falsely marked exact |
| FC-167 | `src/currency/mod.rs` | 5 | 12 | FC-158, FC-159, FC-163, FC-165 |  | Compile checks resolve each child once and reject private imports |
| FC-176 | `src/units/mod.rs` | 5 | 12 | FC-171, FC-173, FC-174, FC-178 |  | Compile checks resolve each child once and reject private imports |
| FC-181 | `src/calendar/business/mod.rs` | 5 | 10 | FC-179, FC-180 |  | Compile checks resolve each child once and reject private imports |
| FC-185 | `src/calendar/compatibility/mod.rs` | 5 | 5 | FC-184 |  | Compile checks resolve each child once and reject private imports |
| FC-187 | `src/calendar/day_count/mod.rs` | 5 | 7 | FC-186 |  | Compile checks resolve each child once and reject private imports |
| FC-188 | `src/calendar/intervals/boundaries.rs` | 5 | 5 | FC-079, FC-183 |  | Adjacent half-open intervals share no day |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | 5 | 12 | FC-197 |  | Compile checks resolve each child once and reject private imports |
| FC-220 | `src/classification/mod.rs` | 5 | 9 | FC-208, FC-211, FC-212, FC-214, FC-217, FC-219, FC-222 |  | Compile checks resolve each child once and reject private imports |
| FC-231 | `src/standards/policy/mod.rs` | 5 | 11 | FC-230 |  | Compile checks resolve each child once and reject private imports |
| FC-234 | `src/standards/registry/mod.rs` | 5 | 11 | FC-235 |  | Compile checks resolve each child once and reject private imports |
| FC-246 | `src/internationalisation/mod.rs` | 5 | 11 | FC-238, FC-240, FC-242, FC-245, FC-248, FC-252 |  | Compile checks resolve each child once and reject private imports |
| FC-261 | `src/commodities/mod.rs` | 5 | 16 | FC-253, FC-255, FC-258, FC-259, FC-262, FC-265, FC-267 |  | Compile checks resolve each child once and reject private imports |
| FC-323 | `src/financial_math/solvers/mod.rs` | 5 | 16 | FC-322 |  | Compile checks resolve each child once and reject private imports |
| FC-337 | `src/statistics/mod.rs` | 5 | 14 | FC-326, FC-328, FC-332, FC-333, FC-335, FC-338, FC-340, FC-342, FC-345 |  | Compile checks resolve each child once and reject private imports |
| FC-347 | `src/actuarial/annuities/mod.rs` | 5 | 16 | FC-346 |  | Compile checks resolve each child once and reject private imports |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | 5 | 17 | FC-350 |  | Compile checks resolve each child once and reject private imports |
| FC-358 | `src/actuarial/models/projection.rs` | 5 | 17 | FC-350, FC-362 |  | Absorbing death state cannot return to alive |
| FC-369 | `src/market_data/mod.rs` | 5 | 23 | FC-363, FC-365, FC-368, FC-371, FC-374, FC-375, FC-378, FC-379 |  | Compile checks resolve each child once and reject private imports |
| FC-394 | `src/valuation/mod.rs` | 5 | 28 | FC-384, FC-385, FC-388, FC-390, FC-392, FC-395, FC-397, FC-399 |  | Compile checks resolve each child once and reject private imports |
| FC-022 | `src/numeric/approximation/solvers.rs` | 6 | 6 | FC-020 |  | Nonconvergent function returns failure. |
| FC-027 | `src/monetary/arithmetic/addition.rs` | 6 | 6 | FC-040 |  | USD plus EUR rejected. |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | 6 | 6 | FC-040 |  | Smaller minus larger yields negative amount. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | 6 | 6 | FC-040 |  | Different historical identities rejected. |
| FC-036 | `src/monetary/allocation/weighted.rs` | 6 | 6 | FC-035 |  | Zero weight receives no allocation. |
| FC-089 | `src/cryptography/hashing/verification.rs` | 6 | 6 | FC-088 |  | Changed byte fails verification. |
| FC-108 | `src/compatibility/legacy_payload.rs` | 6 | 6 | FC-098 |  | Historical digest verifies original bytes only. |
| FC-119 | `src/encoding/structured/mod.rs` | 6 | 6 | FC-096, FC-097, FC-098 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-127 | `src/monetary/validation/mod.rs` | 6 | 6 | FC-039, FC-040, FC-041 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-142 | `src/temporal/mod.rs` | 6 | 7 | FC-075, FC-076, FC-077, FC-078, FC-079, FC-080, FC-141 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-189 | `src/calendar/intervals/mod.rs` | 6 | 6 | FC-188 |  | Compile checks resolve each child once and reject private imports |
| FC-201 | `src/jurisdiction/mod.rs` | 6 | 13 | FC-194, FC-196, FC-198, FC-200, FC-202, FC-204, FC-207 |  | Compile checks resolve each child once and reject private imports |
| FC-229 | `src/standards/mod.rs` | 6 | 12 | FC-224, FC-225, FC-228, FC-231, FC-232, FC-234, FC-236 |  | Compile checks resolve each child once and reject private imports |
| FC-313 | `src/financial_math/mod.rs` | 6 | 17 | FC-309, FC-312, FC-315, FC-316, FC-319, FC-321, FC-323, FC-325 |  | Compile checks resolve each child once and reject private imports |
| FC-357 | `src/actuarial/models/mod.rs` | 6 | 18 | FC-358 |  | Compile checks resolve each child once and reject private imports |
| FC-359 | `src/actuarial/results/assurance.rs` | 6 | 18 | FC-348, FC-358 |  | Changed assumption edition changes result evidence |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | 7 | 7 | FC-028 |  | One smallest nonzero residual detected. |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | 7 | 7 | FC-027 |  | One-unit shortfall rejected. |
| FC-112 | `src/compatibility/mod.rs` | 7 | 7 | FC-104, FC-105, FC-106, FC-107, FC-108, FC-109, FC-110 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-114 | `src/cryptography/hashing/mod.rs` | 7 | 7 | FC-088, FC-089 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-118 | `src/encoding/mod.rs` | 7 | 7 | FC-116, FC-117, FC-119 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-123 | `src/monetary/arithmetic/mod.rs` | 7 | 7 | FC-027, FC-028, FC-029, FC-030, FC-031 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-128 | `src/numeric/approximation/mod.rs` | 7 | 7 | FC-018, FC-019, FC-020, FC-021, FC-022, FC-023 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-190 | `src/calendar/mod.rs` | 7 | 11 | FC-181, FC-182, FC-185, FC-187, FC-189, FC-191 |  | Compile checks resolve each child once and reject private imports |
| FC-360 | `src/actuarial/results/mod.rs` | 7 | 19 | FC-359 |  | Compile checks resolve each child once and reject private imports |
| FC-115 | `src/cryptography/mod.rs` | 8 | 8 | FC-113, FC-114 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-122 | `src/monetary/allocation/mod.rs` | 8 | 8 | FC-035, FC-036, FC-037, FC-038 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-124 | `src/monetary/conversion/mod.rs` | 8 | 8 | FC-032, FC-033, FC-034 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-132 | `src/numeric/mod.rs` | 8 | 8 | FC-128, FC-129, FC-130, FC-131, FC-133, FC-134 |  | Every direct child declared exactly once; private implementation inaccessible externally |
| FC-356 | `src/actuarial/mod.rs` | 8 | 20 | FC-347, FC-349, FC-351, FC-353, FC-354, FC-357, FC-360, FC-361 |  | Compile checks resolve each child once and reject private imports |
| FC-125 | `src/monetary/mod.rs` | 9 | 9 | FC-122, FC-123, FC-124, FC-126, FC-127 |  | Every direct child declared exactly once; private implementation inaccessible externally |
## Admission
All 487 work items remain unapproved for release. The 15 numerical candidate paths remain outside the canonical work list. No source existence inferred from design paths. No reverse dependency into Ledger Core. Tests and specifications are supporting artifacts, not production imports.


## Batch 179 — Numerical and monetary work-package enrichment

See `common/rust/crates/common/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` for FC-001–041: individual implementation changes, inherited signatures, canonical acceptance and dependency routing. All proposed; no fresh source or Rust execution, no admission or gate closure.


## Batch 180 — Shared foundational work-package enrichment

See `common/rust/crates/common/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md` for FC-042–103: individual implementation changes, inherited signatures, canonical acceptance and dependency routing. All proposed; no fresh source or Rust execution, no admission or gate closure.


## Batch 181 — Compatibility and assembly enrichment

See `common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md` for FC-104–156: 7 adapters, 33 assembly contracts and 13 legacy/root contracts. Direct children checked against canonical paths. Cumulative 156/487 enriched; no fresh source, Rust execution or admission.


## Batch 182 — Reference foundation enrichment

See `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` for FC-157–207, 51 contracts (25 assembly, 26 functional). Cumulative 207/487 enriched. No fresh source or Rust execution; all admissions pending.


## Batch 183 — Classification, standards, locale and commodities enrichment

See `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` for FC-208–267, 60 contracts (31 assembly, 29 functional). Cumulative 267/487 enriched. No fresh source or Rust execution; all admissions pending.


## Batch 184 — Contracts, financial instruments and economic events enrichment

See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md` for FC-268–308, 41 contracts (18 assembly, 23 functional). Cumulative 308/487 enriched. Pinned ledger.rs inspected; no Rust execution; all admissions pending.


## Batch 185 — Financial mathematics, statistics and actuarial enrichment

See `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` for FC-309–362, 54 contracts (28 assembly, 26 functional). Cumulative 362/487 enriched. Pinned normal.rs inspected; no Rust execution; all admissions pending.


## Batch 186 — Market Data and Valuation enrichment

See `common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` for FC-363–400, 38 contracts (18 assembly, 20 functional). Cumulative 400/487 enriched. Pinned fx.rs inspected; no Rust execution; all admissions pending.


## Batch 187 — Supporting artifact enrichment

See `common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md` for FC-401–487, 87 contracts. Cumulative planned enrichment 487/487; actual execution and admission pending. Nested Rust test files require explicit harness registration and discovery evidence. No fresh repository retrieval or Rust execution.


## Batch 188 — Conditional extension work packages

See `common/rust/crates/common/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md` for 15 individually prepared conditional paths. 487 canonical packages remain unchanged in scope; 502 combined paths are proposed, not admitted. No fresh source or Rust execution; all seven gates remain open.


## Batch 189 — Collective implementation handover

See `common/rust/crates/common/assurance/COLLECTIVE-IMPLEMENTATION-HANDOVER.md` for digest-bound index of nine canonical enrichment documents and one conditional extension document, exact 487 canonical identifier/path matches and 15 disjoint candidate paths. Structural verification only; no fresh repository retrieval, Rust execution or admission.
