# PUBLIC-INTERFACE-CONTRACT

Status: proposed design; not a verified Rust API. Batch 29 qualifies FC-001–041 first. Remaining 446 require individual review.

## Controlling rules

PI-01. Export only stable semantic operations through reviewed facades; physical modules are private by default. Public reachability does not imply authorization. Do not expose mutable fields of validated values.

PI-02. Construction and deserialization must share validation. Untrusted input cannot mint validated values through unchecked constructors, default values, conversion traits or serde derives. Separate raw input from validated output.

PI-03. Exact operations use decimal, integer or rational representations. No float conversion, implicit rounding or fixed internal money scale. Approximation results carry bounds, method edition and convergence evidence; exact results cannot be manufactured from approximate values.

PI-04. Fallible operations return typed errors; no panic on untrusted input, silent saturation, default zero or partial successful result. Resource budgets and cancellation must be explicit wherever work can grow. Error diagnostics must not disclose sensitive values.

PI-05. Money has one authoritative representation. Currency-tagged and signed views do not create competing amount types or arithmetic engines. Currency identity is not a display code. Currency mismatch is rejected before arithmetic; conversion requires explicit qualified rate evidence.

PI-06. Keep historical bytes and semantic equality distinct. Canonicalization must not mutate retained evidence. Existing six-decimal journal interchange is a versioned boundary, not internal precision. Ledger-core owns financial commitment and conservation enforcement; Common supplies generic arithmetic only.

PI-07. Existing public signatures remain compatibility obligations until actual source and consumers are verified. Proposed facade exposure is not approval to break an API. No new package dependency or source deletion is authorized.

PI-08. Each exported operation needs positive, negative, boundary and resource tests; independently verify exact results or certified bounds. Validate serialization round trips and reject invalid construction through every public path. No D4 claim without executable evidence.

## Individual interface dispositions

The following entries specify semantic interfaces, not invented Rust symbol names. Public facade means a candidate for reviewed re-export; internal means no direct external export. All physical modules remain private by default.

### FC-001 — `src/numeric/decimal/representation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque decimal value; checked construction only; equality independent of representation scale.
- **Inputs:** Integer coefficient and scale
- **Outputs:** Validated decimal
- **Failure:** Unrepresentable scale or budget exhaustion
- **Acceptance counterexample:** Equal values with different scales compare equal; huge coefficient survives.

### FC-002 — `src/numeric/decimal/parsing.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Strict parse operation with explicit grammar and budget; never expose partially parsed value.
- **Inputs:** Text and explicit grammar version
- **Outputs:** Exact decimal
- **Failure:** Malformed text or exhausted budget
- **Acceptance counterexample:** Reject NaN, infinity and ambiguous separators.

### FC-003 — `src/numeric/decimal/comparison.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Value comparison; avoid scale expansion beyond budget; equality and ordering agree.
- **Inputs:** Two decimals
- **Outputs:** Ordering
- **Failure:** Resource exhaustion
- **Acceptance counterexample:** Compare negative values and unequal scales without rounding.

### FC-004 — `src/numeric/decimal/arithmetic.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Checked exact arithmetic; nonterminating division must use rational or certified approximation path.
- **Inputs:** Decimals and operation
- **Outputs:** Exact decimal or rational result
- **Failure:** Zero divisor or budget exhaustion
- **Acceptance counterexample:** 1/3 remains rational; 0.1+0.2 equals 0.3.

### FC-005 — `src/numeric/decimal/canonical.rs`

- Exposure: Internal implementation.
- Interface boundary: Canonical representation helper; preserve original historical bytes separately.
- **Inputs:** Exact decimal and version
- **Outputs:** Normalized decimal
- **Failure:** Unsupported version
- **Acceptance counterexample:** Negative zero and trailing zeros normalize under same version.

### FC-006 — `src/numeric/integer/checked.rs`

- Exposure: Internal implementation.
- Interface boundary: Checked integer operations; never expose wrapping arithmetic as exact.
- **Inputs:** Integers and operation
- **Outputs:** Exact integer or typed failure
- **Failure:** Overflow of bounded representation or budget exhaustion
- **Acceptance counterexample:** Maximum bounded integer plus one never wraps.

### FC-007 — `src/numeric/integer/conversion.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Lossless checked conversion; reject out-of-range target representation.
- **Inputs:** Integer and target representation
- **Outputs:** Converted integer
- **Failure:** Out of range
- **Acceptance counterexample:** Negative to unsigned fails.

### FC-008 — `src/numeric/fractions/rational.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque reduced rational; denominator nonzero and normalized sign.
- **Inputs:** Numerator and denominator
- **Outputs:** Normalized rational
- **Failure:** Zero denominator
- **Acceptance counterexample:** 2/6 equals 1/3; zero denominator rejected.

### FC-009 — `src/numeric/fractions/ratio.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Ratio constructor with explicit denominator; undefined ratios fail.
- **Inputs:** Comparable quantities
- **Outputs:** Rational ratio
- **Failure:** Undefined ratio or incompatible units
- **Acceptance counterexample:** 0/0 is not zero.

### FC-010 — `src/numeric/fractions/percentage.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Percentage view over ratio; explicit factor of 100, not a second numeric type.
- **Inputs:** Exact ratio or percentage
- **Outputs:** Exact converted value
- **Failure:** Invalid representation
- **Acceptance counterexample:** 1/8 converts to 12.5 percent exactly.

### FC-011 — `src/numeric/precision/context.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Validated precision context; caller supplies budget and policy; no hidden defaults.
- **Inputs:** Requested precision, rounding and budget
- **Outputs:** Validated context
- **Failure:** Unsupported policy or invalid budget
- **Acceptance counterexample:** Concurrent contexts cannot change each other.

### FC-012 — `src/numeric/precision/exactness.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Exactness evidence distinguishes exact from bounded approximate result.
- **Inputs:** Result and evidence
- **Outputs:** Exactness classification
- **Failure:** Missing error evidence
- **Acceptance counterexample:** Rounded 1/3 never marked exact.

### FC-013 — `src/numeric/precision/representability.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Representability query must distinguish unsupported target from invalid source.
- **Inputs:** Reduced rational and target scale policy
- **Outputs:** Representability result
- **Failure:** Budget exhaustion
- **Acceptance counterexample:** 1/8 terminates; 1/3 does not.

### FC-014 — `src/numeric/precision/scale.rs`

- Exposure: Internal implementation.
- Interface boundary: Checked scale manipulation; no silent exponent overflow.
- **Inputs:** Scale and requested change
- **Outputs:** Validated scale
- **Failure:** Scale overflow
- **Acceptance counterexample:** Extreme scale difference fails explicitly.

### FC-015 — `src/numeric/rounding/modes.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Versioned rounding mode vocabulary; unknown modes rejected.
- **Inputs:** Versioned mode identifier
- **Outputs:** Validated mode
- **Failure:** Unsupported mode
- **Acceptance counterexample:** Half-even and half-away distinguish 2.5.

### FC-016 — `src/numeric/rounding/quantization.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Explicit quantization returning result and residual; no implicit use in exact arithmetic.
- **Inputs:** Exact rational, quantum and mode
- **Outputs:** Rounded decimal plus residual
- **Failure:** Invalid quantum or mode
- **Acceptance counterexample:** Negative ties obey selected mode.

### FC-017 — `src/numeric/rounding/residual.rs`

- Exposure: Internal implementation.
- Interface boundary: Residual computation and conservation helper; no ledger authority.
- **Inputs:** Original and rounded value
- **Outputs:** Exact residual
- **Failure:** Incompatible representation
- **Acceptance counterexample:** Residual reconstructs original 1/3 exactly.

### FC-018 — `src/numeric/approximation/error_bounds.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Validated error interval with ordered endpoints and method evidence.
- **Inputs:** Approximate value and bounds
- **Outputs:** Validated enclosure
- **Failure:** Invalid or uncertified enclosure
- **Acceptance counterexample:** Reject inverted interval.

### FC-019 — `src/numeric/approximation/finite.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Finite approximation result with certified bound; no float-backed representation.
- **Inputs:** Candidate result and evidence
- **Outputs:** Finite typed outcome
- **Failure:** Nonconvergence or undefined domain
- **Acceptance counterexample:** Overflow cannot become infinity.

### FC-020 — `src/numeric/approximation/tolerance.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Validated tolerance; nonnegative and explicit absolute/relative semantics.
- **Inputs:** Residual bound and tolerance
- **Outputs:** Satisfied or unsatisfied
- **Failure:** Invalid tolerance
- **Acceptance counterexample:** Zero tolerance cannot accept nonzero residual.

### FC-021 — `src/numeric/approximation/interpolation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Interpolation with supplied domain and extrapolation policy; no silent extrapolation.
- **Inputs:** Ordered knots, query and method
- **Outputs:** Exact or bounded result
- **Failure:** Invalid knots or unsupported extrapolation
- **Acceptance counterexample:** Linear midpoint exact; duplicate abscissa rejected.

### FC-022 — `src/numeric/approximation/solvers.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Solver result distinguishes converged, exhausted and ambiguous roots.
- **Inputs:** Function contract, bracket, tolerance and budget
- **Outputs:** Root enclosure or failure
- **Failure:** No bracket, cancellation or exhaustion
- **Acceptance counterexample:** Nonconvergent function returns failure.

### FC-023 — `src/numeric/approximation/transcendental.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Transcendental evaluation with domain, precision and certified bounds.
- **Inputs:** Exact argument, function and precision context
- **Outputs:** Certified approximation
- **Failure:** Domain error or nonconvergence
- **Acceptance counterexample:** log(1)=0; log(0) rejected.

### FC-024 — `src/monetary/representation/amount.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque authoritative Money amount; checked construction; no duplicate representation.
- **Inputs:** Exact decimal
- **Outputs:** Money value
- **Failure:** Invalid decimal or budget exhaustion
- **Acceptance counterexample:** More than six fractional places retained internally.

### FC-025 — `src/monetary/representation/currency_amount.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Currency-tagged view referencing canonical Money and stable currency identity.
- **Inputs:** Money and currency reference
- **Outputs:** Currency-tagged amount
- **Failure:** Missing or ambiguous identity
- **Acceptance counterexample:** Same code reused historically does not imply same currency.

### FC-026 — `src/monetary/representation/signed_amount.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Signed amount semantics over canonical Money; no debit/credit authority.
- **Inputs:** Money and sign semantics
- **Outputs:** Signed amount
- **Failure:** Invalid sign encoding
- **Acceptance counterexample:** Negative values retained without imposing ledger side rules.

### FC-027 — `src/monetary/arithmetic/addition.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Checked addition with currency compatibility where tagged.
- **Inputs:** Compatible amounts
- **Outputs:** Exact sum
- **Failure:** Currency mismatch
- **Acceptance counterexample:** USD plus EUR rejected.

### FC-028 — `src/monetary/arithmetic/subtraction.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Checked subtraction with currency compatibility where tagged.
- **Inputs:** Compatible amounts
- **Outputs:** Exact difference
- **Failure:** Currency mismatch
- **Acceptance counterexample:** Smaller minus larger yields negative amount.

### FC-029 — `src/monetary/arithmetic/comparison.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Comparison rejects incompatible currency identities; no implicit FX.
- **Inputs:** Two amounts
- **Outputs:** Ordering
- **Failure:** Currency mismatch
- **Acceptance counterexample:** Different historical identities rejected.

### FC-030 — `src/monetary/arithmetic/multiplication.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Multiply by exact scalar; dimension and currency preserved.
- **Inputs:** Money and rational factor
- **Outputs:** Exact amount or rational intermediate
- **Failure:** Budget exhaustion
- **Acceptance counterexample:** Multiply 0.01 by 1/3 retains exact intermediate.

### FC-031 — `src/monetary/arithmetic/division.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Division by nonzero scalar; explicit exactness or approximation result.
- **Inputs:** Money and divisor
- **Outputs:** Exact amount intermediate or ratio
- **Failure:** Zero divisor or currency mismatch
- **Acceptance counterexample:** Division by zero typed failure.

### FC-032 — `src/monetary/conversion/exact.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Exact conversion with explicit directed evidence; no automatic rate selection.
- **Inputs:** Money and target representation
- **Outputs:** Equivalent value
- **Failure:** Nonrepresentable target
- **Acceptance counterexample:** Reject lossy fixed-scale conversion.

### FC-033 — `src/monetary/conversion/loss_detection.rs`

- Exposure: Internal implementation.
- Interface boundary: Loss detection helper; must not return rounded value as exact.
- **Inputs:** Original and candidate value
- **Outputs:** Exact loss evidence
- **Failure:** Incompatible currency
- **Acceptance counterexample:** One smallest nonzero residual detected.

### FC-034 — `src/monetary/conversion/quantized.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Authorized quantized conversion returns residual and rate evidence.
- **Inputs:** Money, quantum and mode
- **Outputs:** Amount plus residual
- **Failure:** Invalid quantum
- **Acceptance counterexample:** Six-place boundary rejects or explicitly quantizes per version.

### FC-035 — `src/monetary/allocation/proportional.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Proportional allocation with explicit target granularity and deterministic tie rule.
- **Inputs:** Amount, shares and policy
- **Outputs:** Allocation with residual evidence
- **Failure:** Invalid shares or infeasible quantum
- **Acceptance counterexample:** Split 0.01 across three recipients conserves total.

### FC-036 — `src/monetary/allocation/weighted.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Weighted allocation validates weights and denominator; no partial success.
- **Inputs:** Amount and weights
- **Outputs:** Conserved allocation
- **Failure:** All-zero weights
- **Acceptance counterexample:** Zero weight receives no allocation.

### FC-037 — `src/monetary/allocation/remainder.rs`

- Exposure: Internal implementation.
- Interface boundary: Residual assignment helper; deterministic ordering and exact conservation.
- **Inputs:** Exact shares, quantum and stable tie keys
- **Outputs:** Adjusted shares
- **Failure:** Infeasible quantum or duplicate tie keys
- **Acceptance counterexample:** Permutation preserves recipient results.

### FC-038 — `src/monetary/allocation/reconciliation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Generic allocation reconciliation predicate; not authoritative journal validation.
- **Inputs:** Original and allocated amounts
- **Outputs:** Conservation evidence
- **Failure:** Mismatch or missing share
- **Acceptance counterexample:** One-unit shortfall rejected.

### FC-039 — `src/monetary/validation/amount.rs`

- Exposure: Internal implementation.
- Interface boundary: Amount validation shared by constructors and decoders; no arbitrary business limit.
- **Inputs:** Candidate amount
- **Outputs:** Validated amount
- **Failure:** Invalid representation or budget exhaustion
- **Acceptance counterexample:** Negative amount valid as generic Money.

### FC-040 — `src/monetary/validation/currency_compatibility.rs`

- Exposure: Internal implementation.
- Interface boundary: Currency compatibility predicate uses stable identity, not code equality.
- **Inputs:** Two currency references
- **Outputs:** Compatibility evidence
- **Failure:** Different or unresolved identities
- **Acceptance counterexample:** Reused code does not imply compatibility.

### FC-041 — `src/monetary/validation/scale.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Explicit boundary scale validation; internal amount remains unchanged.
- **Inputs:** Amount and versioned boundary rule
- **Outputs:** Validated boundary result
- **Failure:** Nonzero excess fractional digits
- **Acceptance counterexample:** Trailing zero accepted if lossless; nonzero excess rejected.

## Release gate

Verify actual signatures, consumers, trait implementations, serialization paths, dependency graph and independent test evidence before approval. The original specialist designs are unavailable; replacement qualification remains blocked.


## Batch 30 — Foundational interface dispositions FC-042–110

This supplements PI-01–08. Reviewed facade candidates require approval; internal helpers remain private; legacy adapters preserve qualified compatibility only.

### FC-042 — `src/foundation/types.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque scalar markers; checked construction cannot mint Money or domain authority.
- Inputs: Validated scalar and type marker
- Outputs: Typed value
- Failure: Invalid representation
- Acceptance counterexample: Reject constructing a monetary value through a generic unchecked scalar.

### FC-043 — `src/foundation/semantics.rs`

- Exposure: Internal implementation.
- Interface boundary: Semantic predicates operate on validated values; no business policy dispatch.
- Inputs: Semantic version and declared interpretation
- Outputs: Validated semantic descriptor
- Failure: Unknown interpretation
- Acceptance counterexample: Reject interpreting an unknown precision convention as exact.

### FC-044 — `src/foundation/invariants.rs`

- Exposure: Internal implementation.
- Interface boundary: Compose predicates without swallowing indeterminate results; no ledger validation authority.
- Inputs: Value and named predicates
- Outputs: Validated result or violations
- Failure: Failed or unavailable predicate
- Acceptance counterexample: One failed predicate cannot yield success.

### FC-045 — `src/foundation/capabilities.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Capability descriptors report supported operations, not permission grants.
- Inputs: Operation and implementation descriptor
- Outputs: Capability evidence
- Failure: Unsupported operation
- Acceptance counterexample: Reject unsupported exact conversion instead of rounding.

### FC-046 — `src/errors/arithmetic.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Arithmetic errors distinguish undefined, overflow and inexact results without exposing operands.
- Inputs: Operation failure category
- Outputs: Typed arithmetic error
- Failure: Unrecognized category at decode
- Acceptance counterexample: Division by zero distinct from nonconvergence.

### FC-047 — `src/errors/compatibility.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Compatibility errors distinguish unsupported editions from incompatible identities.
- Inputs: Version and compatibility outcome
- Outputs: Typed compatibility error
- Failure: Malformed error encoding
- Acceptance counterexample: Unknown format remains unsupported.

### FC-048 — `src/errors/conversion.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Conversion errors preserve loss classification without exposing confidential payloads.
- Inputs: Source and target representation categories
- Outputs: Typed conversion error
- Failure: Malformed category
- Acceptance counterexample: Precision loss distinct from currency mismatch.

### FC-049 — `src/errors/representation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Representation errors identify invalid grammar or structure, not raw sensitive input.
- Inputs: Representation category and safe location
- Outputs: Typed representation error
- Failure: Invalid diagnostic metadata
- Acceptance counterexample: Malformed decimal does not leak original sensitive text.

### FC-050 — `src/errors/resource.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Resource errors distinguish cancellation, exhaustion and incomplete work.
- Inputs: Resource kind and budget outcome
- Outputs: Typed resource error
- Failure: Invalid budget metadata
- Acceptance counterexample: Memory budget failure is not zero result.

### FC-051 — `src/errors/temporal.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Temporal errors distinguish invalid dates, ambiguous times and unsupported conventions.
- Inputs: Temporal operation and failure category
- Outputs: Typed temporal error
- Failure: Invalid category
- Acceptance counterexample: Ambiguous local time not silently resolved.

### FC-052 — `src/errors/validation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Validation errors carry stable categories and safe field references.
- Inputs: Predicate identifier and safe evidence
- Outputs: Typed validation error
- Failure: Malformed predicate identifier
- Acceptance counterexample: Missing evidence differs from false predicate.

### FC-053 — `src/primitives/identifiers/representation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque identifiers constructed through checked namespace-aware interfaces.
- Inputs: Validated identifier bytes and namespace
- Outputs: Typed identifier
- Failure: Invalid representation
- Acceptance counterexample: Same bytes in two namespaces remain distinct.

### FC-054 — `src/primitives/identifiers/namespace.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Namespace identity is explicit; equal local tokens across namespaces remain distinct.
- Inputs: Namespace and scope labels
- Outputs: Validated namespace
- Failure: Malformed scope
- Acceptance counterexample: Book identifier cannot authorize access.

### FC-055 — `src/primitives/identifiers/parsing.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Strict identifier parser accepts explicit grammar and preserves canonical identity.
- Inputs: Encoded identifier and format version
- Outputs: Typed identifier
- Failure: Malformed or unsupported encoding
- Acceptance counterexample: Reject trailing unexpected bytes.

### FC-056 — `src/primitives/identifiers/validation.rs`

- Exposure: Internal implementation.
- Interface boundary: Shared identifier validation used by every constructor and decoder.
- Inputs: Identifier and declared format
- Outputs: Validated identifier
- Failure: Invalid format
- Acceptance counterexample: Structurally valid unknown account is not verified existent.

### FC-057 — `src/primitives/identifiers/generation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Generation accepts supplied entropy or generator context; no uniqueness or authorization claim beyond contract.
- Inputs: Generator input and namespace
- Outputs: Candidate identifier
- Failure: Entropy or generation failure
- Acceptance counterexample: Repeated supplied entropy cannot guarantee uniqueness.

### FC-058 — `src/primitives/versions/representation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque version values with explicit scheme and checked construction.
- Inputs: Validated version components
- Outputs: Typed version
- Failure: Malformed version
- Acceptance counterexample: Reject negative version component where unsigned required.

### FC-059 — `src/primitives/versions/comparison.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Compare versions only within compatible schemes; distinguish unordered values.
- Inputs: Two versions and comparison scheme
- Outputs: Ordering or incomparable
- Failure: Incompatible scheme
- Acceptance counterexample: Opaque revision cannot be compared numerically.

### FC-060 — `src/primitives/versions/progression.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Checked version progression; never silently roll over or allocate authoritative revisions.
- Inputs: Version and explicit increment
- Outputs: Next version
- Failure: Exhaustion or unsupported scheme
- Acceptance counterexample: Maximum bounded version fails on increment.

### FC-061 — `src/primitives/sequences/representation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque sequence values; no public unchecked mutation.
- Inputs: Scope and validated ordinal
- Outputs: Typed sequence
- Failure: Invalid ordinal
- Acceptance counterexample: Different scopes remain distinct.

### FC-062 — `src/primitives/sequences/progression.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Checked successor operation; no database reservation authority.
- Inputs: Sequence and offset
- Outputs: Candidate sequence
- Failure: Overflow or invalid offset
- Acceptance counterexample: Concurrent callers may propose same successor; DB resolves.

### FC-063 — `src/primitives/sequences/exhaustion.rs`

- Exposure: Internal implementation.
- Interface boundary: Detect sequence exhaustion before mutation; no wraparound fallback.
- Inputs: Sequence and declared representation bounds
- Outputs: Capacity outcome
- Failure: Invalid bounds
- Acceptance counterexample: Maximum bounded sequence never wraps to genesis.

### FC-064 — `src/primitives/ranges/bounds.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Validated bounds with explicit inclusivity and ordering.
- Inputs: Endpoint and inclusion kind
- Outputs: Typed bound
- Failure: Invalid endpoint
- Acceptance counterexample: Unbounded lower endpoint differs from zero.

### FC-065 — `src/primitives/ranges/intervals.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Interval construction rejects reversed bounds; empty interval semantics explicit.
- Inputs: Compatible bounds
- Outputs: Interval or empty result
- Failure: Incomparable endpoints
- Acceptance counterexample: Adjacent half-open intervals do not overlap.

### FC-066 — `src/primitives/values/comparison.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Compare compatible typed values only; no implicit coercion.
- Inputs: Two values and comparison semantics
- Outputs: Ordering or incomparable
- Failure: Incompatible types
- Acceptance counterexample: USD and EUR cannot be ordered as amounts.

### FC-067 — `src/primitives/values/presence.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Presence discriminant separates missing, null and present values.
- Inputs: Declared presence state
- Outputs: Typed presence
- Failure: Invalid state encoding
- Acceptance counterexample: Unknown amount not replaced with zero.

### FC-068 — `src/primitives/values/typed_value.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Typed value construction preserves type identity; no unchecked cast.
- Inputs: Value and validated type descriptor
- Outputs: Typed value
- Failure: Invalid type binding
- Acceptance counterexample: Generic wrapper cannot manufacture validated Money.

### FC-069 — `src/accumulation/sum.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Exact sum consumes compatible values and budget; no implicit currency conversion.
- Inputs: Stream of values and context
- Outputs: Exact total
- Failure: Arithmetic or resource failure
- Acceptance counterexample: Cancellation of large opposite amounts retains small residual.

### FC-070 — `src/accumulation/incremental.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Incremental accumulator update is atomic on failure; state fields private.
- Inputs: Prior accumulator and new value
- Outputs: Updated accumulator
- Failure: Incompatible input or budget exhaustion
- Acceptance counterexample: Rejected currency input leaves total unchanged.

### FC-071 — `src/accumulation/keyed.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Keyed accumulation preserves key identity and rejects incompatible amounts.
- Inputs: Keyed values and key semantics
- Outputs: Keyed totals
- Failure: Invalid key or incompatible value
- Acceptance counterexample: Identical account labels in different scopes remain separate.

### FC-072 — `src/accumulation/merge.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Merge requires compatible accumulator semantics and preserves exact totals.
- Inputs: Partial states and context
- Outputs: Merged state
- Failure: Incompatible context
- Acceptance counterexample: Different partitionings yield identical exact total.

### FC-073 — `src/accumulation/ordered.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Ordered aggregation accepts explicit order evidence; no timestamp-derived ledger ordering.
- Inputs: Ordered stream and explicit ordering evidence
- Outputs: Fold result
- Failure: Missing or conflicting ordering
- Acceptance counterexample: Reordered transport cannot establish ledger order.

### FC-074 — `src/accumulation/signed_movement.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Signed movement aggregation is generic arithmetic, not debit-credit validation.
- Inputs: Signed values with compatible tags
- Outputs: Net and directional totals
- Failure: Incompatible tags
- Acceptance counterexample: Net zero does not prove valid double entry.

### FC-075 — `src/temporal/civil_date.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Civil date construction validates calendar basis; no implicit timezone.
- Inputs: Calendar-tagged date components
- Outputs: Civil date
- Failure: Invalid date or unsupported calendar
- Acceptance counterexample: Reject February 30 in Gregorian calendar.

### FC-076 — `src/temporal/instant.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Instant representation preserves precision and explicit time basis.
- Inputs: Timestamp and time scale
- Outputs: Instant
- Failure: Unsupported scale or invalid value
- Acceptance counterexample: Equal instants do not establish transaction identity.

### FC-077 — `src/temporal/duration.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Duration arithmetic checked; calendar periods are not fixed durations.
- Inputs: Integer or exact decimal magnitude and unit
- Outputs: Duration
- Failure: Unrepresentable duration
- Acceptance counterexample: One month cannot silently become 30 days.

### FC-078 — `src/temporal/offset.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Offset construction validates representation; offset alone is not timezone identity.
- Inputs: Signed offset and format
- Outputs: Offset
- Failure: Invalid offset
- Acceptance counterexample: Same offset does not imply same zone.

### FC-079 — `src/temporal/interval.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Temporal interval exposes explicit endpoint semantics and compatible time basis.
- Inputs: Compatible instants or civil dates and bounds
- Outputs: Temporal interval
- Failure: Incompatible scales or inverted bounds
- Acceptance counterexample: Adjacent half-open reporting windows avoid double counting.

### FC-080 — `src/temporal/parsing.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Strict temporal parsing requires grammar and ambiguity policy.
- Inputs: Text and format specification
- Outputs: Validated temporal value
- Failure: Ambiguous or malformed input
- Acceptance counterexample: Reject ambiguous local timestamp when instant required.

### FC-081 — `src/temporal/clocks/contract.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Clock interface returns fallible observations, not authoritative sequence evidence.
- Inputs: Clock request and declared semantics
- Outputs: Time observation or failure
- Failure: Unavailable clock
- Acceptance counterexample: Wall clock cannot supply monotonic elapsed guarantee.

### FC-082 — `src/temporal/clocks/supplied.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Supplied clock supports deterministic replay without hidden system reads.
- Inputs: Caller-supplied observation sequence
- Outputs: Observation or exhaustion
- Failure: Exhausted supplied observations
- Acceptance counterexample: Replay produces identical observations.

### FC-083 — `src/temporal/clocks/system.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: System clock adapter exposes observation failures and no monotonicity guarantee.
- Inputs: Platform observation and declared scale
- Outputs: Observation or typed failure
- Failure: Platform clock unavailable
- Acceptance counterexample: Clock rollback does not establish reversed ledger sequence.

### FC-084 — `src/cryptography/digest/algorithm.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Versioned digest algorithm identifier; unknown algorithms rejected.
- Inputs: Identifier and approved algorithm catalogue.
- Outputs: Algorithm descriptor.
- Failure: Unknown identifier.
- Acceptance: Unknown algorithm cannot fall back to SHA-256.

### FC-085 — `src/cryptography/digest/representation.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque digest binds algorithm and bytes; equality includes algorithm identity.
- Inputs: Algorithm descriptor and bytes.
- Outputs: Typed digest.
- Failure: Wrong length.
- Acceptance: Equal bytes under distinct algorithms are not equal digests.

### FC-086 — `src/cryptography/digest/validation.rs`

- Exposure: Internal implementation.
- Interface boundary: Validate digest length and encoding before construction.
- Inputs: Encoded digest and algorithm descriptor.
- Outputs: Validated digest.
- Failure: Malformed bytes.
- Acceptance: Valid digest alone cannot authenticate a ledger.

### FC-087 — `src/cryptography/hashing/sha256.rs`

- Exposure: Internal implementation.
- Interface boundary: SHA-256 implementation behind reviewed digest facade; no custom financial commitment schema.
- Inputs: Byte stream.
- Outputs: Typed SHA-256 digest.
- Failure: Input or resource failure.
- Acceptance: Empty input matches published SHA-256 vector.

### FC-088 — `src/cryptography/hashing/streaming.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Streaming hash state opaque; finalize only complete input; cancelled state cannot succeed.
- Inputs: Chunks and algorithm descriptor.
- Outputs: Final digest or failure.
- Failure: Read failure or finalized state.
- Acceptance: Interrupted stream never returns complete digest.

### FC-089 — `src/cryptography/hashing/verification.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Digest verification compares qualified algorithm and bytes; no authenticity claim.
- Inputs: Bytes and expected typed digest.
- Outputs: Match or mismatch.
- Failure: Unsupported algorithm or read failure.
- Acceptance: Changed byte fails verification.

### FC-090 — `src/encoding/binary/base64.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Base64 codec requires explicit alphabet and padding grammar; reject malformed input.
- Inputs: Bytes or text and variant.
- Outputs: Canonical text or bytes.
- Failure: Invalid alphabet or padding.
- Acceptance: Reject noncanonical padding in strict mode.

### FC-091 — `src/encoding/binary/hexadecimal.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Hex codec requires explicit case and grammar policy; no silent truncation.
- Inputs: Bytes or text and case convention.
- Outputs: Canonical text or bytes.
- Failure: Odd length or invalid digit.
- Acceptance: 00ff round trips exactly.

### FC-092 — `src/encoding/canonical/decimal.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Canonical decimal encoding requires edition; preserve historical lexemes separately.
- Inputs: Decimal and encoding version.
- Outputs: Canonical bytes.
- Failure: Unsupported version or budget.
- Acceptance: Equivalent decimals encode equally under value canonical scheme.

### FC-093 — `src/encoding/canonical/integer.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Canonical integer encoding rejects ambiguous or noncanonical representations under selected edition.
- Inputs: Integer and format version.
- Outputs: Canonical bytes.
- Failure: Invalid or noncanonical input.
- Acceptance: Negative one differs from positive one.

### FC-094 — `src/encoding/canonical/ordering.rs`

- Exposure: Internal implementation.
- Interface boundary: Deterministic field ordering helper rejects duplicate keys before sorting.
- Inputs: Unique keys and comparator version.
- Outputs: Ordered keys.
- Failure: Duplicate or incomparable keys.
- Acceptance: Input permutation gives identical order.

### FC-095 — `src/encoding/canonical/text.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Canonical text encoding requires explicit normalization policy; preserve original evidence.
- Inputs: Text and encoding version.
- Outputs: Bytes.
- Failure: Invalid text or unsupported policy.
- Acceptance: Distinct composed and decomposed forms remain distinct unless policy explicitly normalizes.

### FC-096 — `src/encoding/structured/extraction.rs`

- Exposure: Internal implementation.
- Interface boundary: Structured extraction distinguishes malformed, missing and present fields.
- Inputs: Structured input and field descriptor.
- Outputs: Typed field or presence state.
- Failure: Wrong type or duplicate field.
- Acceptance: Malformed amount cannot become zero.

### FC-097 — `src/encoding/structured/presence.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Structured presence interface preserves missing, null and zero distinctly.
- Inputs: Field occurrence evidence.
- Outputs: Presence state.
- Failure: Ambiguous duplicate.
- Acceptance: Missing field differs from explicit null.

### FC-098 — `src/encoding/structured/validation.rs`

- Exposure: Internal implementation.
- Interface boundary: Validate structure before minting typed values; no duplicate field acceptance.
- Inputs: Parsed structure and versioned schema.
- Outputs: Validated structure.
- Failure: Unsupported schema or invalid field.
- Acceptance: Duplicate amount keys rejected.

### FC-099 — `src/validation/numeric.rs`

- Exposure: Internal implementation.
- Interface boundary: Numeric validation shared by checked constructors; no arbitrary business limits.
- Inputs: Exact number and declared constraints.
- Outputs: Validated number.
- Failure: Predicate failure.
- Acceptance: Large valid amount accepted within resource budget.

### FC-100 — `src/validation/presence.rs`

- Exposure: Internal implementation.
- Interface boundary: Presence validation enforces explicit requiredness; no default zero.
- Inputs: Presence state and requirement.
- Outputs: Validated presence.
- Failure: Missing required value.
- Acceptance: Absent required amount rejected.

### FC-101 — `src/validation/range.rs`

- Exposure: Internal implementation.
- Interface boundary: Range validation respects supplied bounds and inclusivity.
- Inputs: Value and compatible bounds.
- Outputs: Membership outcome.
- Failure: Incomparable value.
- Acceptance: Upper endpoint excluded for half-open interval.

### FC-102 — `src/validation/resource_budget.rs`

- Exposure: Reviewed facade candidate.
- Interface boundary: Opaque resource budget with checked accounting and cancellation; no unchecked replenishment.
- Inputs: Budget and measured consumption.
- Outputs: Admission or exhaustion.
- Failure: Invalid budget or exhaustion.
- Acceptance: Exhausted budget returns failure not truncated result.

### FC-103 — `src/validation/text.rs`

- Exposure: Internal implementation.
- Interface boundary: Text validation applies declared grammar without rewriting identity.
- Inputs: Text and grammar version.
- Outputs: Validated text.
- Failure: Malformed text.
- Acceptance: Unexpected trailing character rejected.

### FC-104 — `src/compatibility/deprecated_exports.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Retain existing deprecated exports as qualified forwarding interfaces only.
- Inputs: Legacy interface and validated arguments.
- Outputs: Compatible result.
- Failure: Unsupported legacy semantics.
- Acceptance: Legacy and canonical exact operations agree.

### FC-105 — `src/compatibility/legacy_decimal.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Historical decimal decoding requires format edition; no invented exact digits.
- Inputs: Historical value and format version.
- Outputs: Exact decimal or explicit incompatibility.
- Failure: Unrecoverable representation.
- Acceptance: Unknown binary approximation cannot be asserted exact original decimal.

### FC-106 — `src/compatibility/legacy_decimal_text.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Historical decimal text adapter preserves original bytes and parsed value separately.
- Inputs: Original text and format version.
- Outputs: Original bytes and parsed value.
- Failure: Malformed lexeme.
- Acceptance: 1.00 historical bytes retained separately from value 1.

### FC-107 — `src/compatibility/legacy_identifier.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy identifier adapter preserves namespace and historical identity mapping.
- Inputs: Original identifier and scheme.
- Outputs: Scoped reference and original evidence.
- Failure: Ambiguous namespace.
- Acceptance: Same legacy label across books remains distinct.

### FC-108 — `src/compatibility/legacy_payload.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy payload adapter retains original bytes and rejects unknown format editions.
- Inputs: Original bytes and format version.
- Outputs: Opaque evidence and decoded fields when supported.
- Failure: Unknown schema or corruption.
- Acceptance: Historical digest verifies original bytes only.

### FC-109 — `src/compatibility/legacy_rounding.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy rounding adapter requires historical policy and exposes loss; no default rounding.
- Inputs: Exact input and historical policy.
- Outputs: Reproduced rounded result or incompatibility.
- Failure: Unknown policy.
- Acceptance: Tie cases reproduce declared historical mode.

### FC-110 — `src/compatibility/legacy_timestamp.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy timestamp adapter preserves original evidence and rejects unresolved ambiguity.
- Inputs: Original text and declared time convention.
- Outputs: Temporal value and original evidence.
- Failure: Ambiguous time.
- Acceptance: Unzoned timestamp cannot silently become UTC.

## Batch 30 release gate

Verify all construction and decoding paths, public reachability, error redaction, historical bytes, cancellation and exactness against independent tests. No actual symbol or compatibility approval is implied.


## Batch 31 — Module hierarchy and compatibility interface dispositions

Physical module declarations do not approve public symbols. Explicit reviewed reexports only; no glob exports, duplicate types or dependency inversion. Existing signatures require source qualification before migration.

### FC-111 — `src/accumulation/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose accumulation module family; declare direct children incremental, keyed, merge, ordered, signed_movement, sum.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-112 — `src/compatibility/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose compatibility module family; declare direct children deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-113 — `src/cryptography/digest/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose cryptography/digest module family; declare direct children algorithm, representation, validation.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-114 — `src/cryptography/hashing/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose cryptography/hashing module family; declare direct children sha256, streaming, verification.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-115 — `src/cryptography/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose cryptography module family; declare direct children digest, hashing.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-116 — `src/encoding/binary/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose encoding/binary module family; declare direct children base64, hexadecimal.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-117 — `src/encoding/canonical/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose encoding/canonical module family; declare direct children decimal, integer, ordering, text.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-118 — `src/encoding/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose encoding module family; declare direct children binary, canonical, structured.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-119 — `src/encoding/structured/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose encoding/structured module family; declare direct children extraction, presence, validation.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-120 — `src/errors/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose errors module family; declare direct children arithmetic, compatibility, conversion, representation, resource, temporal, validation.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-121 — `src/foundation/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose foundation module family; declare direct children capabilities, invariants, semantics, types.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-122 — `src/monetary/allocation/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose monetary/allocation module family; declare direct children proportional, reconciliation, remainder, weighted.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-123 — `src/monetary/arithmetic/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose monetary/arithmetic module family; declare direct children addition, comparison, division, multiplication, subtraction.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-124 — `src/monetary/conversion/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose monetary/conversion module family; declare direct children exact, loss_detection, quantized.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-125 — `src/monetary/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-126 — `src/monetary/representation/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose monetary/representation module family; declare direct children amount, currency_amount, signed_amount.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-127 — `src/monetary/validation/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose monetary/validation module family; declare direct children amount, currency_compatibility, scale.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-128 — `src/numeric/approximation/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose numeric/approximation module family; declare direct children error_bounds, finite, interpolation, solvers, tolerance, transcendental.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-129 — `src/numeric/decimal/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose numeric/decimal module family; declare direct children arithmetic, canonical, comparison, parsing, representation.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-130 — `src/numeric/fractions/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose numeric/fractions module family; declare direct children percentage, ratio, rational.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-131 — `src/numeric/integer/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose numeric/integer module family; declare direct children checked, conversion.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-132 — `src/numeric/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose numeric module family; declare direct children approximation, decimal, fractions, integer, precision, rounding.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-133 — `src/numeric/precision/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose numeric/precision module family; declare direct children context, exactness, representability, scale.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-134 — `src/numeric/rounding/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose numeric/rounding module family; declare direct children modes, quantization, residual.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-135 — `src/primitives/identifiers/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-136 — `src/primitives/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose primitives module family; declare direct children identifiers, ranges, sequences, values, versions.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-137 — `src/primitives/ranges/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose primitives/ranges module family; declare direct children bounds, intervals.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-138 — `src/primitives/sequences/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose primitives/sequences module family; declare direct children exhaustion, progression, representation.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-139 — `src/primitives/values/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose primitives/values module family; declare direct children comparison, presence, typed_value.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-140 — `src/primitives/versions/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose primitives/versions module family; declare direct children comparison, progression, representation.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-141 — `src/temporal/clocks/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose temporal/clocks module family; declare direct children contract, supplied, system.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-142 — `src/temporal/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-143 — `src/validation/mod.rs`

- Exposure: Internal namespace; reviewed reexports only.
- Interface boundary: Compose validation module family; declare direct children numeric, presence, range, resource_budget, text.. No independent algorithms; private children by default; no glob exports.
- Inputs: Child interfaces and approved export register.
- Outputs: One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: Every direct child declared exactly once; private implementation inaccessible externally. Compile-fail external access to unapproved children; verify every direct child has one declaration and each approved reexport resolves to its original type.

### FC-144 — `src/clock.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy clock facade. No clock grants ordering authority.
- Inputs: Existing clock calls and explicit source.
- Outputs: Canonical temporal clock result.
- Failure: Unsupported clock semantics.
- Acceptance: Supplied clock replay deterministic. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-145 — `src/currencies.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy currency lookup facade. No second registry.
- Inputs: Code and historical context.
- Outputs: Qualified currency reference or ambiguity.
- Failure: Unknown or ambiguous currency.
- Acceptance: Reused code cannot merge identities. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-146 — `src/iso_currencies.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: ISO reference compatibility facade. ISO subset not universal currency authority.
- Inputs: Code and edition.
- Outputs: Versioned reference record.
- Failure: Unknown edition or code.
- Acceptance: Non-ISO currency remains representable. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-147 — `src/dates.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy date facade. No implicit timezone or calendar.
- Inputs: Date text and declared convention.
- Outputs: Validated temporal value.
- Failure: Ambiguous or invalid date.
- Acceptance: Unzoned instant rejected. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-148 — `src/document_money.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy document amount facade. No independent money type or rounding.
- Inputs: Document numeric text and explicit currency context.
- Outputs: Exact monetary value or error.
- Failure: Lossy or ambiguous input.
- Acceptance: Excess precision retained internally. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-149 — `src/fx.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy exchange conversion facade. No market rate selection or posting authority.
- Inputs: Amount and supplied dated rate evidence.
- Outputs: Exact rational or explicit quantized result.
- Failure: Missing rate or incompatible pair.
- Acceptance: Inverted pair requires explicit orientation. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-150 — `src/hash.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy hashing facade. No ledger commitment schema.
- Inputs: Bytes and algorithm version.
- Outputs: Digest.
- Failure: Unsupported algorithm.
- Acceptance: Historical bytes hash unchanged. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-151 — `src/ids.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy identifier facade. No authorization inference.
- Inputs: Namespace and identifier input.
- Outputs: Validated reference.
- Failure: Invalid or ambiguous identity.
- Acceptance: Equal labels in distinct scopes remain distinct. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-152 — `src/ledger.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy shared ledger vocabulary facade. No journal validation or commitment.
- Inputs: Existing shared reference types.
- Outputs: Compatible primitive references.
- Failure: Unsupported legacy semantics.
- Acceptance: No dependency from Common to ledger-core. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-153 — `src/money.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy Money facade. One representation; no float fallback.
- Inputs: Exact decimal and explicit operation.
- Outputs: Canonical Money or typed failure.
- Failure: Unrepresentable or lossy conversion.
- Acceptance: 0.1 plus 0.2 exactly 0.3. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-154 — `src/normal.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy normalization facade. No silent change of historical bytes.
- Inputs: Input and explicit normalization policy.
- Outputs: Normalized value and evidence.
- Failure: Unsupported policy.
- Acceptance: Historical lexeme preserved separately. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-155 — `src/numbers.rs`

- Exposure: Compatibility-only interface.
- Interface boundary: Legacy numeric facade. No independent arithmetic.
- Inputs: Exact numeric operands.
- Outputs: Exact or certified approximate result.
- Failure: Undefined or nonconvergent operation.
- Acceptance: 1/3 never falsely marked exact. Compare legacy signatures and historical fixtures before migration; reject any second implementation or implicit semantic change.

### FC-156 — `src/lib.rs`

- Exposure: Reviewed root facade; explicit exports only.
- Interface boundary: Root module and public API boundary. Forbid unsafe; no upward workspace dependency; no blanket reexports.
- Inputs: Qualified module declarations and export register.
- Outputs: Stable reviewed crate API.
- Failure: Unapproved API or dependency blocks release.
- Acceptance: Compile-fail test rejects private imports. Compile external consumer fixtures against approved exports; reject accidental exports and upward workspace dependencies.

## Batch 31 release gate

Check the explicit export allowlist, module declaration uniqueness, type identity, visibility compile-fail fixtures and historical consumer compatibility. No actual Rust signature, export or source migration is approved by this register. Common must not import ledger-core; the legacy ledger facade exposes only shared vocabulary.


## Batch 32 — Currency, Units and Calendar interface dispositions

Physical modules remain private by default. Public operations below are reviewed facade candidates, not approved Rust signatures. Reference evidence is not authorization. All numerical operations delegate to shared exact foundations.

### FC-157 — `src/currency/compatibility/legacy.rs`

- Exposure: Compatibility-only facade.
- Interface boundary: Legacy currency lookup and conversion facade. Legacy lookup must resolve aliases against an explicit historical edition; ambiguous codes cannot become current currency IDs.
- Inputs: Legacy code, date, rate evidence.
- Outputs: Resolved identity or conversion result.
- Invariant: Delegate to registry and conversion; preserve legacy errors.
- Failure: Ambiguous code or unsupported format.
- Acceptance: Reused code without date fails. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-158 — `src/currency/compatibility/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate currency/compatibility module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/currency/compatibility/legacy.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-159 — `src/currency/conversion/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate currency/conversion module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/currency/conversion/rates.rs, src/currency/conversion/redenomination.rs, src/currency/conversion/rounding.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-160 — `src/currency/conversion/rates.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Directed rate evidence. Construct directed evidence only from validated distinct currency identities and positive rational rate; inversion is explicit and retains provenance.
- Inputs: Source and target IDs, positive rational rate, effective and observation times, provenance.
- Outputs: Validated directed rate.
- Invariant: No automatic rate selection or inversion.
- Failure: Zero rate, missing evidence, wrong pair.
- Acceptance: 2 target per source converts 3 to 6, inverse only explicitly. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-161 — `src/currency/conversion/redenomination.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Historical legal denomination transition. Require a pinned legal transition and effective interval; never rewrite original amounts or infer redenomination from a ticker.
- Inputs: Old and new IDs, positive ratio, effective interval, legal reference.
- Outputs: Versioned transition evidence.
- Invariant: Never rewrite original balances.
- Failure: Missing authority or ambiguous transition.
- Acceptance: 1000 old to 1 new preserves original 1000 record. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-162 — `src/currency/conversion/rounding.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Currency-specific conversion boundary policy. Require explicit quantum, rounding mode and policy edition; delegate quantization to Common numeric and expose residual.
- Inputs: Exact rational result, quantum, mode, policy version.
- Outputs: Quantized amount and exact residual.
- Invariant: Delegate rounding to Common numeric; no implicit scale.
- Failure: Missing policy or forbidden loss.
- Acceptance: 1/3 at quantum 0.01 yields 0.33 and residual 1/300 under nearest. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-163 — `src/currency/denomination/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate currency/denomination module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/currency/denomination/subdivision.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-164 — `src/currency/denomination/subdivision.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Versioned denomination relationships. Validate positive rational subdivision and validity; do not restrict internal Money scale to denomination.
- Inputs: Currency ID, rational subdivision, validity, source.
- Outputs: Validated denomination graph.
- Invariant: Positive ratios; consistent cycles; no decimal-only assumption.
- Failure: Contradictory ratio or unknown identity.
- Acceptance: 1 major = 12 minor is valid. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-165 — `src/currency/identity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate currency/identity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/currency/identity/registry.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-166 — `src/currency/identity/registry.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Stable currency identity resolution. Return resolved identity, ambiguity or absence; immutable identity is distinct from mutable aliases.
- Inputs: Opaque ID or alias, effective date, edition and provenance.
- Outputs: Unique identity or explicit unresolved result.
- Invariant: Code reuse never merges identities.
- Failure: Ambiguous alias, conflicting edition.
- Acceptance: Two historical currencies sharing code remain distinct. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-167 — `src/currency/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate currency module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-168 — `src/units/conversion/affine.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Affine absolute quantity conversion. Require absolute quantity kind and compatible dimensions; differences must use linear scaling only.
- Inputs: Value, source/target unit, exact scale and offset, quantity kind.
- Outputs: Exact rational result.
- Invariant: Offset applies only to absolute values.
- Failure: Incompatible kinds or zero scale.
- Acceptance: 0 Celsius maps to 273.15 kelvin; difference 1 maps to 1. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-169 — `src/units/conversion/contextual.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evidence-dependent cross-dimension conversion. Require contextual relation with units, effective validity and provenance; reject missing density or other required evidence.
- Inputs: Quantity, contextual relation, validity, provenance.
- Outputs: Exact or bounded result with evidence.
- Invariant: Never infer density or time from unit symbols.
- Failure: Missing or expired evidence.
- Acceptance: Litres to kilograms fails without density. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-170 — `src/units/conversion/linear.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Exact same-dimension scale conversion. Require compatible dimensions and nonzero valid scales; retain exact rational intermediate.
- Inputs: Quantity, source and target scale.
- Outputs: Exact rational quantity.
- Invariant: Compose scales before rounding.
- Failure: Zero factor or incompatible kind.
- Acceptance: 1 metre to 100 centimetres and back is exact. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-171 — `src/units/conversion/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate units/conversion module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/units/conversion/affine.rs, src/units/conversion/contextual.rs, src/units/conversion/linear.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-172 — `src/units/dimensions/algebra.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Canonical dimensional algebra. Canonicalize exponent vectors with checked arithmetic; distinguish semantic kinds even when dimensions coincide.
- Inputs: Dimension vectors, integer exponents, semantic kind.
- Outputs: Normalized vector and kind.
- Invariant: Checked exponents; distinguish count and angle.
- Failure: Incompatible addition or exponent exhaustion.
- Acceptance: Length times length gives area; length plus time fails. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-173 — `src/units/dimensions/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate units/dimensions module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/units/dimensions/algebra.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-174 — `src/units/identity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate units/identity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/units/identity/registry.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-175 — `src/units/identity/registry.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Versioned unit identity. Resolve aliases only within supplied system and edition; no silent default unit.
- Inputs: ID or alias, system, edition, validity.
- Outputs: Unique unit definition.
- Invariant: Symbols alone not globally unique.
- Failure: Ambiguous symbol or conflicting definition.
- Acceptance: US and imperial gallon resolve separately. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-176 — `src/units/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate units module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-177 — `src/units/quantities/allocation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Dimension-aware quantity allocation. Delegate generic residual distribution to shared numerical allocation; preserve quantity kind and exact total.
- Inputs: Quantity, compatible weights, explicit quantum and tie order.
- Outputs: Shares and residual evidence.
- Invariant: Delegate exact allocation; conserve quantity.
- Failure: Invalid weights or incompatible dimensions.
- Acceptance: Three shares of 1 metre sum to exactly 1 metre. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-178 — `src/units/quantities/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate units/quantities module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/units/quantities/allocation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-179 — `src/calendar/business/adjustment.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Business-day convention application. Require pinned business calendar and explicit adjustment convention; exhaustion is not a valid adjusted date.
- Inputs: Date, edition, convention, search budget.
- Outputs: Adjusted date and evidence.
- Invariant: Modified following respects original month.
- Failure: No eligible date within budget.
- Acceptance: Month-end holiday with next business day next month uses preceding under modified following. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-180 — `src/calendar/business/editions.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Versioned business calendar definition. Validate edition, validity and holiday rules; overlapping revisions require explicit selection.
- Inputs: Calendar ID, jurisdiction reference, holidays, weekend rules, validity.
- Outputs: Immutable edition.
- Invariant: No universal weekend assumption.
- Failure: Conflicting rules or missing coverage.
- Acceptance: Friday can be nonworking in one edition and working in another. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-181 — `src/calendar/business/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate calendar/business module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/calendar/business/adjustment.rs, src/calendar/business/editions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-182 — `src/calendar/civil/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate calendar/civil module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/calendar/civil/validation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-183 — `src/calendar/civil/validation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Calendar-specific civil date validation. Validate against named calendar system; reject invalid dates without normalizing them.
- Inputs: Calendar system and year/month/day.
- Outputs: Validated date.
- Invariant: Apply explicit calendar leap rules.
- Failure: Invalid date or unsupported system.
- Acceptance: Gregorian 1900-02-29 fails; 2000-02-29 succeeds. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-184 — `src/calendar/compatibility/legacy.rs`

- Exposure: Compatibility-only facade.
- Interface boundary: Legacy date facade. Retain historical parsing convention and compare legacy fixtures before migration.
- Inputs: Historical date text and explicit convention.
- Outputs: Validated date or preserved failure.
- Invariant: No silent repair.
- Failure: Malformed or ambiguous date.
- Acceptance: 2025-02-30 rejected without rewriting input. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-185 — `src/calendar/compatibility/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate calendar/compatibility module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/calendar/compatibility/legacy.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-186 — `src/calendar/day_count/conventions.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Exact day-count convention. Return exact rational day count with pinned convention and required schedule evidence; never infer missing basis.
- Inputs: Dates, convention edition, schedule evidence.
- Outputs: Rational year fraction.
- Invariant: Endpoint and denominator rules explicit.
- Failure: Missing schedule or invalid ordering.
- Acceptance: ACT/365F for one day returns 1/365. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-187 — `src/calendar/day_count/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate calendar/day_count module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/calendar/day_count/conventions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-188 — `src/calendar/intervals/boundaries.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Calendar-aware interval boundaries. Require explicit endpoint inclusion; adjacent half-open intervals must not overlap.
- Inputs: Validated endpoints and inclusion policy.
- Outputs: Interval or intersection.
- Invariant: Delegate generic interval predicates; no period closure authority.
- Failure: Inverted endpoints or incompatible calendars.
- Acceptance: Adjacent half-open intervals share no day. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-189 — `src/calendar/intervals/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate calendar/intervals module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/calendar/intervals/boundaries.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-190 — `src/calendar/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate calendar module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-191 — `src/calendar/temporal/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate calendar/temporal module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/calendar/temporal/zones.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-192 — `src/calendar/temporal/zones.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Versioned local time resolution. Return unique, ambiguous or nonexistent local time resolution with pinned zone rules; never silently choose an offset.
- Inputs: Local time, zone ID, rules edition, disambiguation.
- Outputs: Instant or ambiguity/nonexistence result.
- Invariant: No host-local default.
- Failure: Gap, overlap without choice, missing rules.
- Acceptance: DST overlap requires explicit choice. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

## Batch 32 release gate

Verify historical currency aliases, exact rational subdivisions, dimensional compatibility, affine versus difference conversion, business-calendar edition pinning and timezone ambiguity. No interface grants financial posting, rate approval, legal authority or persistence. Six-decimal journal interchange remains unchanged; no internal scale cap.


## Batch 33 — Jurisdiction, Classification, Standards and Internationalisation interface dispositions

Physical modules remain private by default. Public operations below are reviewed facade candidates, not approved Rust signatures. Reference evidence is not authorization. All numerical operations delegate to shared exact foundations.

### FC-193 — `src/jurisdiction/applicability/context.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Resolve candidate jurisdiction context. Return candidate contexts with evidence and ambiguity; never determine legal liability.
- Inputs: Territory, authority, effective date, evidence edition.
- Outputs: Candidate jurisdiction set with reasons.
- Invariant: Never decide legal liability.
- Failure: Missing or contradictory evidence.
- Acceptance: Overlapping authorities remain distinct. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-194 — `src/jurisdiction/applicability/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate jurisdiction/applicability module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/jurisdiction/applicability/context.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-195 — `src/jurisdiction/authority/instruments.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent authority instrument references. Require issuer, instrument identity, edition and source reference; digest alone does not establish legal authority.
- Inputs: Issuer ID, instrument ID, edition, validity, provenance.
- Outputs: Validated instrument reference.
- Invariant: No inference of legal enforceability.
- Failure: Unknown issuer or missing provenance.
- Acceptance: Repealed instrument remains historically addressable. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-196 — `src/jurisdiction/authority/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate jurisdiction/authority module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/jurisdiction/authority/instruments.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-197 — `src/jurisdiction/compatibility/mapping.rs`

- Exposure: Compatibility-only facade.
- Interface boundary: Map legacy jurisdiction aliases. Resolve legacy aliases against pinned editions; ambiguous aliases fail rather than selecting current territory.
- Inputs: Legacy code, edition and effective date.
- Outputs: Unique ID or ambiguity.
- Invariant: No silent country default.
- Failure: Ambiguous or missing mapping.
- Acceptance: Reused code without date fails. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-198 — `src/jurisdiction/compatibility/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate jurisdiction/compatibility module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/jurisdiction/compatibility/mapping.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-199 — `src/jurisdiction/identity/authority.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Define stable authority identity. Separate stable authority identity from mutable names and territorial claims.
- Inputs: Namespace, opaque ID, issuer evidence.
- Outputs: Authority reference.
- Invariant: Identity independent of display name.
- Failure: Conflicting identity binding.
- Acceptance: Renamed authority retains identity. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-200 — `src/jurisdiction/identity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate jurisdiction/identity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/jurisdiction/identity/authority.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-201 — `src/jurisdiction/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate jurisdiction module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/jurisdiction/applicability/mod.rs, src/jurisdiction/authority/mod.rs, src/jurisdiction/compatibility/mod.rs, src/jurisdiction/identity/mod.rs, src/jurisdiction/registry/mod.rs, src/jurisdiction/territory/mod.rs, src/jurisdiction/validity/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-202 — `src/jurisdiction/registry/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate jurisdiction/registry module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/jurisdiction/registry/validation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-203 — `src/jurisdiction/registry/validation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate jurisdiction snapshot. Validate reference closure and validity intervals; preserve conflicting claims as evidence rather than declaring a winner.
- Inputs: Authority and territory definitions, relationships, editions.
- Outputs: Validated immutable snapshot.
- Invariant: Reject contradictory duplicate definitions.
- Failure: Missing reference or invalid interval.
- Acceptance: Conflicting same-edition ID fails. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-204 — `src/jurisdiction/territory/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate jurisdiction/territory module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/jurisdiction/territory/relationships.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-205 — `src/jurisdiction/territory/relationships.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent territorial relationships. Represent typed directed relationships with effective intervals and provenance; do not equate territorial overlap with sovereignty.
- Inputs: Territory IDs, relationship type, validity.
- Outputs: Versioned relationship graph.
- Invariant: Overlaps allowed; containment cycles forbidden.
- Failure: Invalid endpoints or containment cycle.
- Acceptance: Disputed territory retains competing claims. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-206 — `src/jurisdiction/validity/bitemporal.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Resolve effective and recorded validity. Require effective and knowledge dates independently; never expose later corrections to earlier as-known queries.
- Inputs: Effective interval, recording interval, query pair.
- Outputs: Matching evidence revisions.
- Invariant: No future knowledge leakage.
- Failure: Inverted interval or ambiguous revision.
- Acceptance: Later correction excluded from earlier as-known query. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-207 — `src/jurisdiction/validity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate jurisdiction/validity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/jurisdiction/validity/bitemporal.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-208 — `src/classification/codes/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate classification/codes module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/classification/codes/validation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-209 — `src/classification/codes/validation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate code against scheme edition. Preserve code strings including leading zeros; require exact scheme edition.
- Inputs: Scheme ID, edition, code, effective date.
- Outputs: Validated concept reference.
- Invariant: Codes are opaque strings.
- Failure: Unknown or retired code at date.
- Acceptance: Leading zeros preserved. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-210 — `src/classification/concepts/hierarchy.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate typed concept hierarchy. Validate typed edges and reject cycles in hierarchical relations without banning unrelated graph relationships.
- Inputs: Concept IDs, typed edges, edition.
- Outputs: Validated graph.
- Invariant: Reject cycles in hierarchical edges; allow multiple parents.
- Failure: Dangling edge or cycle.
- Acceptance: Diamond hierarchy valid; self-parent rejected. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-211 — `src/classification/concepts/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate classification/concepts module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/classification/concepts/hierarchy.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-212 — `src/classification/extensions/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate classification/extensions module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/classification/extensions/namespaces.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-213 — `src/classification/extensions/namespaces.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Qualify local extensions. Require extension namespace and base edition; prevent collisions with authoritative codes.
- Inputs: Owner namespace, scheme edition, extension code.
- Outputs: Namespaced extension reference.
- Invariant: No collision with standard codes.
- Failure: Unqualified or conflicting namespace.
- Acceptance: Two owners may reuse local code without collision. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-214 — `src/classification/history/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate classification/history module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/classification/history/retirement.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-215 — `src/classification/history/retirement.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent concept retirement and succession. Retain retired concept identity and dated successor relationships; do not rewrite historical facts.
- Inputs: Concept ID, effective date, successor references.
- Outputs: Versioned lifecycle evidence.
- Invariant: Never rewrite historical classifications.
- Failure: Invalid dates or unknown successor.
- Acceptance: Split successor requires explicit mapping. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-216 — `src/classification/labels/localisation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Resolve concept display labels. Return label with locale and fallback provenance; never change concept identity.
- Inputs: Concept reference, locale, label edition, fallback policy.
- Outputs: Label with actual locale.
- Invariant: Labels never identify concepts.
- Failure: Missing label without allowed fallback.
- Acceptance: Two concepts may share label. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-217 — `src/classification/labels/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate classification/labels module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/classification/labels/localisation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-218 — `src/classification/mappings/crosswalk.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent cross-scheme mapping. Return all qualified mapping candidates with relation type and provenance; no automatic first match.
- Inputs: Source and target edition references, relation type, evidence.
- Outputs: Typed mapping candidates.
- Invariant: No assumption of bijection or equivalence.
- Failure: Unknown endpoint or ambiguous required exact mapping.
- Acceptance: One-to-many mapping cannot silently choose first. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-219 — `src/classification/mappings/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate classification/mappings module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/classification/mappings/crosswalk.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-220 — `src/classification/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate classification module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-221 — `src/classification/schemes/identity.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Identify scheme and immutable edition. Require stable scheme identity and immutable edition reference; reject edition substitution.
- Inputs: Issuer namespace, scheme ID, edition, validity.
- Outputs: Scheme reference.
- Invariant: Edition is part of meaning.
- Failure: Conflicting edition identity.
- Acceptance: Same code in two editions may differ. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-222 — `src/classification/schemes/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate classification/schemes module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/classification/schemes/identity.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-223 — `src/standards/adoption/jurisdiction.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent jurisdictional adoption evidence. Bind adoption to jurisdiction, edition, scope and validity; do not infer universal adoption.
- Inputs: Standard edition, authority reference, effective dates, scope.
- Outputs: Adoption record.
- Invariant: Publication is not adoption.
- Failure: Missing authority or ambiguous scope.
- Acceptance: Different jurisdictions adopt on different dates. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-224 — `src/standards/adoption/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate standards/adoption module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/standards/adoption/jurisdiction.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-225 — `src/standards/editions/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate standards/editions module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/standards/editions/validity.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-226 — `src/standards/editions/validity.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Resolve standard edition validity. Distinguish issuance, effective date and adoption; require explicit selection basis.
- Inputs: Edition ID, publication and effective intervals.
- Outputs: Edition evidence.
- Invariant: Preserve historical editions.
- Failure: Conflicting dates or unknown edition.
- Acceptance: Published future edition not yet effective. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-227 — `src/standards/identity/issuers.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Identify standards issuer. Separate issuer identity from mutable display name; preserve historical aliases.
- Inputs: Namespace, issuer ID, provenance.
- Outputs: Stable issuer reference.
- Invariant: Names are not identities.
- Failure: Conflicting ID.
- Acceptance: Renamed issuer retains ID. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-228 — `src/standards/identity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate standards/identity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/standards/identity/issuers.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-229 — `src/standards/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate standards module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-230 — `src/standards/policy/evidence.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Bind policy references to provisions. Bind policy evidence to exact provisions and edition; no compliance determination.
- Inputs: Policy ID, provision refs, adoption evidence.
- Outputs: Traceable policy evidence.
- Invariant: No accounting policy execution or compliance verdict.
- Failure: Missing or incompatible reference.
- Acceptance: Reference alone cannot certify compliance. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-231 — `src/standards/policy/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate standards/policy module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/standards/policy/evidence.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-232 — `src/standards/provisions/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate standards/provisions module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/standards/provisions/references.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-233 — `src/standards/provisions/references.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Identify provision within edition. Validate provision reference against pinned edition; reject missing provision rather than guessing successor.
- Inputs: Edition ID, provision locator, revision.
- Outputs: Qualified provision reference.
- Invariant: No invented text or cross-edition equivalence.
- Failure: Unknown locator.
- Acceptance: Same paragraph number in two editions distinct. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-234 — `src/standards/registry/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate standards/registry module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/standards/registry/validation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-235 — `src/standards/registry/validation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate standards snapshot. Validate reference closure and edition identity; preserve competing adoption evidence.
- Inputs: Issuers, editions, provisions, adoption links.
- Outputs: Immutable validated registry.
- Invariant: Referential integrity and unique edition IDs.
- Failure: Dangling or conflicting record.
- Acceptance: Unknown issuer rejected. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-236 — `src/standards/relationships/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate standards/relationships module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/standards/relationships/supersession.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-237 — `src/standards/relationships/supersession.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent edition replacement relationships. Represent partial supersession at provision scope; retain unaffected provisions.
- Inputs: Prior and successor IDs, effective date, scope.
- Outputs: Typed supersession evidence.
- Invariant: Partial replacement not whole-edition repeal.
- Failure: Cycle or missing scope.
- Acceptance: Partial supersession retains unaffected provisions. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-238 — `src/internationalisation/compatibility/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate internationalisation/compatibility module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/internationalisation/compatibility/versions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-239 — `src/internationalisation/compatibility/versions.rs`

- Exposure: Compatibility-only facade.
- Interface boundary: Resolve historical presentation rules. Resolve historical locale edition explicitly; no silent current-rule fallback.
- Inputs: Locale ID, rule edition, historical format.
- Outputs: Pinned formatter/parser configuration.
- Invariant: No host defaults.
- Failure: Unavailable edition.
- Acceptance: Old grouping rules reproduce original presentation. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-240 — `src/internationalisation/currency/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate internationalisation/currency module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/internationalisation/currency/presentation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-241 — `src/internationalisation/currency/presentation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Render currency-tagged amounts. Render supplied Money using explicit display policy; never mutate stored amount or infer currency identity from symbol.
- Inputs: Money, currency reference, locale, explicit display policy.
- Outputs: Text and display-loss metadata.
- Invariant: Never mutate Money or infer identity from symbol.
- Failure: Unknown identity or forbidden rounding.
- Acceptance: Ambiguous dollar symbol not identity. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-242 — `src/internationalisation/dates/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate internationalisation/dates module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/internationalisation/dates/presentation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-243 — `src/internationalisation/dates/presentation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Render validated dates. Render validated date with pinned calendar and locale; never reinterpret underlying instant.
- Inputs: Date, calendar edition, locale, pattern.
- Outputs: Display text.
- Invariant: No change to instant or calendar semantics.
- Failure: Unsupported pattern or calendar.
- Acceptance: Same date displays differently without changing value. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-244 — `src/internationalisation/locale/identity.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Resolve versioned locale identity. Return exact locale edition or explicit fallback evidence; reject unsupported locale when fallback not authorized.
- Inputs: Locale tag, edition, explicit fallback chain.
- Outputs: Locale configuration.
- Invariant: No implicit system locale.
- Failure: Unknown tag or fallback cycle.
- Acceptance: Missing locale fails absent explicit fallback. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-245 — `src/internationalisation/locale/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate internationalisation/locale module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/internationalisation/locale/identity.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-246 — `src/internationalisation/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate internationalisation module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/internationalisation/compatibility/mod.rs, src/internationalisation/currency/mod.rs, src/internationalisation/dates/mod.rs, src/internationalisation/locale/mod.rs, src/internationalisation/numbers/mod.rs, src/internationalisation/text/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-247 — `src/internationalisation/numbers/formatting.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Format exact numeric values. Format exact decimal with explicit display rounding and grouping; no floating point conversion.
- Inputs: Decimal, locale rules, display precision policy.
- Outputs: Text and rounding evidence.
- Invariant: Display rounding never changes stored value.
- Failure: Unsupported pattern or forbidden loss.
- Acceptance: 0.0000001 retained despite shorter display. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-248 — `src/internationalisation/numbers/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate internationalisation/numbers module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/internationalisation/numbers/formatting.rs, src/internationalisation/numbers/parsing.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-249 — `src/internationalisation/numbers/parsing.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Parse locale-specific numeric text. Parse using explicit locale grammar; reject ambiguous separators and preserve exact numeric value.
- Inputs: Text, pinned locale rules, grouping policy.
- Outputs: Exact decimal or typed failure.
- Invariant: No guessing ambiguous separators.
- Failure: Malformed grouping or ambiguous locale.
- Acceptance: 1,234 requires explicit locale. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-250 — `src/internationalisation/text/direction.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Provide safe bidirectional presentation. Apply display isolation without changing canonical identifier bytes; reject unsafe control sequences according to supplied policy.
- Inputs: Text, direction policy, context.
- Outputs: Display representation with isolation.
- Invariant: Do not modify canonical identifier bytes.
- Failure: Invalid control policy.
- Acceptance: Mixed RTL and numeric identifier preserves logical order. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-251 — `src/internationalisation/text/messages.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Resolve typed message templates. Validate typed template arguments; missing monetary argument fails rather than substituting zero.
- Inputs: Message ID, locale edition, typed arguments.
- Outputs: Rendered message or missing-template error.
- Invariant: No executable template code or sensitive default interpolation.
- Failure: Missing argument or incompatible type.
- Acceptance: Missing amount argument fails rather than displaying zero. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-252 — `src/internationalisation/text/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate internationalisation/text module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/internationalisation/text/direction.rs, src/internationalisation/text/messages.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

## Batch 33 release gate

Verify bitemporal jurisdiction evidence, classification hierarchy and crosswalk ambiguity, partial standards supersession, jurisdiction-specific adoption, exact locale parsing and presentation isolation. No interface grants legal authority, compliance certification, accounting recognition or persistence. Six-decimal journal interchange remains unchanged; no internal scale cap.


## Batch 34 — Commodities, Contracts, Financial Instruments and Economic Events interface dispositions

Physical modules remain private by default. Public operations below are reviewed facade candidates, not approved Rust signatures. Reference evidence is not authorization. All numerical operations delegate to shared exact foundations.

### FC-253 — `src/commodities/delivery/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate commodities/delivery module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/commodities/delivery/reference.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-254 — `src/commodities/delivery/reference.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe delivery basis. Bind delivery location, period and basis to an edition; do not arrange shipment.
- Inputs: Location, period, delivery convention edition.
- Outputs: Qualified delivery reference.
- Invariant: No assertion of delivery completion.
- Failure: Missing location or invalid interval.
- Acceptance: Different delivery locations remain distinct. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-255 — `src/commodities/grades/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate commodities/grades module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/commodities/grades/specifications.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-256 — `src/commodities/grades/specifications.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Define versioned grade requirements. Require grade edition and measurable criteria with units; distinguish missing measurement from failure.
- Inputs: Commodity ID, grade edition, measurable predicates.
- Outputs: Grade specification.
- Invariant: No inferred grade from price.
- Failure: Invalid predicate or unit.
- Acceptance: Changed grade thresholds retain old edition. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-257 — `src/commodities/history/mapping.rs`

- Exposure: Compatibility-only facade.
- Interface boundary: Resolve historical commodity aliases. Resolve aliases using effective date and reference edition; preserve ambiguous candidates.
- Inputs: Code, namespace, date, edition.
- Outputs: Identity candidates.
- Invariant: No silent alias selection.
- Failure: Ambiguous or absent mapping.
- Acceptance: Reused code resolves only with evidence. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-258 — `src/commodities/history/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate commodities/history module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/commodities/history/mapping.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-259 — `src/commodities/identity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate commodities/identity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/commodities/identity/registry.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-260 — `src/commodities/identity/registry.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate commodity identities. Require stable commodity identity independent of grade and mutable code.
- Inputs: Issuer, commodity ID, edition, provenance.
- Outputs: Immutable registry.
- Invariant: Names not identity.
- Failure: Conflicting definition.
- Acceptance: Same name different grades not merged. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-261 — `src/commodities/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate commodities module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/commodities/delivery/mod.rs, src/commodities/grades/mod.rs, src/commodities/history/mod.rs, src/commodities/identity/mod.rs, src/commodities/pricing/mod.rs, src/commodities/quality/mod.rs, src/commodities/quantity/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-262 — `src/commodities/pricing/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate commodities/pricing module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/commodities/pricing/reference.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-263 — `src/commodities/pricing/reference.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe quotation basis. Bind quotation currency, unit, grade and delivery basis; do not select market price.
- Inputs: Commodity grade, delivery, currency, quantity unit.
- Outputs: Qualified quote reference.
- Invariant: No market observation fabrication.
- Failure: Missing basis or incompatible unit.
- Acceptance: Price per tonne not price per kilogram. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-264 — `src/commodities/quality/evidence.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Bind measured quality to grade. Return qualified measurement evidence and comparison result; missing evidence remains unresolved.
- Inputs: Measurement, method, uncertainty, grade edition.
- Outputs: Evidence with predicate outcomes.
- Invariant: Unknown measurement not pass.
- Failure: Incompatible units or missing evidence.
- Acceptance: Missing moisture measurement remains unresolved. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-265 — `src/commodities/quality/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate commodities/quality module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/commodities/quality/evidence.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-266 — `src/commodities/quantity/basis.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent gross net and dry quantity basis. Require moisture or other contextual evidence for gross-to-dry conversion; delegate arithmetic to Units.
- Inputs: Quantity, unit, basis, contextual evidence.
- Outputs: Qualified quantity.
- Invariant: No implicit moisture or density assumption.
- Failure: Missing conversion evidence.
- Acceptance: Wet mass cannot silently become dry mass. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-267 — `src/commodities/quantity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate commodities/quantity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/commodities/quantity/basis.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-268 — `src/contracts/amendments/lineage.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate amendment lineage. Validate predecessor identity and acyclic revision lineage; never overwrite earlier terms.
- Inputs: Prior revision, successor, effective date, scope.
- Outputs: Revision graph.
- Invariant: No destructive rewrite.
- Failure: Cycle or conflicting successor.
- Acceptance: Backdated amendment preserves earlier knowledge. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-269 — `src/contracts/amendments/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate contracts/amendments module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/contracts/amendments/lineage.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-270 — `src/contracts/evidence/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate contracts/evidence module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/contracts/evidence/validation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-271 — `src/contracts/evidence/validation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate contract evidence references. Check evidence references and edition binding; digest does not prove legal enforceability.
- Inputs: Revision, source digest, provenance, completeness.
- Outputs: Evidence status.
- Invariant: Digest not proof of enforceability.
- Failure: Missing source or mismatch.
- Acceptance: Matching digest alone cannot establish consent. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-272 — `src/contracts/identity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate contracts/identity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/contracts/identity/revisions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-273 — `src/contracts/identity/revisions.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Identify contract and immutable revisions. Separate stable contract identity from immutable revision identity; reject mismatched revision.
- Inputs: Namespace, contract ID, revision, dates.
- Outputs: Qualified revision reference.
- Invariant: Revision distinct from identity.
- Failure: Conflicting revision binding.
- Acceptance: Same contract retains multiple revisions. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-274 — `src/contracts/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate contracts module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-275 — `src/contracts/terms/consideration.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe promised consideration. Represent monetary and nonmonetary consideration using canonical Money and Quantity; no settlement.
- Inputs: Party reference, amount or quantity, currency or unit.
- Outputs: Typed consideration term.
- Invariant: Promise not settlement.
- Failure: Missing unit or party.
- Acceptance: Noncash consideration remains noncash. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-276 — `src/contracts/terms/contingencies.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe conditional terms. Return satisfied, unsatisfied or unresolved from supplied evidence; unknown must not activate obligations.
- Inputs: Predicate reference, triggering evidence, alternative terms.
- Outputs: Conditional term with unresolved state.
- Invariant: Unknown condition not false.
- Failure: Invalid predicate or missing branch.
- Acceptance: Unknown trigger cannot activate payment. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-277 — `src/contracts/terms/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate contracts/terms module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/contracts/terms/consideration.rs, src/contracts/terms/contingencies.rs, src/contracts/terms/rights.rs, src/contracts/terms/schedules.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-278 — `src/contracts/terms/rights.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe rights and obligations. Bind parties, rights and obligations to term revision; no legal enforcement or accounting recognition.
- Inputs: Parties, resource, direction, scope, validity.
- Outputs: Typed term references.
- Invariant: No legal enforcement decision.
- Failure: Missing party or invalid scope.
- Acceptance: Right and obligation retain distinct directions. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-279 — `src/contracts/terms/schedules.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe contractual schedule. Return dated contractual schedule using explicit calendar conventions; no automatic payment.
- Inputs: Dates, recurrence, calendar edition, term reference.
- Outputs: Schedule occurrences.
- Invariant: No posting or automatic settlement.
- Failure: Invalid recurrence or resource exhaustion.
- Acceptance: Holiday adjustment uses pinned calendar. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-280 — `src/financial_instruments/classification/evidence.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Bind instrument classification evidence. Return classification evidence tied to scheme edition; no accounting classification decision.
- Inputs: Instrument revision, scheme edition, source.
- Outputs: Classification references.
- Invariant: No accounting classification verdict.
- Failure: Missing or ambiguous mapping.
- Acceptance: Multiple candidates remain visible. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-281 — `src/financial_instruments/classification/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_instruments/classification module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_instruments/classification/evidence.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-282 — `src/financial_instruments/history/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_instruments/history module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_instruments/history/revisions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-283 — `src/financial_instruments/history/revisions.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Preserve instrument term changes. Preserve term editions and effective dates; reject silent replacement of historical terms.
- Inputs: Prior revision, successor, effective and recorded dates.
- Outputs: Versioned lineage.
- Invariant: No retroactive overwrite.
- Failure: Cycle or conflicting revision.
- Acceptance: Earlier as-known terms remain reproducible. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-284 — `src/financial_instruments/identity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_instruments/identity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_instruments/identity/registry.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-285 — `src/financial_instruments/identity/registry.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Identify instruments and term editions. Resolve instrument identity independently of ticker; ambiguous ticker lookup fails explicitly.
- Inputs: Namespace, ID, issuer reference, revision.
- Outputs: Validated instrument reference.
- Invariant: Ticker not identity.
- Failure: Conflicting binding.
- Acceptance: Reused ticker not merged. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-286 — `src/financial_instruments/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_instruments module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_instruments/classification/mod.rs, src/financial_instruments/history/mod.rs, src/financial_instruments/identity/mod.rs, src/financial_instruments/terms/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-287 — `src/financial_instruments/terms/cash_flows.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe conditional cash-flow terms. Return conditional cash-flow terms with currency, timing and fixing references; missing fixing is unresolved.
- Inputs: Amount expression, currency, date, condition.
- Outputs: Cash-flow candidates.
- Invariant: No actual settlement assertion.
- Failure: Unknown condition or currency.
- Acceptance: Unresolved coupon not zero. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-288 — `src/financial_instruments/terms/collective.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe pooled instrument terms. Represent pooled instrument participation and redemption terms; no portfolio management.
- Inputs: Unit rights, pool reference, redemption terms.
- Outputs: Collective instrument descriptor.
- Invariant: No NAV calculation.
- Failure: Missing unit rights.
- Acceptance: Redemption restriction retained. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-289 — `src/financial_instruments/terms/contingent.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe contingent instrument obligations. Represent contingent obligation and trigger evidence; unresolved trigger is not zero liability.
- Inputs: Trigger evidence, cap, currency, expiry.
- Outputs: Conditional payoff terms.
- Invariant: Unknown trigger not satisfied.
- Failure: Missing evidence or invalid cap.
- Acceptance: Guarantee not automatically paid. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-290 — `src/financial_instruments/terms/debt.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe debt instrument terms. Validate principal, rate convention and maturity references; delegate discounting to Financial Mathematics.
- Inputs: Principal, rate convention, maturity, schedule.
- Outputs: Debt descriptor.
- Invariant: No accrual posting.
- Failure: Invalid maturity or missing convention.
- Acceptance: Floating coupon without fixing unresolved. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-291 — `src/financial_instruments/terms/derivatives.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe derivative payoff expression. Represent payoff expression with typed underlying and strike; exact intrinsic payoff only when inputs qualify.
- Inputs: Underlying reference, strike, exercise terms, notional.
- Outputs: Typed payoff expression.
- Invariant: No valuation or execution.
- Failure: Incompatible units or unknown underlying.
- Acceptance: Option payoff at strike exactly zero. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-292 — `src/financial_instruments/terms/equity.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe equity instrument rights. Represent equity rights and distribution conditions; no recognition or ownership registry mutation.
- Inputs: Class, voting and distribution terms, issuer.
- Outputs: Equity descriptor.
- Invariant: No ownership register or dividend declaration.
- Failure: Missing class or rights.
- Acceptance: Preferred and ordinary rights distinct. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-293 — `src/financial_instruments/terms/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_instruments/terms module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_instruments/terms/cash_flows.rs, src/financial_instruments/terms/collective.rs, src/financial_instruments/terms/contingent.rs, src/financial_instruments/terms/debt.rs, src/financial_instruments/terms/derivatives.rs, src/financial_instruments/terms/equity.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-294 — `src/economic_events/effects/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate economic_events/effects module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/economic_events/effects/references.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-295 — `src/economic_events/effects/references.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Reference proposed or observed effects. Distinguish proposed effects from observed commitment references; never mint commitment receipts.
- Inputs: Occurrence ID, effect ID, status, evidence.
- Outputs: Typed effect reference.
- Invariant: No ledger receipt fabrication.
- Failure: Missing occurrence or contradictory status.
- Acceptance: Proposed effect not committed. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-296 — `src/economic_events/evidence/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate economic_events/evidence module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/economic_events/evidence/provenance.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-297 — `src/economic_events/evidence/provenance.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Bind occurrence source evidence. Bind source identity, evidence digest and edition; provenance alone is not authorization.
- Inputs: Source ID, digest, acquisition context, revision.
- Outputs: Provenance reference.
- Invariant: Digest not truth or authorization.
- Failure: Missing source or digest mismatch.
- Acceptance: Conflicting observations retained. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-298 — `src/economic_events/facts/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate economic_events/facts module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/economic_events/facts/resources.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-299 — `src/economic_events/facts/resources.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe resource changes. Represent resource changes with compatible units and occurrence reference; no inventory mutation.
- Inputs: Resource ID, quantity, unit, direction, parties.
- Outputs: Typed resource fact.
- Invariant: No accounting recognition.
- Failure: Missing unit or ambiguous direction.
- Acceptance: Physical movement not automatically expense. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-300 — `src/economic_events/identity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate economic_events/identity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/economic_events/identity/occurrence.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-301 — `src/economic_events/identity/occurrence.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Identify economic occurrence. Use stable occurrence identity independent of amount equality; do not deduplicate financial transactions.
- Inputs: Namespace, occurrence ID, source reference.
- Outputs: Stable occurrence reference.
- Invariant: Not ledger idempotency authority.
- Failure: Conflicting identity binding.
- Acceptance: Two identical amounts may be distinct occurrences. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-302 — `src/economic_events/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate economic_events module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/economic_events/effects/mod.rs, src/economic_events/evidence/mod.rs, src/economic_events/facts/mod.rs, src/economic_events/identity/mod.rs, src/economic_events/relationships/mod.rs, src/economic_events/taxonomy/mod.rs, src/economic_events/temporal/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-303 — `src/economic_events/relationships/causality.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Describe causal relationships. Validate directed causal relationships and reject causal cycles; do not infer ledger ordering.
- Inputs: Occurrence IDs, relation, evidence.
- Outputs: Typed causal graph.
- Invariant: Temporal order alone not causation.
- Failure: Dangling edge or causal cycle.
- Acceptance: Later observation may describe earlier cause. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-304 — `src/economic_events/relationships/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate economic_events/relationships module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/economic_events/relationships/causality.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-305 — `src/economic_events/taxonomy/kinds.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Resolve versioned event kind. Resolve event kind against pinned taxonomy edition; unknown kind remains explicit.
- Inputs: Scheme, edition, kind ID.
- Outputs: Qualified event classification.
- Invariant: No automatic journal mapping.
- Failure: Unknown kind or edition.
- Acceptance: New kind extensible without hardcoded enum. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-306 — `src/economic_events/taxonomy/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate economic_events/taxonomy module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/economic_events/taxonomy/kinds.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-307 — `src/economic_events/temporal/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate economic_events/temporal module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/economic_events/temporal/occurrence.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-308 — `src/economic_events/temporal/occurrence.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent occurrence and knowledge times. Preserve effective and knowledge times independently; no wall-clock proof of commitment order.
- Inputs: Effective interval, observed time, recorded time.
- Outputs: Temporal evidence.
- Invariant: No ledger ordering inferred.
- Failure: Invalid interval or missing required time.
- Acceptance: Late recording preserves effective date. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

## Batch 34 release gate

Verify commodity basis compatibility, immutable contract and instrument revisions, unresolved contingencies, distinct occurrence identities and proposed versus committed effects. No interface grants legal enforcement, settlement, accounting recognition or persistence. Six-decimal journal interchange remains unchanged; no internal scale cap.


## Batch 35 — Financial Mathematics, Statistics and Actuarial interface dispositions

Physical modules remain private by default. Public operations below are reviewed facade candidates, not approved Rust signatures. Reference evidence is not authorization. All numerical operations delegate to shared exact foundations.

### FC-309 — `src/financial_math/cash_flows/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math/cash_flows module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/cash_flows/present_value.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-310 — `src/financial_math/cash_flows/present_value.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Calculate dated cash-flow present value. Require dated cash flows in compatible currencies and pinned discount factors; return exact or bounded value without posting.
- Inputs: Cash flows, valuation date, discount factors, currency.
- Outputs: Exact or bounded present value.
- Invariant: No summing incompatible currencies.
- Failure: Missing factor or incompatible currency.
- Acceptance: 100 discounted by 4/5 equals 80. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-311 — `src/financial_math/curves/interpolation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Apply financial curve conventions. Require ordered unique knots and explicit interpolation/extrapolation convention; delegate numerical interpolation.
- Inputs: Ordered knots, query maturity, interpolation convention.
- Outputs: Qualified factor and error bound.
- Invariant: No implicit extrapolation.
- Failure: Duplicate knots or unsupported extrapolation.
- Acceptance: Exact knot query returns original value. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-312 — `src/financial_math/curves/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math/curves module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/curves/interpolation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-313 — `src/financial_math/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/cash_flows/mod.rs, src/financial_math/curves/mod.rs, src/financial_math/rates/mod.rs, src/financial_math/results/mod.rs, src/financial_math/schedules/mod.rs, src/financial_math/sensitivity/mod.rs, src/financial_math/solvers/mod.rs, src/financial_math/time_value/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-314 — `src/financial_math/rates/conventions.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent rate quotation conventions. Bind rate quotation, compounding and day-count edition; distinguish nominal and effective rates.
- Inputs: Rate, compounding basis, day-count edition.
- Outputs: Qualified rate convention.
- Invariant: Nominal and effective rates distinct.
- Failure: Missing basis or invalid domain.
- Acceptance: Zero rate converts exactly to zero. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-315 — `src/financial_math/rates/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math/rates module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/rates/conventions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-316 — `src/financial_math/results/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math/results module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/results/quantisation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-317 — `src/financial_math/results/quantisation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Apply authorized financial result quantization. Require authorized quantum and rounding rule; return residual and reject ambiguous rounding bounds.
- Inputs: Exact or bounded result, target quantum, rounding rule.
- Outputs: Quantized value and residual evidence.
- Invariant: No implicit rounding.
- Failure: Unresolved rounding interval.
- Acceptance: Half-even tie resolves only with sufficient evidence. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-318 — `src/financial_math/schedules/amortisation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Calculate contractual amortisation schedule. Return dated principal and interest components with exact principal conservation; no payment execution.
- Inputs: Principal, rate, dates, payment rule.
- Outputs: Schedule with principal and interest components.
- Invariant: Principal conservation and explicit residual.
- Failure: Invalid schedule or nonconvergence.
- Acceptance: Zero-interest equal principal schedule conserves principal. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-319 — `src/financial_math/schedules/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math/schedules module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/schedules/amortisation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-320 — `src/financial_math/sensitivity/derivatives.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Calculate financial sensitivity. Bind parameter units and differentiation convention; expose discontinuity and certified error.
- Inputs: Qualified model, parameter, differentiation convention.
- Outputs: Derivative or bounded estimate.
- Invariant: Units and perturbation recorded.
- Failure: Discontinuity or unbounded error.
- Acceptance: Linear payoff slope exact away from kink. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-321 — `src/financial_math/sensitivity/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math/sensitivity module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/sensitivity/derivatives.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-322 — `src/financial_math/solvers/irr.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Solve cash-flow yield equation. Require explicit search domain and budget; return discovered roots and coverage limitations, never assume uniqueness.
- Inputs: Dated signed flows, search domain, precision budget.
- Outputs: Root candidates and convergence evidence.
- Invariant: No assumption of unique root.
- Failure: No root, multiple roots or exhausted search.
- Acceptance: Flows -100,230,-132 have roots 10% and 20% for equal periods. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-323 — `src/financial_math/solvers/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math/solvers module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/solvers/irr.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-324 — `src/financial_math/time_value/discounting.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Compute discount and accumulation factors. Validate admissible rate domain and exact time fraction; delegate fractional powers to shared approximation.
- Inputs: Rate convention, exact time fraction, precision context.
- Outputs: Exact rational or certified factor.
- Invariant: Positive admissible factor; no float fallback.
- Failure: Invalid rate domain or exhausted precision.
- Acceptance: Zero rate yields factor one. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-325 — `src/financial_math/time_value/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate financial_math/time_value module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/financial_math/time_value/discounting.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-326 — `src/statistics/aggregation/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/aggregation module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/aggregation/scenarios.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-327 — `src/statistics/aggregation/scenarios.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Aggregate weighted scenario outcomes. Require compatible units and qualified weights; preserve scenario provenance and missing outcomes.
- Inputs: Outcomes, weights, units, scenario IDs.
- Outputs: Expectation and provenance.
- Invariant: No incompatible units or silent normalization.
- Failure: Invalid weights or missing outcome.
- Acceptance: Equal weights on 2 and 4 yield 3. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-328 — `src/statistics/descriptive/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/descriptive module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/descriptive/moments.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-329 — `src/statistics/descriptive/moments.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Compute descriptive moments. Declare population or sample convention and degrees of freedom; reject undefined moments.
- Inputs: Observations, weights, population or sample convention.
- Outputs: Mean and variance with exactness evidence.
- Invariant: Sample and population denominators distinct.
- Failure: Empty sample or undefined degrees of freedom.
- Acceptance: Population variance of 1 and 3 equals 1. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-330 — `src/statistics/distributions/continuous.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate continuous distribution functions. Return bounded continuous distribution evaluations with explicit parameter domain and tail error.
- Inputs: Distribution edition, parameters, argument, precision.
- Outputs: Bounded density or probability.
- Invariant: CDF monotone within certified bounds.
- Failure: Invalid parameters or insufficient precision.
- Acceptance: CDF bounds remain within zero and one. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-331 — `src/statistics/distributions/discrete.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate discrete probability masses. Validate discrete support and exact probability mass; distinguish mass from density.
- Inputs: Support, parameters, outcome.
- Outputs: Exact or bounded mass.
- Invariant: Mass nonnegative and normalized.
- Failure: Invalid support or parameters.
- Acceptance: Fair two-outcome mass is 1/2 each. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-332 — `src/statistics/distributions/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/distributions module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/distributions/continuous.rs, src/statistics/distributions/discrete.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-333 — `src/statistics/estimation/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/estimation module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/estimation/regression.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-334 — `src/statistics/estimation/regression.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Fit qualified regression model. Expose rank deficiency and residual evidence; never fabricate coefficients for singular design.
- Inputs: Design matrix, response, weights, method.
- Outputs: Coefficients and diagnostics.
- Invariant: No silent rank deficiency.
- Failure: Singular design or convergence failure.
- Acceptance: Constant predictor with intercept reports rank deficiency. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-335 — `src/statistics/forecasting/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/forecasting module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/forecasting/time_series.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-336 — `src/statistics/forecasting/time_series.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate versioned time-series model. Pin training cutoff, horizon and model edition; prevent future observation leakage.
- Inputs: Ordered observations, model edition, horizon.
- Outputs: Forecast and uncertainty evidence.
- Invariant: No future observation leakage.
- Failure: Missing time policy or invalid model.
- Acceptance: Training cutoff excludes later observations. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-337 — `src/statistics/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-338 — `src/statistics/probability/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/probability module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/probability/weights.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-339 — `src/statistics/probability/weights.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate probability weights. Validate nonnegative weights and exact or certified normalization; no implicit renormalization.
- Inputs: Exact or bounded weights, normalization policy.
- Outputs: Qualified distribution weights.
- Invariant: Nonnegative and total one unless explicit normalization.
- Failure: Negative or zero total.
- Acceptance: Weights 1/3 and 2/3 sum exactly to one. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-340 — `src/statistics/ranking/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/ranking module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/ranking/quantiles.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-341 — `src/statistics/ranking/quantiles.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Compute convention-specific quantiles. Require quantile convention and ordered sample semantics; expose interpolation edition.
- Inputs: Ordered sample, probability, interpolation edition.
- Outputs: Quantile with convention evidence.
- Invariant: No hidden interpolation choice.
- Failure: Empty sample or invalid probability.
- Acceptance: Median of 1 and 3 under midpoint convention is 2. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-342 — `src/statistics/sampling/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/sampling module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/sampling/reproducibility.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-343 — `src/statistics/sampling/reproducibility.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Specify reproducible sampling stream. Bind algorithm edition, seed, stream and draw index; partition-independent replay, not cryptographic randomness.
- Inputs: Algorithm edition, seed, stream ID, draw index.
- Outputs: Deterministic sample evidence.
- Invariant: No use as security randomness.
- Failure: Unsupported edition or exhausted stream.
- Acceptance: Same seed and stream reproduce draws independent of partition. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-344 — `src/statistics/uncertainty/intervals.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Construct qualified uncertainty intervals. Distinguish confidence, prediction and numerical error intervals; expose assumptions and coverage basis.
- Inputs: Estimate, method, coverage, assumptions.
- Outputs: Interval and interpretation.
- Invariant: Confidence not prediction or numerical error.
- Failure: Invalid coverage or missing assumptions.
- Acceptance: Coverage outside zero to one rejected. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-345 — `src/statistics/uncertainty/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate statistics/uncertainty module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/statistics/uncertainty/intervals.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-346 — `src/actuarial/annuities/life_contingent.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Calculate life-contingent annuity value. Bind benefit timing, survival and discount evidence; return expected value, not settled cash flow.
- Inputs: Payment schedule, survival probabilities, discount factors.
- Outputs: Exact or bounded expected present value.
- Invariant: Payment timing explicit.
- Failure: Missing mortality or discount evidence.
- Acceptance: Certain survival reduces to ordinary annuity. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-347 — `src/actuarial/annuities/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial/annuities module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/annuities/life_contingent.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-348 — `src/actuarial/assumptions/editions.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Bind immutable actuarial assumption sets. Require immutable assumption edition and effective/knowledge dates; no automatic adoption.
- Inputs: Table editions, improvement model, effective and recorded dates.
- Outputs: Qualified assumption snapshot.
- Invariant: No retrospective overwrite.
- Failure: Missing edition or contradictory validity.
- Acceptance: Revised mortality retains earlier valuation basis. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-349 — `src/actuarial/assumptions/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial/assumptions module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/assumptions/editions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-350 — `src/actuarial/cash_flows/contingencies.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate contingent expected cash flows. Require qualified trigger and benefit evidence; unknown contingency remains unresolved.
- Inputs: Benefit terms, transition probabilities, timing.
- Outputs: Expected cash-flow candidates.
- Invariant: Expectation not actual payment.
- Failure: Unknown trigger or incompatible currency.
- Acceptance: Zero event probability gives zero expected benefit. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-351 — `src/actuarial/cash_flows/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial/cash_flows module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/cash_flows/contingencies.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-352 — `src/actuarial/experience/assumption_changes.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Compare experience and assumption revisions. Bind exposure and comparable assumption editions; zero exposure yields undefined rate.
- Inputs: Observed exposures, events, old and new assumptions.
- Outputs: Experience diagnostics and attribution.
- Invariant: No automatic assumption adoption.
- Failure: Missing exposure or incomparable basis.
- Acceptance: Zero exposure yields undefined rate not zero. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-353 — `src/actuarial/experience/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial/experience module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/experience/assumption_changes.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-354 — `src/actuarial/life_tables/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial/life_tables module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/life_tables/validation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-355 — `src/actuarial/life_tables/validation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Validate mortality and survival tables. Validate age basis, probability bounds and survival consistency before constructing qualified table.
- Inputs: Age basis, qx, lx, table edition.
- Outputs: Qualified life table.
- Invariant: Probabilities bounded and survival nonincreasing.
- Failure: Inconsistent table or missing required age.
- Acceptance: qx greater than one rejected. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-356 — `src/actuarial/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/annuities/mod.rs, src/actuarial/assumptions/mod.rs, src/actuarial/cash_flows/mod.rs, src/actuarial/experience/mod.rs, src/actuarial/life_tables/mod.rs, src/actuarial/models/mod.rs, src/actuarial/results/mod.rs, src/actuarial/survival/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-357 — `src/actuarial/models/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial/models module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/models/projection.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-358 — `src/actuarial/models/projection.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Project multi-state actuarial model. Require qualified transition matrix and initial state; conserve probability mass and expose incomplete projection.
- Inputs: Initial state, transition assumptions, horizon, scenario.
- Outputs: State probabilities and expected flows.
- Invariant: Probability mass conserved.
- Failure: Invalid transition or resource exhaustion.
- Acceptance: Absorbing death state cannot return to alive. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-359 — `src/actuarial/results/assurance.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Bind actuarial results to reproducibility evidence. Bind result to model, assumptions, input digest and numerical bounds; no regulatory certification claim.
- Inputs: Model edition, assumptions, inputs, numerical bounds.
- Outputs: Qualified result evidence.
- Invariant: No regulatory certification claim.
- Failure: Missing provenance or unresolved precision.
- Acceptance: Changed assumption edition changes result evidence. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-360 — `src/actuarial/results/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial/results module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/results/assurance.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-361 — `src/actuarial/survival/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate actuarial/survival module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/actuarial/survival/transitions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-362 — `src/actuarial/survival/transitions.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Compute survival and state transitions. Require qualified table and transition convention; preserve conditional survival products and reject unsupported ages.
- Inputs: Qualified table, interval, transition convention.
- Outputs: Survival or transition probabilities.
- Invariant: No negative mass or implicit interpolation.
- Failure: Unsupported age or invalid transition.
- Acceptance: Survival over two periods equals product of conditional survivals. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

## Batch 35 release gate

Verify exact principal conservation, multiple IRR roots, probability mass conservation, deterministic draw assignment, rank deficiency, assumption revision and certified numerical bounds. No interface grants accounting recognition, settlement, actuarial certification or insurance administration. Six-decimal journal interchange remains unchanged; no internal scale cap.


## Batch 36 — Market Data and Valuation interface dispositions

Physical modules remain private by default. Public operations below are reviewed facade candidates, not approved Rust signatures. Reference evidence is not authorization. All numerical operations delegate to shared exact foundations.

### FC-363 — `src/market_data/curves/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data/curves module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/curves/observations.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-364 — `src/market_data/curves/observations.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent observed curve knots without fitting. Require ordered unique maturities, explicit quotation basis and observation identities; return observed knots without interpolation or fitting.
- Inputs: Instrument, maturity, quote basis, observations.
- Outputs: Versioned observed curve.
- Invariant: Unique qualified knots; no inferred prices.
- Failure: Conflicting knots or missing basis.
- Acceptance: Duplicate maturity with conflicting values is unresolved. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-365 — `src/market_data/datasets/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data/datasets module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/datasets/portability.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-366 — `src/market_data/datasets/portability.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Export and verify portable observation datasets. Bind dataset edition, manifest and canonical digests; reject missing or altered members; integrity does not establish provider authority.
- Inputs: Records, schema edition, manifest and digest.
- Outputs: Verified dataset or explicit incomplete status.
- Invariant: Original evidence bytes retained.
- Failure: Digest mismatch or missing record.
- Acceptance: Truncated dataset cannot verify. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-367 — `src/market_data/exchange_rates/authority.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent rate source and approval evidence separately. Keep provider provenance distinct from approval evidence; require matching rate identity, scope and validity; never grant approval.
- Inputs: Directed rate, source, effective time, external approval reference.
- Outputs: Qualified observation with authority reference.
- Invariant: Observation never grants posting authority.
- Failure: Missing source or inconsistent orientation.
- Acceptance: Market quote alone cannot become approved posting rate. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-368 — `src/market_data/exchange_rates/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data/exchange_rates module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/exchange_rates/authority.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-369 — `src/market_data/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-370 — `src/market_data/observations/identity.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Identify immutable observations. Bind provider namespace, observation identifier and immutable revision; equal prices do not establish identical observations.
- Inputs: Provider namespace, instrument, source record, revision.
- Outputs: Scoped observation identity.
- Invariant: Equal prices do not imply equal observations.
- Failure: Conflicting identity payload.
- Acceptance: Two providers quoting same price remain distinct. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-371 — `src/market_data/observations/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data/observations module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/observations/identity.rs, src/market_data/observations/time.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-372 — `src/market_data/observations/time.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Represent observation and receipt times. Require explicit observation and receipt instants and time basis; preserve late arrival and prevent future knowledge leakage.
- Inputs: Effective time, publication time, receipt time, precision.
- Outputs: Qualified temporal evidence.
- Invariant: No look-ahead in as-known selection.
- Failure: Missing required time or ambiguous timezone.
- Acceptance: Late publication excluded from earlier as-known query. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-373 — `src/market_data/quality/eligibility.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate supplied observation eligibility policy. Return eligible, ineligible or unresolved with policy edition and reasons; missing freshness evidence cannot pass.
- Inputs: Observation, freshness policy, cutoff, quality evidence.
- Outputs: Eligible, ineligible or unresolved with reasons.
- Invariant: No universal hardcoded staleness threshold.
- Failure: Missing policy or timestamp.
- Acceptance: Expired quote rejected under supplied policy. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-374 — `src/market_data/quality/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data/quality module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/quality/eligibility.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-375 — `src/market_data/quotes/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data/quotes module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/quotes/normalisation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-376 — `src/market_data/quotes/normalisation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Normalize quote units and basis losslessly. Require compatible currency, unit, grade and delivery basis; preserve original bid and ask and exact conversion residuals.
- Inputs: Bid, ask, currency, quantity basis, quote convention.
- Outputs: Qualified quote and original representation.
- Invariant: No silent midpoint or inversion.
- Failure: Incompatible units or invalid spread under declared convention.
- Acceptance: Bid 99 ask 101 preserved separately. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-377 — `src/market_data/selection/evidence.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Select observations under explicit policy. Require explicit selection policy and as-known cutoff; preserve ties and conflicts rather than choose by input order.
- Inputs: Eligible candidates, ranking rule, cutoff.
- Outputs: Selected observation references and rejected alternatives.
- Invariant: No silent tie resolution.
- Failure: Unresolved tie or missing eligible observation.
- Acceptance: Equal priority conflicting quotes remain unresolved. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-378 — `src/market_data/selection/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data/selection module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/selection/evidence.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-379 — `src/market_data/series/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate market_data/series module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/market_data/series/revisions.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-380 — `src/market_data/series/revisions.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Maintain immutable observation revision semantics. Bind revision to predecessor and knowledge interval; reject cycles and preserve original observations.
- Inputs: Original identity, revision, correction reason, recorded time.
- Outputs: Revision lineage.
- Invariant: No overwrite of historical evidence.
- Failure: Cycle or conflicting revision.
- Acceptance: Earlier as-known query returns earlier revision. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-381 — `src/valuation/approaches/cost.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate supplied cost approach model. Require qualified replacement cost and adjustment evidence in compatible units; expose residuals and no recognition decision.
- Inputs: Replacement cost, deterioration evidence, units, currency.
- Outputs: Qualified measurement and assumptions.
- Invariant: No implicit depreciation or accounting posting.
- Failure: Missing adjustment evidence.
- Acceptance: Cost 100 less qualified adjustment 20 equals 80. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-382 — `src/valuation/approaches/income.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate income approach using shared financial mathematics. Bind dated cash flows, discount convention and model edition; delegate discounting to Financial Mathematics; return exact or certified bounds.
- Inputs: Forecast cash flows, discount basis, terminal assumptions.
- Outputs: Present value with uncertainty evidence.
- Invariant: No duplicate discount engine.
- Failure: Missing factor or incompatible currency.
- Acceptance: 100 at factor 4/5 yields 80. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-383 — `src/valuation/approaches/market.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate comparable market approach. Require comparable observations and explicit adjustment basis; reject unsupported comparability and retain selection provenance.
- Inputs: Qualified comparables, adjustment model, measurement basis.
- Outputs: Measurement and comparable references.
- Invariant: No invented comparable or automatic midpoint.
- Failure: Missing comparable or adjustment evidence.
- Acceptance: Unqualified comparable excluded with reason. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-384 — `src/valuation/approaches/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation/approaches module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/approaches/cost.rs, src/valuation/approaches/income.rs, src/valuation/approaches/market.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-385 — `src/valuation/history/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation/history module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/history/reproduction.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-386 — `src/valuation/history/reproduction.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Reproduce historical measurement from pinned evidence. Require pinned model edition, inputs, assumptions and numerical policy; reject unavailable historical evidence rather than substitute current values.
- Inputs: Model edition, input snapshot, precision and policy.
- Outputs: Reproduced result or explicit mismatch.
- Invariant: No substitution of latest observation.
- Failure: Unavailable edition or digest mismatch.
- Acceptance: Later quote cannot change pinned historical result. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-387 — `src/valuation/inputs/evidence.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Bind measurement inputs and assumptions. Bind input identity, edition, units, effective and knowledge dates; distinguish missing assumptions from zero.
- Inputs: Observation references, currency, units, dates, model assumptions.
- Outputs: Qualified input snapshot.
- Invariant: Missing distinct from zero; no future leakage.
- Failure: Missing required evidence or incompatible basis.
- Acceptance: Missing discount rate fails rather than zero. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-388 — `src/valuation/inputs/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation/inputs module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/inputs/evidence.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-389 — `src/valuation/measurement/hierarchy.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Classify input observability under supplied measurement policy. Require supplied hierarchy policy and input observability evidence; return classification and reasons without asserting regulatory compliance.
- Inputs: Input evidence, hierarchy edition, significance rule.
- Outputs: Classification and rationale.
- Invariant: No universal hierarchy across standards.
- Failure: Missing policy or unresolved significance.
- Acceptance: Significant unobservable input cannot be labelled observable solely by other inputs. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-390 — `src/valuation/measurement/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation/measurement module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/measurement/hierarchy.rs, src/valuation/measurement/recoverable.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-391 — `src/valuation/measurement/recoverable.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Compare qualified recoverable amount candidates under supplied policy. Require comparable qualified measurements and explicit selection policy; missing candidate cannot be silently treated as zero.
- Inputs: Value in use, fair value less disposal costs, policy edition.
- Outputs: Selected amount and basis.
- Invariant: No accounting impairment decision.
- Failure: Incompatible currency or missing required measure.
- Acceptance: Under max rule 80 and 90 select 90. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-392 — `src/valuation/methods/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation/methods module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/methods/registry.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-393 — `src/valuation/methods/registry.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Resolve versioned measurement method definitions. Resolve immutable method identifier and edition; reject unsupported editions and implicit fallback; no executable plugin loading.
- Inputs: Method ID, edition, applicability evidence.
- Outputs: Qualified method descriptor.
- Invariant: No automatic substitution of method.
- Failure: Unknown edition or incompatible scope.
- Acceptance: Unknown method fails explicitly. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-394 — `src/valuation/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/approaches/mod.rs, src/valuation/history/mod.rs, src/valuation/inputs/mod.rs, src/valuation/measurement/mod.rs, src/valuation/methods/mod.rs, src/valuation/pricing/mod.rs, src/valuation/results/mod.rs, src/valuation/uncertainty/mod.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-395 — `src/valuation/pricing/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation/pricing module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/pricing/options.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-396 — `src/valuation/pricing/options.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate qualified option pricing model. Require instrument terms, model edition, admissible parameters and market evidence; delegate payoff and numerical primitives; expose certified error.
- Inputs: Instrument terms, market inputs, model edition, precision.
- Outputs: Price or certified bounds.
- Invariant: Payoff distinct from model price.
- Failure: Invalid model domain or missing volatility.
- Acceptance: At expiry call payoff equals max(spot-strike,0). Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-397 — `src/valuation/results/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation/results module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/results/quantisation.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-398 — `src/valuation/results/quantisation.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Apply explicit result quantisation through shared arithmetic. Require authorized quantum and rounding mode; preserve unrounded result and residual; reject intervals spanning rounding boundaries.
- Inputs: Measurement interval, quantum, rounding rule.
- Outputs: Rounded result and residual or unresolved.
- Invariant: No hidden rounding.
- Failure: Bounds span different rounded values.
- Acceptance: Interval straddling rounding boundary remains unresolved. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

### FC-399 — `src/valuation/uncertainty/mod.rs`

- Exposure: Internal namespace.
- Interface boundary: Declare and curate valuation/uncertainty module. Declare direct children exactly once; expose only reviewed reexports preserving canonical type identity; no algorithms in module entry point.
- Inputs: Qualified child declarations: src/valuation/uncertainty/sensitivity.rs.
- Outputs: Reviewed module namespace.
- Invariant: No independent algorithms or blanket exports.
- Failure: Missing or duplicate child declaration.
- Acceptance: Compile checks resolve each child once and reject private imports. Compile-fail unapproved external child access; check unique declarations and type identity.

### FC-400 — `src/valuation/uncertainty/sensitivity.rs`

- Exposure: Reviewed public facade candidate.
- Interface boundary: Evaluate measurement sensitivity under named perturbations. Bind named perturbations, units, base measurement and model edition; distinguish sensitivity from uncertainty and expose numerical bounds.
- Inputs: Model, base inputs, parameter changes, uncertainty method.
- Outputs: Scenario results and sensitivity evidence.
- Invariant: Numerical error distinct from model uncertainty.
- Failure: Invalid perturbation or nonconvergence.
- Acceptance: Linear model slope reproduces exact coefficient. Verify the boundary with negative construction and historical edition fixtures; no unchecked constructor or implicit fallback.

## Batch 36 release gate

Verify immutable observations, as-known cutoffs, conflicting quotes, explicit selection policy, historical reproduction, comparable measurement units and certified valuation bounds. No interface grants accounting recognition, settlement, rate approval or ledger commitment. Six-decimal journal interchange remains unchanged; no internal scale cap.


## Batch 37 — Supporting artifact interface qualification (FC-401–487)

These are proposed non-production interfaces, not implemented targets. Existing source evidence: main workspace Cargo.toml blob b509c6f4df352a5d178b678eb7affce1419792e9; Common Cargo.toml blob e18af7884027933ae32f74721af173324037c3f8; Common src/lib.rs blob 73ad8040a697df04af553b24bb660f5b624d1a4a. Reads are from main, not an atomic pinned snapshot. Existing package is vimbai_common; serde, serde_json and bigdecimal are declared. Existing inline tests and legacy float helpers must remain compatibility-scoped until consumer migration is verified. No new package or test target is asserted to exist.


### FC-401 — `COMMON-DESIGN.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for COMMON-DESIGN.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with Comprehensive design specification for `common/`; 1. Repository verification and institutional purpose; 2. Observed source and migration ownership; 3. Proposed expanded structure; 4. Exact numerical and monetary architecture
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval


### FC-402 — `Cargo.toml`

- Exposure: Build metadata; no Rust export.
- Interface boundary: Resolve workspace inheritance and explicit target registration using cargo metadata; reject duplicate targets and unapproved dependencies.
- Responsibility: Declare approved package targets and dependencies
- Inputs: Reviewed ADRs, target list and dependency versions
- Outputs: Cargo manifest
- Invariant: No unapproved workspace dependency or unsafe first-party code
- Failure: Unresolved dependency or target conflict
- Semantic prerequisite: ADR-001/003 and R1
- Acceptance: Cargo metadata and locked builds resolve approved targets; no duplicate test registration


### FC-403 — `benches/accumulation.rs`

- Exposure: Benchmark target only.
- Interface boundary: Accept explicit workload, seed and resource budget; verify correctness outside timed region; report environment and failures separately; no production reexport.
- Responsibility: Measure accumulation scaling under configurable workloads
- Inputs: Validated inputs, size/precision sweep and resource budget
- Outputs: Timing and resource measurements with environment metadata
- Invariant: Assert correct result before timing; no fabricated thresholds
- Failure: Incorrect result or exhausted workload reported separately
- Semantic prerequisite: specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified accumulation interfaces
- Acceptance: partitioned exact sums equal serial sum; failed update preserves prior state


### FC-404 — `benches/allocation.rs`

- Exposure: Benchmark target only.
- Interface boundary: Accept explicit workload, seed and resource budget; verify correctness outside timed region; report environment and failures separately; no production reexport.
- Responsibility: Measure allocation scaling under configurable workloads
- Inputs: Validated inputs, size/precision sweep and resource budget
- Outputs: Timing and resource measurements with environment metadata
- Invariant: Assert correct result before timing; no fabricated thresholds
- Failure: Incorrect result or exhausted workload reported separately
- Semantic prerequisite: specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified allocation interfaces
- Acceptance: signed allocation conserves exact total; deterministic residual tie handling


### FC-405 — `benches/encoding.rs`

- Exposure: Benchmark target only.
- Interface boundary: Accept explicit workload, seed and resource budget; verify correctness outside timed region; report environment and failures separately; no production reexport.
- Responsibility: Measure encoding scaling under configurable workloads
- Inputs: Validated inputs, size/precision sweep and resource budget
- Outputs: Timing and resource measurements with environment metadata
- Invariant: Assert correct result before timing; no fabricated thresholds
- Failure: Incorrect result or exhausted workload reported separately
- Semantic prerequisite: specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified encoding interfaces
- Acceptance: duplicate fields reject; null, absent and zero remain distinct


### FC-406 — `benches/hashing.rs`

- Exposure: Benchmark target only.
- Interface boundary: Accept explicit workload, seed and resource budget; verify correctness outside timed region; report environment and failures separately; no production reexport.
- Responsibility: Measure hashing scaling under configurable workloads
- Inputs: Validated inputs, size/precision sweep and resource budget
- Outputs: Timing and resource measurements with environment metadata
- Invariant: Assert correct result before timing; no fabricated thresholds
- Failure: Incorrect result or exhausted workload reported separately
- Semantic prerequisite: specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified hashing interfaces
- Acceptance: chunked and single-pass digest agree for same bytes


### FC-407 — `benches/identifiers.rs`

- Exposure: Benchmark target only.
- Interface boundary: Accept explicit workload, seed and resource budget; verify correctness outside timed region; report environment and failures separately; no production reexport.
- Responsibility: Measure identifiers scaling under configurable workloads
- Inputs: Validated inputs, size/precision sweep and resource budget
- Outputs: Timing and resource measurements with environment metadata
- Invariant: Assert correct result before timing; no fabricated thresholds
- Failure: Incorrect result or exhausted workload reported separately
- Semantic prerequisite: specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified identifiers interfaces
- Acceptance: same local ID in different namespaces remains distinct


### FC-408 — `benches/monetary.rs`

- Exposure: Benchmark target only.
- Interface boundary: Accept explicit workload, seed and resource budget; verify correctness outside timed region; report environment and failures separately; no production reexport.
- Responsibility: Measure monetary scaling under configurable workloads
- Inputs: Validated inputs, size/precision sweep and resource budget
- Outputs: Timing and resource measurements with environment metadata
- Invariant: Assert correct result before timing; no fabricated thresholds
- Failure: Incorrect result or exhausted workload reported separately
- Semantic prerequisite: specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified monetary interfaces
- Acceptance: USD plus EUR rejects; 0.0000001 preserved internally


### FC-409 — `benches/numerical.rs`

- Exposure: Benchmark target only.
- Interface boundary: Accept explicit workload, seed and resource budget; verify correctness outside timed region; report environment and failures separately; no production reexport.
- Responsibility: Measure numerical scaling under configurable workloads
- Inputs: Validated inputs, size/precision sweep and resource budget
- Outputs: Timing and resource measurements with environment metadata
- Invariant: Assert correct result before timing; no fabricated thresholds
- Failure: Incorrect result or exhausted workload reported separately
- Semantic prerequisite: specifications/RESOURCE-AND-FAILURE-MODEL.md; qualified numerical interfaces
- Acceptance: solver convergence bounds verified; nonconvergence reported


### FC-410 — `conformance/PORTABLE-CONFORMANCE.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for PORTABLE-CONFORMANCE.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with PC-01 — Vector envelope; PC-02 — Independent oracle; PC-03 — Harness ownership; PC-04 — Portable execution; PC-05 — Negative and metamorphic tests
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval


### FC-411 — `examples/exact_money.rs`

- Exposure: Example binary only.
- Interface boundary: Use reviewed public APIs, explicit inputs and checked outcomes; compile and run in CI; never bypass validation for demonstration.
- Responsibility: Demonstrate exact monetary operations
- Inputs: Explicit currency identity and decimal strings
- Outputs: Runnable example with checked results
- Invariant: No float or implicit conversion
- Failure: Invalid amount or incompatible currency
- Semantic prerequisite: specifications/MONETARY-SEMANTICS.md
- Acceptance: 0.1 plus 0.2 equals 0.3; cross-currency addition rejects


### FC-412 — `specifications/CANONICAL-ENCODING.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for CANONICAL-ENCODING.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with 1. Versioned encoding contract; 2. Proposed decimal and integer grammar; 3. Text and structure; 4. Digest boundary; 5. Failure and resource model
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval


### FC-413 — `specifications/EXACT-NUMERIC-SEMANTICS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for EXACT-NUMERIC-SEMANTICS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with Representation and equality; Arithmetic; Approximation and quantization; Resource and reproducibility; Acceptance vectors
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval


### FC-414 — `specifications/MONETARY-SEMANTICS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for MONETARY-SEMANTICS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with Value and identity; Operations; Allocation; Boundaries and historical compatibility; Acceptance vectors
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval


### FC-415 — `specifications/RESOURCE-AND-FAILURE-MODEL.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for RESOURCE-AND-FAILURE-MODEL.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with RFM-01 — Budget contract; RFM-02 — Numerical growth; RFM-03 — Streaming and cancellation; RFM-04 — Failure atomicity; RFM-05 — Concurrency and isolation
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; review all referenced obligations before approval


### FC-416 — `test_vectors/arithmetic/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for arithmetic
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: 0.1 + 0.2 equals 0.3; division by zero fails


### FC-417 — `test_vectors/compatibility/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for compatibility
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: historical bytes remain unchanged; unknown edition rejects


### FC-418 — `test_vectors/cryptographic/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for cryptographic
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: known digest vectors match independent oracle; unknown algorithm rejects


### FC-419 — `test_vectors/manifest.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Bind every vector dataset to identity and digest
- Inputs: Canonical dataset paths, editions and exact bytes
- Outputs: Complete manifest
- Invariant: Unique case and dataset IDs; no missing dataset
- Failure: Digest mismatch or unknown schema
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md
- Acceptance: Reject omitted, duplicate or altered dataset


### FC-420 — `test_vectors/monetary/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for monetary
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: USD plus EUR rejects; 0.0000001 preserved internally


### FC-421 — `test_vectors/temporal/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for temporal
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: adjacent half-open intervals do not double count; ambiguous local time rejects


### FC-422 — `tests/allocation/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute allocation positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: signed allocation conserves exact total; deterministic residual tie handling


### FC-423 — `tests/arithmetic/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute arithmetic positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: 0.1 + 0.2 equals 0.3; division by zero fails


### FC-424 — `tests/compatibility/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute compatibility positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: historical bytes remain unchanged; unknown edition rejects


### FC-425 — `tests/concurrency/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute concurrency positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: failed concurrent update cannot publish partial state; partition sums equal exact serial sum


### FC-426 — `tests/conformance.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Register foundational nested cases once
- Inputs: Foundation case modules and manifest
- Outputs: Cargo-discoverable harness
- Invariant: No duplicate execution or omitted case
- Failure: Missing module or failed assertion
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md
- Acceptance: Enumerate every foundational group and reject missing cases


### FC-427 — `tests/conformance/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute conformance positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: missing or duplicate case ID blocks coverage


### FC-428 — `tests/cross_component.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Verify composition of shared primitives and specialists
- Inputs: Qualified money, currency, units, calendar and mathematical interfaces
- Outputs: Composition assertions
- Invariant: No second implementation or duplicate unit tests
- Failure: Incompatible evidence or wrong composed result
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md
- Acceptance: Currency conversion and temporal discounting preserve exact evidence and reject incompatible inputs


### FC-429 — `tests/cryptography/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute cryptography positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: known digest vectors match independent oracle; interrupted stream has no final digest


### FC-430 — `tests/determinism/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute determinism positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: pinned input and edition produce identical canonical bytes across targets


### FC-431 — `tests/encoding/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute encoding positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: duplicate fields reject; null, absent and zero remain distinct


### FC-432 — `tests/identifiers/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute identifiers positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: same local ID in different namespaces remains distinct


### FC-433 — `tests/monetary/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute monetary positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: USD plus EUR rejects; 0.0000001 preserved internally


### FC-434 — `tests/precision/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute precision positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: 1/3 remains rational or explicitly bounded; no silent rounding


### FC-435 — `tests/properties/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute properties positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: exact associativity and allocation conservation; no approximate associativity assumption


### FC-436 — `tests/resource_limits/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute resource_limits positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: huge exponent under small budget rejects before expansion; cancellation leaves no success


### FC-437 — `tests/secret.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Verify sensitive diagnostic handling
- Inputs: Synthetic secret-bearing input and error paths
- Outputs: Redaction assertions
- Invariant: No actual secrets or sensitive payloads in diagnostics
- Failure: Secret leakage or unredacted error
- Semantic prerequisite: specifications/RESOURCE-AND-FAILURE-MODEL.md
- Acceptance: Synthetic marker absent from error/debug output where confidentiality required


### FC-438 — `tests/specialists.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Register all sixteen specialist modules once
- Inputs: Specialist contract modules and manifest
- Outputs: Cargo-discoverable harness
- Invariant: Exactly one registration per specialist
- Failure: Missing or duplicate specialist
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md
- Acceptance: All sixteen groups discovered and executed


### FC-439 — `tests/temporal/cases.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute temporal positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/conformance.rs
- Acceptance: adjacent half-open intervals do not double count; ambiguous local time rejects


### FC-440 — `specifications/currency/IDENTITY-AND-DENOMINATION.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for IDENTITY-AND-DENOMINATION.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational


### FC-441 — `test_vectors/currency/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for currency
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational


### FC-442 — `tests/currency/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute currency positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: historical code reuse remains distinct; nondecimal subdivision 1/12 stays rational


### FC-443 — `specifications/financial_instruments/PAYOFF-SEMANTICS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for PAYOFF-SEMANTICS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; call at strike returns zero; missing fixing remains unresolved


### FC-444 — `test_vectors/financial_instruments/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for financial_instruments
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: call at strike returns zero; missing fixing remains unresolved


### FC-445 — `tests/financial_instruments/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute financial_instruments positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: call at strike returns zero; missing fixing remains unresolved


### FC-446 — `specifications/units/DIMENSIONAL-ALGEBRA.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for DIMENSIONAL-ALGEBRA.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; 1 metre equals 100 centimetres; incompatible dimensions reject


### FC-447 — `test_vectors/units/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for units
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: 1 metre equals 100 centimetres; incompatible dimensions reject


### FC-448 — `tests/units/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute units positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: 1 metre equals 100 centimetres; incompatible dimensions reject


### FC-449 — `specifications/commodities/REFERENCE-SEMANTICS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for REFERENCE-SEMANTICS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; wet-to-dry conversion without moisture evidence rejects


### FC-450 — `test_vectors/commodities/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for commodities
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: wet-to-dry conversion without moisture evidence rejects


### FC-451 — `tests/commodities/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute commodities positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: wet-to-dry conversion without moisture evidence rejects


### FC-452 — `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for AUTHORITY-AND-VALIDITY.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; overlapping authority claims remain distinct; historical as-known query unchanged


### FC-453 — `test_vectors/jurisdiction/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for jurisdiction
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: overlapping authority claims remain distinct; historical as-known query unchanged


### FC-454 — `tests/jurisdiction/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute jurisdiction positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: overlapping authority claims remain distinct; historical as-known query unchanged


### FC-455 — `specifications/calendar/TEMPORAL-CONVENTIONS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for TEMPORAL-CONVENTIONS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; 1900 leap day rejects; ACT/365F one day equals 1/365


### FC-456 — `test_vectors/calendar/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for calendar
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: 1900 leap day rejects; ACT/365F one day equals 1/365


### FC-457 — `tests/calendar/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute calendar positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: 1900 leap day rejects; ACT/365F one day equals 1/365


### FC-458 — `specifications/classification/SCHEME-SEMANTICS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for SCHEME-SEMANTICS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; code 001 preserves zeros; cyclic hierarchy rejects


### FC-459 — `test_vectors/classification/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for classification
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: code 001 preserves zeros; cyclic hierarchy rejects


### FC-460 — `tests/classification/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute classification positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: code 001 preserves zeros; cyclic hierarchy rejects


### FC-461 — `specifications/standards/EDITION-AND-ADOPTION.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for EDITION-AND-ADOPTION.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; partial supersession retains unaffected provision


### FC-462 — `test_vectors/standards/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for standards
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: partial supersession retains unaffected provision


### FC-463 — `tests/standards/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute standards positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: partial supersession retains unaffected provision


### FC-464 — `specifications/market_data/OBSERVATION-PROVENANCE.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for OBSERVATION-PROVENANCE.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with Identity and temporal model; Quote semantics; Eligibility and selection; Portability and acceptance
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view


### FC-465 — `test_vectors/market_data/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for market_data
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view


### FC-466 — `tests/market_data/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute market_data positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view


### FC-467 — `specifications/valuation/MEASUREMENT-MODELS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for MEASUREMENT-MODELS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with Measurement contract; Approaches; Measurement policy and uncertainty; Acceptance and failure
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved


### FC-468 — `test_vectors/valuation/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for valuation
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved


### FC-469 — `tests/valuation/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute valuation positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved


### FC-470 — `specifications/financial_math/FINANCIAL-MODELS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for FINANCIAL-MODELS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with Model contract; Time value and curves; Schedules and solvers; Qualification
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; zero rate factor equals 1; multiple IRR roots not silently collapsed


### FC-471 — `test_vectors/financial_math/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for financial_math
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: zero rate factor equals 1; multiple IRR roots not silently collapsed


### FC-472 — `tests/financial_math/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute financial_math positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: zero rate factor equals 1; multiple IRR roots not silently collapsed


### FC-473 — `specifications/actuarial/LIFE-CONTINGENT-MODELS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for LIFE-CONTINGENT-MODELS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with Assumption evidence; Survival and multi-state projection; Expected benefits and annuities; Qualification and assurance
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; certain survival reduces to ordinary annuity; invalid probability rejects


### FC-474 — `test_vectors/actuarial/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for actuarial
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: certain survival reduces to ordinary annuity; invalid probability rejects


### FC-475 — `tests/actuarial/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute actuarial positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: certain survival reduces to ordinary annuity; invalid probability rejects


### FC-476 — `specifications/economic_events/OCCURRENCE-SEMANTICS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for OCCURRENCE-SEMANTICS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects


### FC-477 — `test_vectors/economic_events/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for economic_events
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects


### FC-478 — `tests/economic_events/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute economic_events positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: equal amounts with distinct occurrence IDs remain distinct; causal cycle rejects


### FC-479 — `specifications/contracts/TERM-SEMANTICS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for TERM-SEMANTICS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; unknown condition does not activate obligation; original revision retained


### FC-480 — `test_vectors/contracts/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for contracts
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: unknown condition does not activate obligation; original revision retained


### FC-481 — `tests/contracts/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute contracts positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: unknown condition does not activate obligation; original revision retained


### FC-482 — `specifications/statistics/STATISTICAL-MODELS.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for STATISTICAL-MODELS.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with Observation and probability contract; Estimation and uncertainty; Reproducible sampling; Qualification
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; population variance of 1 and 3 equals 1; empty sample rejects


### FC-483 — `test_vectors/statistics/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for statistics
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: population variance of 1 and 3 equals 1; empty sample rejects


### FC-484 — `tests/statistics/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute statistics positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: population variance of 1 and 3 equals 1; empty sample rejects


### FC-485 — `specifications/internationalisation/PRESENTATION.md`

- Exposure: Normative document; no Rust export.
- Interface boundary: Versioned document identity and reviewed amendments; resolve links and verify digest before release. Conflicting editions block qualification.
- Responsibility: Maintain normative design for PRESENTATION.md
- Inputs: Controlling Common contracts, retained historical requirements and reviewed amendments
- Outputs: Versioned specification with ownership and acceptance boundaries
- Invariant: No silent loss of earlier requirements; no implementation claim
- Failure: Unresolved conflict or missing original evidence blocks replacement
- Semantic prerequisite: Common ownership register; applicable FC contracts
- Acceptance: Document exists in archive; SHA-256 verified; normative changes traceable; ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged


### FC-486 — `test_vectors/internationalisation/vectors.json`

- Exposure: Versioned fixture data only.
- Interface boundary: Require schema edition, stable case identity and independent expected results; reject malformed, duplicate or missing cases and digest mismatch; no runtime dependency.
- Responsibility: Portable independent oracle dataset for internationalisation
- Inputs: Pinned convention edition, exact inputs and independent expected outcomes
- Outputs: Versioned JSON cases with stable IDs and typed expected results
- Invariant: No float values for numerical quantities; no self-generated oracle
- Failure: Unknown edition, missing expected outcome or digest mismatch
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- Acceptance: ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged


### FC-487 — `tests/internationalisation/contracts.rs`

- Exposure: Test-only target or private case module.
- Interface boundary: Register each required case once, exercise reviewed public APIs and fail on missing or unsupported required cases; keep fixtures independent of implementation.
- Responsibility: Execute internationalisation positive, negative and boundary contracts
- Inputs: Pinned vectors and public qualified interfaces
- Outputs: Per-case assertions and explicit failure evidence
- Invariant: No skipped required case or duplicate registration
- Failure: Mismatch, missing case or unsupported required capability
- Semantic prerequisite: conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- Acceptance: ambiguous 1,234 without locale rejects; display rounding leaves Money unchanged


## Batch 38 — Source reconciliation

Batch 38: source evidence and corrective contracts SRC-001–010 recorded in SOURCE-RECONCILIATION.md; proposed FC coverage unchanged.


## Batch 49 — interface register continuity correction
All 487 unique FC headings and paths match between COMMON-DESIGN.md and assurance/PUBLIC-INTERFACE-CONTRACT.md. The historical 400/487 figure is superseded as a coverage metric; this is structural design coverage, not executable qualification. See assurance/SUPPORTING-INTERFACE-QUALIFICATION.md. No source changes or D4 promotion.


## Batch 95 — Canonical type reconciliation
See `assurance/CANONICAL-TYPE-RECONCILIATION.md` under Common: sixteen proposed semantic ownership pairs, fresh Money source evidence, checked construction and decoding, dimensionless rates, evidence identity and compatibility gates. Existing FC paths and statuses unchanged; concrete exports and package placement pending.


## Batch 99 — Consolidated directory architecture
See `assurance/CONSOLIDATED-DIRECTORY-ARCHITECTURE.md` for all 487 matching logical paths, 400 source contracts, 0 candidate module assembly gaps and explicit package allocation gates. No path renumbering, new dependency admission or readiness promotion.
