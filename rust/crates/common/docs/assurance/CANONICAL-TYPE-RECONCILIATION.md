# Canonical type and public interface reconciliation — Batch 95

Status: proposed semantic contracts; names are illustrative, not verified Rust exports. No new FC identifiers or dependency edges. Existing PI-01–08 and Batch 63 provider bindings remain controlling.

## Fresh evidence
Pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/src/money.rs`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`, opening 12,000 characters. Money wraps BigDecimal, without currency identity. `parse` returns MoneyError; `from_json` converts numbers via f64 and null to zero; `ratio_pct` and `over` return zero on zero divisor; division rounds to scale 34, not a guaranteed significant-digit bound. `percentage` takes Money as a rate, conflating amount and dimensionless fraction. `allocate` rounds shares half-even and increments residual only: total 2 with three equal weights gives 1+1+1, residual -1, moving away from zero. Do not execute this unbounded case against legacy code. These are static findings, not executed tests.

## Specialist semantic interface matrix
| Owner | Candidate types | Acceptance counterexample |
|---|---|---|
| Currency | CurrencyId, DenominationEdition | Code reuse must not merge identities |
| Units | UnitId, Quantity | Reject incompatible dimensions |
| Calendar | Instant, CivilDate, DayCountConvention | Reject ambiguous local time without resolution |
| Jurisdiction | JurisdictionId, AuthorityClaim | Preserve conflicting scoped claims |
| Classification | SchemeEdition, ConceptId | Preserve leading zeros and edition identity |
| Standards | StandardEdition, RequirementRef | Catalogue presence is not compliance |
| Commodities | CommodityId, GradeRef | No implicit grade substitution |
| Internationalisation | LocaleId, PresentationPolicy | Formatting cannot change canonical amount |
| Financial Instruments | InstrumentId, TermsRevision | Ticker reuse cannot merge instruments |
| Contracts | ContractId, TermRevision | Amendments preserve historical terms |
| Economic Events | OccurrenceId, OccurrenceEvidence | Same ID with changed facts conflicts |
| Market Data | ObservationId, ObservationEvidence | Missing quote is not parity |
| Valuation | MeasurementRequest, MeasurementResult | Unavailable is not zero |
| Financial Mathematics | Rate, SolverOutcome | Multiple roots are not a unique result |
| Statistics | Probability, Estimate | Reject probability outside [0,1] |
| Actuarial | LifeTableEdition, ContingentProjection | Missing mortality edition is unavailable |

## Cross-cutting contracts
- Preserve Money as the sole monetary decimal representation. A currency-tagged amount is a validated composition, not a second arithmetic engine. Addition requires identical denomination identity; FX conversion requires qualified observation and policy. Rate and Probability are dimensionless validated views of shared numeric primitives, not Money aliases. Probability is bounded; signed financial rates are not generally bounded to [0,1].
- Exact decimal/rational values remain separate from approximate results carrying method edition, error bounds and convergence. Six-decimal wire policy is not internal precision. Preserve legacy bytes and semantic equality separately.
- Raw input, validated value, evidence reference and authorised action are distinct. Deserialization must validate identically to construction; no unchecked public fields or default values that bypass invariants. Missing, invalid, unavailable, ambiguous, unsupported, nonconvergent and exhausted are distinct outcomes. No silent zero.
- Proposed semantic operations: parse_exact(text,budget) -> validated decimal or typed error; add_amounts(a,b,budget) -> same-currency amount or mismatch; divide_checked(a,b,precision,budget) -> exact rational or qualified approximation; resolve_observation(query,cutoff,policy) -> selected evidence or ambiguity/unavailability; measure(request,inputs,model,budget) -> qualified result or failure. These are not approved Rust signatures.
- Evidence references bind namespace, identity, revision, provenance and canonical digest where applicable. A digest alone is not authenticity or authorisation. Security owns trust decisions; Ledger Core owns authoritative recording. Common cannot issue posting receipts.
- Compatibility: inventory all actual callers before changing exports; introduce checked interfaces alongside legacy facade; differential tests distinguish deliberate corrections from regressions; migrate by consumer cohort; retire only after independent evidence. Avoid facade-to-specialist-to-facade cycles. Package placement remains pending.

## Qualification gates
For each candidate type identify existing FC path, concrete provider export, validated constructor, canonical wire representation, error taxonomy, version semantics, feature/target matrix, consumers, positive and negative vectors and independent test evidence. Matrix above is semantic coverage of 16 foundations, not individual FC closure. Preserve all 187 incomplete prerequisite contracts pending binding. No source changes or executable tests in this batch.


## Batch 135 — Type binding inventory

246 extracted declaration rows, 359 distinct uppercase candidate tokens. All 487 canonical paths and 14 proposed paths reviewed by inventory; unparsed rows explicitly pending. See `assurance/COLLECTIVE-AUTHORITATIVE-TYPE-BINDING.md`. No semantic closure or compilation claimed.


## Batch 148 — Numerical type binding decisions

Sixteen binding groups and sixteen specialist consumption boundaries documented in `assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md`. Fresh root export evidence. Scale proposed at FC-014; Enclosure preferred; Quantity and Probability assembly ownership blockers explicitly retained. No new IDs, edges, implementation or gate closure.


## B394 — Collective canonical type screening

Reopened the existing B95, B135 and B148 type registers from verified B393. The lexical inventory contains 359 token rows, of which 340 explicitly carry an Unbound disposition. These are lexical candidates, not a count of missing Rust types: variants and associated names are included. The declaration inventory contains 487 canonical FC rows (487 unique IDs). Do not treat a proposed provider as a compiled export.

| Shared boundary | Controlling proposed disposition | Qualification still required |
|---|---|---|
| Money / Decimal / CurrencyAmount | FC-024 facade over existing Money; FC-001 exact decimal; FC-025 composition with FC-166 identity | constructor, serialization, direction of dependencies |
| SignedAmount | FC-026 view or alias, not independent arithmetic | sign and zero normalization |
| Rational / Scale | FC-008 reduced rational; FC-014 scale | denominator and signed exponent validation |
| PrecisionContext / WorkBudget | immutable numerical policy distinct from mutable execution budget | shared budget provider and exhaustion propagation |
| Enclosure / Bounded | FC-018 preferred enclosure; alias only with identical semantics | outward rounding, shape and error guarantees |
| Quantized / residual | FC-016 and FC-017; original equals quantized plus residual | exact signed conservation |
| Quantity | FC-178 assembly ownership blocker | qualify direct child or approve amendment; no definition in facade by default |
| Probability | FC-338 assembly ownership blocker | same; bounded probability not general signed rate |
| ExchangeRate | FC-160 directional rate; FC-367 observation selection | identity, orientation, positivity and evidence |
| ScalarFunction | FC-022 candidate | object safety, domain and evaluation failure |
| BoundedVector / BoundedMatrix | compose FC-018 with shape contracts | shape and component versus norm guarantees; candidates unadmitted |

Across all seventeen foundations, retain the existing semantic owner matrix and sixteen specialist consumption boundaries. Root owns generic primitives, not specialist policy. A shared spelling (e.g. evidence, revision, snapshot, result, error) is not sufficient to merge semantic types. Keep namespace, revision, temporal cutoff, provenance and validated construction explicit; digest is not trust. Distinguish raw inputs, validated values, qualified estimates and authorised actions. No consumer registry or reverse dependency. Historical status and package proposals remain subordinate to controlling decisions.

This screening reuses the archived inventory rather than recreating it. No token is newly bound, no assembly contract amended, no candidate admitted, no edge added. FZ-03 and FZ-04 remain open; next qualify the actual declaration rows against provider exports and G3 routes, including unresolved token roles. No fresh repository fetch or compilation.


## B400 — Shared type and construction qualification

Proposed corrective design dispositions; no signature replacement or new dependency admission. Existing FC-178 exposes allocation.rs only; FC-338 exposes weights.rs only. Neither assembly contract authorizes a new type implementation. Quantity belongs semantically to Units and Probability to Statistics; qualify whether FC-177 and FC-339 respectively can own validated representations without expanding their canonical responsibilities. Otherwise seek explicit owner-approved file-contract amendment. Do not introduce aliases that bypass validation, or place these types in root merely for convenience.

| Type | Construction invariant | Required negative evidence |
|---|---|---|
| Quantity | Exact magnitude and qualified unit identity; dimensional compatibility for operations; signedness defined by operation | incompatible dimensions, missing unit, invalid scale |
| Probability | Exact or explicitly bounded value in [0,1]; approximation provenance preserved | negative, above one, enclosure crossing admissible domain |
| Enclosure | Ordered finite representable bounds; precision and evidence distinct from interval | reversed bounds, exhausted comparison, malformed decoding |
| Money | Existing authoritative exact representation; denomination separate; quantization explicit | implicit rounding, invalid amount, unsupported wire precision |
| PrecisionContext | Explicit rounding and approximation policy; no hidden global mutable default | invalid policy, unsupported precision |

Bounded values and numerical enclosures are not interchangeable: a domain bound restricts admissible values; an enclosure certifies a range containing a result. No clipping to make an invalid probability valid. A probability vector requires an explicit normalization policy; individual valid probabilities do not prove the sum is one. Quantity allocation must preserve magnitude in a common qualified unit; no implicit density or conversion.

### Proposed resolution of B399 obligations

| FC | Design disposition | Acceptance |
|---|---|---|
| 002 | Version grammar explicitly in immutable parsing contract; introduce caller-selected grammar only if multiple editions are supported | replay identical grammar; reject malformed and ambiguous text |
| 004 | Add complete checked subtraction and multiplication semantics; exact division returns rational or typed failure through qualified numeric owner; approximate division separate | signed operands, zero divisor, nonterminating decimal, exhaustion |
| 018 | Require budgeted comparison at construction and decoding; existing Enclosure declaration remains candidate until approved | equal bounds accepted, reversed rejected, exhaustion distinct |
| 157 | Snapshot must bind effective and knowledge cutoffs; if not, explicit cutoff required; no ambient clock | reused codes, historical edition unavailable, unknown code |
| 209 | SchemeEdition must bind effective applicability or explicit effective date must be supplied | leading zeros, retired code, ambiguous alias, missing date |

### Cross-cutting interface rules

1. Charge parsing, allocation, comparison, arithmetic, iteration and decoding before expensive work. Nested operations share caller budget or explicitly reserved sub-budget; no implicit reset. Checked counters; cancellation and exhaustion typed, no authoritative partial result.
2. Validated types expose checked constructors; private invariant-bearing fields; deserialization follows equivalent validation and budget constraints. Untrusted length prefixes never authorize allocation. No unrestricted derived decoding for invariant-bearing values without a demonstrated validation path.
3. Preserve distinctions between invalid input, unsupported operation, unavailable edition, indeterminate result, resource exhaustion and cancellation. Error conversion preserves cause and relevant non-sensitive evidence; never convert failure to zero.
4. Assembly selectively reexports qualified owner types; no duplicate representations, wildcard exports that accidentally expose internals, or consumer registry. Compile-time visibility and feature-matrix checks remain implementation obligations.
5. No new consumer dependencies, graph edges or canonical IDs. All 312 G3 routes remain open. Exact signatures, concrete representation choices and owner approval remain unresolved; no Rust tests claimed.


## B401 — Concrete placement decision candidates

Compared FC-169, 170, 177, 178, 266, 275, 338, 339 and 358 in PUBLIC-INTERFACE-CONTRACT with the reference and financial-statistical-actuarial signature reconciliation documents. FC-177 consumes Quantity; FC-339 accepts Rational weights and returns ProbabilityWeights, not scalar Probability. Neither assembly contract admits a type definition. Do not put general-purpose Quantity in allocation.rs or scalar Probability in weights.rs merely to avoid a file amendment: conversion and scalar probability have independent responsibilities.

Preferred owner-review proposal: src/units/quantities/value.rs for Quantity and src/statistics/probability/value.rs for Probability. These paths are candidates only, not canonical files or approved graph edges. If approved, amend the respective assembly child inventories and canonical file register together, allocate stable IDs without renumbering existing contracts, update work packages, signature and test inventories, and rerun dependency qualification. Until approval, both placements remain blocked. Existing FC-177 and FC-339 retain allocation and weight validation respectively.

Quantity candidate: private exact magnitude (qualified root exact numeric representation, rational intermediate retained), qualified UnitId and edition evidence sufficient to interpret the unit; signedness is operation-specific. Construction validates identity and representation, not ambient conversion. Conversion requires explicit compatible dimension/kind and scale or contextual evidence. Do not require a particular consumer, book or storage provider. No implicit conversion or quantization. Equality of representation differs from equivalence after qualified conversion. Reject unavailable edition, invalid magnitude, incompatible unit and exhausted budget distinctly.

Probability candidate: private exact Rational or certified enclosure representation, with distinct exact and bounded outcomes; bounds must lie within [0,1]. No clipping, implicit normalization or fabricated midpoint. Scalar validation does not establish distribution normalization. FC-339 retains vector-level validation and explicit normalization policy. A certified interval crossing a domain boundary is indeterminate or invalid under the declared contract, never silently clipped. Exact zero and one are valid. No floating-point authority, actuarial or valuation policy, or random generator ownership.

### Collective acceptance register (proposed, not executed)

| ID | Contract | Required evidence | Status |
|---|---|---|---|
| CA401-01 | Quantity candidate | Exact construction, qualified unit edition, signed magnitude, invalid unit and decoding rejection | Owner placement review |
| CA401-02 | FC-169/170/177 | Same type identity across conversion and allocation; exact conservation; contextual evidence mandatory | Binding open |
| CA401-03 | FC-266/275 | Preserve quantity basis and promised consideration without duplicate quantity types | Binding open |
| CA401-04 | Probability candidate | Exact endpoints, rational interior, certified enclosure, reject outside domain and malformed decoding | Owner placement review |
| CA401-05 | FC-339/358 | Vector normalization and transition mass independently validated; no scalar-to-vector proof substitution | Binding open |
| CA401-06 | FC-178/338 | Selective reexports; no executable responsibility in assembly; compile-fail private access | Implementation evidence pending |
| CA401-07 | FC-002 | Grammar edition bound to strict parse; malformed text and budget exhaustion distinct | Signature review |
| CA401-08 | FC-004 | Checked add/subtract/multiply and rational division; approximate path separate; zero divisor typed | Signature review |
| CA401-09 | FC-018 | Ordered enclosure, method evidence, budgeted validation and decoding | Signature review |
| CA401-10 | FC-157 | Explicit historical edition and date/cutoff, no ambient latest fallback | Signature review |
| CA401-11 | FC-209 | Effective date bound to scheme edition or supplied explicitly; retired codes rejected | Signature review |
| CA401-12 | All invariant types | Equivalent constructor and decoder checks; nested budget accounting; cancellation distinct | Implementation evidence pending |

No candidate path admitted, no canonical ID or dependency edge added. All 312 G3 routes remain open. No consumer registration or reverse dependencies. These are design acceptance obligations, not executed Rust tests.


## B404 — Generic allocation ownership proposal (AM404-01)

FC-177 explicitly delegates generic residual distribution. FC-035–038 are monetary allocation contracts; FC-016 quantizes and FC-017 computes residuals, neither specifies weighted distribution. Propose a new internal numerical leaf `src/numeric/rounding/allocation.rs`, subject to owner approval and graph qualification. FC-037 delegates generic arithmetic; FC-035/036 retain monetary validation and wrapping; FC-038 retains reconciliation; FC-177 retains unit and kind validation. No Money or Quantity dependency in the numerical leaf. No new ID or edge admitted.

Candidate interface semantics: signed exact total, nonnegative exact weights, positive quantum, unique stable tie keys, explicit allocation policy and shared WorkBudget (symbol spelling pending). Return keyed shares and exact residual evidence or typed failure; reject nonintegral total/quantum for exact-conservation policy, empty or all-zero weights, duplicate keys, incompatible representations, cancellation or exhaustion. No partial authoritative output. For largest-remainder policy allocate absolute integer quanta using exact rational quotas, floor each, distribute remaining quanta once in descending fractional remainder and stable key order, restore sign. Other policies require explicit independent qualification. Zero weights receive zero. Bound iteration by number of shares, not magnitude of residual; budget sorting and exact arithmetic. No silent rounding of total.

Independent exploratory Python Fraction model: 13776 signed integer-quantum cases across 1–4 weights in 0–3, excluding all-zero vectors, totals -20..20. Checked conservation, zero-weight exclusion and sign symmetry. Stable tie keys modeled by index; permutation, arbitrary quantum, duplicate keys, budget failures and Rust conformance remain untested. Example +2 with three equal weights -> [1,1,0], -2 -> [-1,-1,0]. This is design evidence only, not implementation.

AM404-01 extends AM402-01–08 pending owner review. Exact Rust symbols and placement, assembly, graph and G3 changes remain conditional.


## B405 — Exact allocation interface qualification (AM404-01 refinement)

FC-008 supplies Rational construction; FC-016 returns Quantized<Decimal> and FC-017 accepts Decimal as rounded input. Neither is sufficient as a mandatory arbitrary-rational quantum adapter. Keep these contracts unchanged; use exact Rational/BigInt operations for integer quantum counts and quota remainders. FC-016/017 remain conditional decimal adapter candidates, not required generic edges. FC-037 currently ranks ExactQuota into RecipientId; generic leaf must not import monetary types.

Proposed internal signature (unadmitted): `allocate_quanta(total: &Rational, quantum: &Rational, shares: &[NumericalWeightedShare], policy: &NumericalAllocationPolicy, budget: &mut WorkBudget) -> Result<NumericalAllocationResult, NumericError>`. New names are candidate local types, not approved public symbols. Stable keys are opaque canonical byte sequences ordered lexicographically unsigned, unique within request; adapters supply keys without consumer registration. Result keyed by canonical key order, exact shares and residual evidence. Reject nonintegral total/quantum, nonpositive quantum, negative weights, empty/all-zero weights and duplicate keys. Exact zero total with valid weights succeeds. No implicit normalization of invalid inputs.

Budget obligations: charge key bytes, validation, rational bit growth, quota arithmetic, sorting comparisons, output allocation and evidence construction before work; check cancellation at bounded work checkpoints. Use checked size arithmetic, fallible reservation, no authoritative partial result; budget consumption need not roll back on failure. No fixed recipient or magnitude limit. Remainder distribution is bounded by recipient count. Exact signed symmetry applies to largest remainder policy only; other policies require qualification.

Executed Python Fraction exploratory model: 6864 permutation cases across four rational quanta (1/3, 1/7, 1/20, 5/2), signed counts -5..5, three weights drawn from 0, 1/2, 2/3 excluding all-zero, all six permutations. Checked keyed permutation invariance, conservation, zero-weight exclusion and signed symmetry. Seven invalid-input cases rejected. Model uses Python string keys a/b/c (equivalent order for these ASCII keys), not full byte-key conformance. Budget/cancellation behaviour specified but not executed; no Rust compilation or repository refresh. No canonical IDs or edges admitted.
FC-018 remains the sole enclosure owner. Proposed generic Enclosure<T> must use a qualified, budgeted comparison contract, initially Decimal and Rational; private bounds and validated decoding; no unrestricted Ord requirement that bypasses budget. Construction establishes ordered bounds only. A producer must separately certify containment, precision and method evidence. Differentiation scalar/gradient/Jacobian/Hessian, matrix operations, solve/decomposition and optimisation search may consume this contract only after exact symbol binding; no separate Bounded result representation. Shape restrictions and admissible parameter bounds are distinct semantics. Assembly modules only selectively reexport. No generic enclosure or candidate path admitted; no FC IDs assigned.

Acceptance: compare rational endpoints exactly; reject reversed bounds and failed comparisons; reject malformed decoding; charge comparison and allocation before work; no containment claim solely from construction; no implicit conversion to Decimal. Candidate feature graph, Rust trait coherence, compilation and independent conformance remain open. No fresh repository retrieval.

## B413 — Resource budget and typed failure qualification

FC-102 (`src/validation/resource_budget.rs`) owns WorkBudget::charge and WorkCost; FC-050 (`src/errors/resource.rs`) owns BudgetExceeded, AllocationFailed and Cancelled. The work package explicitly forbids truncated results on exhaustion. Proposed contract: one caller-owned mutable budget, checked cost arithmetic, charge before expensive work, cancellation checkpoints, fallible reservation, and no implicit reset on nested calls. A reserved child budget must debit its parent before use and reconcile unused capacity exactly once. No runtime scheduling, consumer registration or fixed global limits.

The following lexical inventory uses the eight existing signature documents, table rows and FC headings; it is not a Rust symbol audit. Counts reflect representative declarations, not all operations.

| Error spelling | Budget-bearing FC references | IDs |
|---|---:|---|
| ActuarialError | 8 | FC-346, FC-348, FC-350, FC-352, FC-355, FC-358, FC-359, FC-362 |
| AllocationError | 4 | FC-035, FC-036, FC-037, FC-038 |
| ArithmeticError | 4 | FC-069, FC-070, FC-071, FC-072 |
| ClassificationError | 3 | FC-209, FC-210, FC-218 |
| CommodityError | 2 | FC-264, FC-266 |
| CompatibilityError | 1 | FC-066 |
| ContractError | 7 | FC-268, FC-271, FC-273, FC-275, FC-276, FC-278, FC-279 |
| ConversionError | 1 | FC-106 |
| EventError | 7 | FC-295, FC-297, FC-299, FC-301, FC-303, FC-305, FC-308 |
| FinancialMathError | 8 | FC-310, FC-311, FC-314, FC-317, FC-318, FC-320, FC-322, FC-324 |
| InstrumentError | 9 | FC-280, FC-283, FC-285, FC-287, FC-288, FC-289, FC-290, FC-291, FC-292 |
| LocaleError | 5 | FC-241, FC-243, FC-247, FC-249, FC-251 |
| MarketDataError | 9 | FC-364, FC-366, FC-367, FC-370, FC-372, FC-373, FC-376, FC-377, FC-380 |
| MoneyError | 7 | FC-027, FC-028, FC-030, FC-031, FC-032, FC-033, FC-034 |
| NumericError | 14 | FC-001, FC-002, FC-003, FC-004, FC-005, FC-006, FC-008, FC-010, FC-013, FC-016, FC-017, FC-021, FC-022, FC-023 |
| RepresentationError | 5 | FC-090, FC-091, FC-092, FC-093, FC-095 |
| ResourceError | 4 | FC-057, FC-087, FC-088, FC-102 |
| StandardsError | 3 | FC-223, FC-235, FC-237 |
| StatisticsError | 10 | FC-327, FC-329, FC-330, FC-331, FC-334, FC-336, FC-339, FC-341, FC-343, FC-344 |
| TemporalError | 1 | FC-080 |
| ValidationError | 8 | FC-054, FC-055, FC-058, FC-068, FC-073, FC-098, FC-099, FC-103 |
| ValuationError | 11 | FC-381, FC-382, FC-383, FC-386, FC-387, FC-389, FC-391, FC-393, FC-396, FC-398, FC-400 |

Total distinct FC entries parsed: 349; entries mentioning WorkBudget: 131.

FC-046 currently lists ZeroDenominator, Unrepresentable, BudgetExceeded; it does not explicitly preserve AllocationFailed or Cancelled. FC-047–049 and FC-051–052 representative enums do not explicitly preserve resource failures. Proposed correction: each fallible boundary that can consume resources must retain a typed ResourceError cause (e.g. Resource(ResourceError)); existing BudgetExceeded compatibility spelling may be adapted losslessly, not duplicated as an independent authority. Specialist error types require the same qualification, without forcing a universal domain error enum. No automatic blanket conversion that erases context.

Acceptance matrix: for each budget-bearing operation, exercise each applicable resource failure; assert exact cause, no fabricated missing/zero/invalid result, no authoritative partial output, no budget reset, deterministic replay with equivalent inputs and budget policy. For mutable accumulators verify unchanged state or explicitly documented transactional checkpoint on failure. For streaming operations distinguish partial non-authoritative progress from completed result. Test child reservation overflow, double refund, cancellation before commit, and allocation failure independently. These are unexecuted acceptance requirements.

This proposal refines AM402-04/05/06/07 and AM404-01; it does not admit new contracts or edges. Exact error variants and public export visibility remain subject to approval.


## B414 — Complete representative declaration inventory

Parse all eight signature documents using both table rows and FC headings. For heading entries inspect Rust fences only; for table entries inspect the row. This is lexical evidence, not a Rust AST or final amended signature audit. Historical representative declarations remain unchanged. Absence of a budget is a review flag, not automatically a defect: constant-cost accessors and validated bounded inputs may qualify. No Result declaration does not establish assembly-only status.

- explicit budget: 145
- budget not explicit: 71
- no Result declaration: 184

| FC | Path | Declaration classification | Error tokens (lexical) |
|---|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | explicit budget | NumericError |
| FC-002 | `src/numeric/decimal/parsing.rs` | explicit budget | NumericError |
| FC-003 | `src/numeric/decimal/comparison.rs` | explicit budget | NumericError |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | explicit budget | NumericError |
| FC-005 | `src/numeric/decimal/canonical.rs` | explicit budget | NumericError |
| FC-006 | `src/numeric/integer/checked.rs` | explicit budget | NumericError |
| FC-007 | `src/numeric/integer/conversion.rs` | budget not explicit | NumericError |
| FC-008 | `src/numeric/fractions/rational.rs` | explicit budget | NumericError |
| FC-009 | `src/numeric/fractions/ratio.rs` | no Result declaration | — |
| FC-010 | `src/numeric/fractions/percentage.rs` | explicit budget | NumericError |
| FC-011 | `src/numeric/precision/context.rs` | budget not explicit | NumericError |
| FC-012 | `src/numeric/precision/exactness.rs` | no Result declaration | — |
| FC-013 | `src/numeric/precision/representability.rs` | explicit budget | NumericError |
| FC-014 | `src/numeric/precision/scale.rs` | budget not explicit | NumericError |
| FC-015 | `src/numeric/rounding/modes.rs` | budget not explicit | NumericError |
| FC-016 | `src/numeric/rounding/quantization.rs` | explicit budget | NumericError |
| FC-017 | `src/numeric/rounding/residual.rs` | explicit budget | NumericError |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | budget not explicit | NumericError |
| FC-019 | `src/numeric/approximation/finite.rs` | budget not explicit | NumericError |
| FC-020 | `src/numeric/approximation/tolerance.rs` | budget not explicit | NumericError |
| FC-021 | `src/numeric/approximation/interpolation.rs` | explicit budget | NumericError |
| FC-022 | `src/numeric/approximation/solvers.rs` | explicit budget | NumericError |
| FC-023 | `src/numeric/approximation/transcendental.rs` | explicit budget | NumericError |
| FC-024 | `src/monetary/representation/amount.rs` | budget not explicit | MoneyError |
| FC-025 | `src/monetary/representation/currency_amount.rs` | no Result declaration | — |
| FC-026 | `src/monetary/representation/signed_amount.rs` | no Result declaration | — |
| FC-027 | `src/monetary/arithmetic/addition.rs` | explicit budget | MoneyError |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | explicit budget | MoneyError |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | budget not explicit | MoneyError |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | explicit budget | MoneyError |
| FC-031 | `src/monetary/arithmetic/division.rs` | explicit budget | MoneyError |
| FC-032 | `src/monetary/conversion/exact.rs` | explicit budget | MoneyError |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | explicit budget | MoneyError |
| FC-034 | `src/monetary/conversion/quantized.rs` | explicit budget | MoneyError |
| FC-035 | `src/monetary/allocation/proportional.rs` | explicit budget | AllocationError |
| FC-036 | `src/monetary/allocation/weighted.rs` | explicit budget | AllocationError |
| FC-037 | `src/monetary/allocation/remainder.rs` | explicit budget | AllocationError |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | explicit budget | AllocationError |
| FC-039 | `src/monetary/validation/amount.rs` | budget not explicit | MoneyError |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | budget not explicit | MoneyError |
| FC-041 | `src/monetary/validation/scale.rs` | budget not explicit | MoneyError |
| FC-042 | `src/foundation/types.rs` | budget not explicit | CompatibilityError |
| FC-043 | `src/foundation/semantics.rs` | budget not explicit | CompatibilityError |
| FC-044 | `src/foundation/invariants.rs` | budget not explicit | ValidationError |
| FC-045 | `src/foundation/capabilities.rs` | budget not explicit | CompatibilityError |
| FC-046 | `src/errors/arithmetic.rs` | no Result declaration | — |
| FC-047 | `src/errors/compatibility.rs` | no Result declaration | — |
| FC-048 | `src/errors/conversion.rs` | no Result declaration | — |
| FC-049 | `src/errors/representation.rs` | no Result declaration | — |
| FC-050 | `src/errors/resource.rs` | no Result declaration | — |
| FC-051 | `src/errors/temporal.rs` | no Result declaration | — |
| FC-052 | `src/errors/validation.rs` | no Result declaration | — |
| FC-053 | `src/primitives/identifiers/representation.rs` | budget not explicit | ValidationError |
| FC-054 | `src/primitives/identifiers/namespace.rs` | explicit budget | ValidationError |
| FC-055 | `src/primitives/identifiers/parsing.rs` | explicit budget | ValidationError |
| FC-056 | `src/primitives/identifiers/validation.rs` | budget not explicit | ValidationError |
| FC-057 | `src/primitives/identifiers/generation.rs` | explicit budget | ResourceError |
| FC-058 | `src/primitives/versions/representation.rs` | explicit budget | ValidationError |
| FC-059 | `src/primitives/versions/comparison.rs` | budget not explicit | CompatibilityError |
| FC-060 | `src/primitives/versions/progression.rs` | budget not explicit | ValidationError |
| FC-061 | `src/primitives/sequences/representation.rs` | no Result declaration | — |
| FC-062 | `src/primitives/sequences/progression.rs` | budget not explicit | SequenceError |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | no Result declaration | — |
| FC-064 | `src/primitives/ranges/bounds.rs` | budget not explicit | ValidationError |
| FC-065 | `src/primitives/ranges/intervals.rs` | budget not explicit | ValidationError |
| FC-066 | `src/primitives/values/comparison.rs` | explicit budget | CompatibilityError |
| FC-067 | `src/primitives/values/presence.rs` | no Result declaration | — |
| FC-068 | `src/primitives/values/typed_value.rs` | explicit budget | ValidationError |
| FC-069 | `src/accumulation/sum.rs` | explicit budget | ArithmeticError |
| FC-070 | `src/accumulation/incremental.rs` | explicit budget | ArithmeticError |
| FC-071 | `src/accumulation/keyed.rs` | explicit budget | ArithmeticError |
| FC-072 | `src/accumulation/merge.rs` | explicit budget | ArithmeticError |
| FC-073 | `src/accumulation/ordered.rs` | explicit budget | ValidationError |
| FC-074 | `src/accumulation/signed_movement.rs` | budget not explicit | ValidationError |
| FC-075 | `src/temporal/civil_date.rs` | budget not explicit | TemporalError |
| FC-076 | `src/temporal/instant.rs` | budget not explicit | TemporalError |
| FC-077 | `src/temporal/duration.rs` | budget not explicit | TemporalError |
| FC-078 | `src/temporal/offset.rs` | budget not explicit | TemporalError |
| FC-079 | `src/temporal/interval.rs` | budget not explicit | TemporalError |
| FC-080 | `src/temporal/parsing.rs` | explicit budget | TemporalError |
| FC-081 | `src/temporal/clocks/contract.rs` | budget not explicit | TemporalError |
| FC-082 | `src/temporal/clocks/supplied.rs` | no Result declaration | — |
| FC-083 | `src/temporal/clocks/system.rs` | budget not explicit | TemporalError |
| FC-084 | `src/cryptography/digest/algorithm.rs` | budget not explicit | CompatibilityError |
| FC-085 | `src/cryptography/digest/representation.rs` | budget not explicit | ValidationError |
| FC-086 | `src/cryptography/digest/validation.rs` | budget not explicit | ValidationError |
| FC-087 | `src/cryptography/hashing/sha256.rs` | explicit budget | ResourceError |
| FC-088 | `src/cryptography/hashing/streaming.rs` | explicit budget | ResourceError |
| FC-089 | `src/cryptography/hashing/verification.rs` | budget not explicit | CompatibilityError |
| FC-090 | `src/encoding/binary/base64.rs` | explicit budget | RepresentationError |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | explicit budget | RepresentationError |
| FC-092 | `src/encoding/canonical/decimal.rs` | explicit budget | RepresentationError |
| FC-093 | `src/encoding/canonical/integer.rs` | explicit budget | RepresentationError |
| FC-094 | `src/encoding/canonical/ordering.rs` | budget not explicit | RepresentationError |
| FC-095 | `src/encoding/canonical/text.rs` | explicit budget | RepresentationError |
| FC-096 | `src/encoding/structured/extraction.rs` | budget not explicit | ValidationError |
| FC-097 | `src/encoding/structured/presence.rs` | budget not explicit | ValidationError |
| FC-098 | `src/encoding/structured/validation.rs` | explicit budget | ValidationError |
| FC-099 | `src/validation/numeric.rs` | explicit budget | ValidationError |
| FC-100 | `src/validation/presence.rs` | budget not explicit | ValidationError |
| FC-101 | `src/validation/range.rs` | budget not explicit | ValidationError |
| FC-102 | `src/validation/resource_budget.rs` | explicit budget | ResourceError |
| FC-103 | `src/validation/text.rs` | explicit budget | ValidationError |
| FC-104 | `src/compatibility/deprecated_exports.rs` | no Result declaration | — |
| FC-105 | `src/compatibility/legacy_decimal.rs` | budget not explicit | ConversionError |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | explicit budget | ConversionError |
| FC-107 | `src/compatibility/legacy_identifier.rs` | budget not explicit | ValidationError |
| FC-108 | `src/compatibility/legacy_payload.rs` | budget not explicit | ValidationError |
| FC-109 | `src/compatibility/legacy_rounding.rs` | no Result declaration | — |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | budget not explicit | TemporalError |
| FC-111 | `src/accumulation/mod.rs` | no Result declaration | — |
| FC-112 | `src/compatibility/mod.rs` | no Result declaration | — |
| FC-113 | `src/cryptography/digest/mod.rs` | no Result declaration | — |
| FC-114 | `src/cryptography/hashing/mod.rs` | no Result declaration | — |
| FC-115 | `src/cryptography/mod.rs` | no Result declaration | — |
| FC-116 | `src/encoding/binary/mod.rs` | no Result declaration | — |
| FC-117 | `src/encoding/canonical/mod.rs` | no Result declaration | — |
| FC-118 | `src/encoding/mod.rs` | no Result declaration | — |
| FC-119 | `src/encoding/structured/mod.rs` | no Result declaration | — |
| FC-120 | `src/errors/mod.rs` | no Result declaration | — |
| FC-121 | `src/foundation/mod.rs` | no Result declaration | — |
| FC-122 | `src/monetary/allocation/mod.rs` | no Result declaration | — |
| FC-123 | `src/monetary/arithmetic/mod.rs` | no Result declaration | — |
| FC-124 | `src/monetary/conversion/mod.rs` | no Result declaration | — |
| FC-125 | `src/monetary/mod.rs` | no Result declaration | — |
| FC-126 | `src/monetary/representation/mod.rs` | no Result declaration | — |
| FC-127 | `src/monetary/validation/mod.rs` | no Result declaration | — |
| FC-128 | `src/numeric/approximation/mod.rs` | no Result declaration | — |
| FC-129 | `src/numeric/decimal/mod.rs` | no Result declaration | — |
| FC-130 | `src/numeric/fractions/mod.rs` | no Result declaration | — |
| FC-131 | `src/numeric/integer/mod.rs` | no Result declaration | — |
| FC-132 | `src/numeric/mod.rs` | no Result declaration | — |
| FC-133 | `src/numeric/precision/mod.rs` | no Result declaration | — |
| FC-134 | `src/numeric/rounding/mod.rs` | no Result declaration | — |
| FC-135 | `src/primitives/identifiers/mod.rs` | no Result declaration | — |
| FC-136 | `src/primitives/mod.rs` | no Result declaration | — |
| FC-137 | `src/primitives/ranges/mod.rs` | no Result declaration | — |
| FC-138 | `src/primitives/sequences/mod.rs` | no Result declaration | — |
| FC-139 | `src/primitives/values/mod.rs` | no Result declaration | — |
| FC-140 | `src/primitives/versions/mod.rs` | no Result declaration | — |
| FC-141 | `src/temporal/clocks/mod.rs` | no Result declaration | — |
| FC-142 | `src/temporal/mod.rs` | no Result declaration | — |
| FC-143 | `src/validation/mod.rs` | no Result declaration | — |
| FC-144 | `src/clock.rs` | no Result declaration | — |
| FC-145 | `src/currencies.rs` | no Result declaration | — |
| FC-146 | `src/iso_currencies.rs` | no Result declaration | — |
| FC-147 | `src/dates.rs` | no Result declaration | — |
| FC-148 | `src/document_money.rs` | no Result declaration | — |
| FC-149 | `src/fx.rs` | no Result declaration | — |
| FC-150 | `src/hash.rs` | no Result declaration | — |
| FC-151 | `src/ids.rs` | no Result declaration | — |
| FC-152 | `src/ledger.rs` | no Result declaration | — |
| FC-153 | `src/money.rs` | no Result declaration | — |
| FC-154 | `src/normal.rs` | no Result declaration | — |
| FC-155 | `src/numbers.rs` | no Result declaration | — |
| FC-156 | `src/lib.rs` | no Result declaration | — |
| FC-157 | `src/currency/compatibility/legacy.rs` | budget not explicit | CurrencyError |
| FC-158 | `src/currency/compatibility/mod.rs` | no Result declaration | — |
| FC-159 | `src/currency/conversion/mod.rs` | no Result declaration | — |
| FC-160 | `src/currency/conversion/rates.rs` | explicit budget | CurrencyError |
| FC-161 | `src/currency/conversion/redenomination.rs` | explicit budget | CurrencyError |
| FC-162 | `src/currency/conversion/rounding.rs` | explicit budget | CurrencyError |
| FC-163 | `src/currency/denomination/mod.rs` | no Result declaration | — |
| FC-164 | `src/currency/denomination/subdivision.rs` | budget not explicit | CurrencyError |
| FC-165 | `src/currency/identity/mod.rs` | no Result declaration | — |
| FC-166 | `src/currency/identity/registry.rs` | budget not explicit | CurrencyError |
| FC-167 | `src/currency/mod.rs` | no Result declaration | — |
| FC-168 | `src/units/conversion/affine.rs` | explicit budget | UnitError |
| FC-169 | `src/units/conversion/contextual.rs` | explicit budget | UnitError |
| FC-170 | `src/units/conversion/linear.rs` | explicit budget | UnitError |
| FC-171 | `src/units/conversion/mod.rs` | no Result declaration | — |
| FC-172 | `src/units/dimensions/algebra.rs` | explicit budget | UnitError |
| FC-173 | `src/units/dimensions/mod.rs` | no Result declaration | — |
| FC-174 | `src/units/identity/mod.rs` | no Result declaration | — |
| FC-175 | `src/units/identity/registry.rs` | budget not explicit | UnitError |
| FC-176 | `src/units/mod.rs` | no Result declaration | — |
| FC-177 | `src/units/quantities/allocation.rs` | explicit budget | UnitError |
| FC-178 | `src/units/quantities/mod.rs` | no Result declaration | — |
| FC-179 | `src/calendar/business/adjustment.rs` | explicit budget | CalendarError |
| FC-180 | `src/calendar/business/editions.rs` | budget not explicit | CalendarError |
| FC-181 | `src/calendar/business/mod.rs` | no Result declaration | — |
| FC-182 | `src/calendar/civil/mod.rs` | no Result declaration | — |
| FC-183 | `src/calendar/civil/validation.rs` | budget not explicit | CalendarError |
| FC-184 | `src/calendar/compatibility/legacy.rs` | budget not explicit | CalendarError |
| FC-185 | `src/calendar/compatibility/mod.rs` | no Result declaration | — |
| FC-186 | `src/calendar/day_count/conventions.rs` | explicit budget | CalendarError |
| FC-187 | `src/calendar/day_count/mod.rs` | no Result declaration | — |
| FC-188 | `src/calendar/intervals/boundaries.rs` | budget not explicit | CalendarError |
| FC-189 | `src/calendar/intervals/mod.rs` | no Result declaration | — |
| FC-190 | `src/calendar/mod.rs` | no Result declaration | — |
| FC-191 | `src/calendar/temporal/mod.rs` | no Result declaration | — |
| FC-192 | `src/calendar/temporal/zones.rs` | budget not explicit | CalendarError |
| FC-193 | `src/jurisdiction/applicability/context.rs` | explicit budget | JurisdictionError |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | no Result declaration | — |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | budget not explicit | JurisdictionError |
| FC-196 | `src/jurisdiction/authority/mod.rs` | no Result declaration | — |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | budget not explicit | JurisdictionError |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | no Result declaration | — |
| FC-199 | `src/jurisdiction/identity/authority.rs` | budget not explicit | JurisdictionError |
| FC-200 | `src/jurisdiction/identity/mod.rs` | no Result declaration | — |
| FC-201 | `src/jurisdiction/mod.rs` | no Result declaration | — |
| FC-202 | `src/jurisdiction/registry/mod.rs` | no Result declaration | — |
| FC-203 | `src/jurisdiction/registry/validation.rs` | explicit budget | JurisdictionError |
| FC-204 | `src/jurisdiction/territory/mod.rs` | no Result declaration | — |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | explicit budget | JurisdictionError |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | explicit budget | JurisdictionError |
| FC-207 | `src/jurisdiction/validity/mod.rs` | no Result declaration | — |
| FC-208 | `src/classification/codes/mod.rs` | no Result declaration | — |
| FC-209 | `src/classification/codes/validation.rs` | explicit budget | ClassificationError |
| FC-210 | `src/classification/concepts/hierarchy.rs` | explicit budget | ClassificationError |
| FC-211 | `src/classification/concepts/mod.rs` | no Result declaration | — |
| FC-212 | `src/classification/extensions/mod.rs` | no Result declaration | — |
| FC-213 | `src/classification/extensions/namespaces.rs` | budget not explicit | ClassificationError |
| FC-214 | `src/classification/history/mod.rs` | no Result declaration | — |
| FC-215 | `src/classification/history/retirement.rs` | budget not explicit | ClassificationError |
| FC-216 | `src/classification/labels/localisation.rs` | budget not explicit | ClassificationError |
| FC-217 | `src/classification/labels/mod.rs` | no Result declaration | — |
| FC-218 | `src/classification/mappings/crosswalk.rs` | explicit budget | ClassificationError |
| FC-219 | `src/classification/mappings/mod.rs` | no Result declaration | — |
| FC-220 | `src/classification/mod.rs` | no Result declaration | — |
| FC-221 | `src/classification/schemes/identity.rs` | budget not explicit | ClassificationError |
| FC-222 | `src/classification/schemes/mod.rs` | no Result declaration | — |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | explicit budget | StandardsError |
| FC-224 | `src/standards/adoption/mod.rs` | no Result declaration | — |
| FC-225 | `src/standards/editions/mod.rs` | no Result declaration | — |
| FC-226 | `src/standards/editions/validity.rs` | budget not explicit | StandardsError |
| FC-227 | `src/standards/identity/issuers.rs` | budget not explicit | StandardsError |
| FC-228 | `src/standards/identity/mod.rs` | no Result declaration | — |
| FC-229 | `src/standards/mod.rs` | no Result declaration | — |
| FC-230 | `src/standards/policy/evidence.rs` | budget not explicit | StandardsError |
| FC-231 | `src/standards/policy/mod.rs` | no Result declaration | — |
| FC-232 | `src/standards/provisions/mod.rs` | no Result declaration | — |
| FC-233 | `src/standards/provisions/references.rs` | budget not explicit | StandardsError |
| FC-234 | `src/standards/registry/mod.rs` | no Result declaration | — |
| FC-235 | `src/standards/registry/validation.rs` | explicit budget | StandardsError |
| FC-236 | `src/standards/relationships/mod.rs` | no Result declaration | — |
| FC-237 | `src/standards/relationships/supersession.rs` | explicit budget | StandardsError |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | no Result declaration | — |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | budget not explicit | LocaleError |
| FC-240 | `src/internationalisation/currency/mod.rs` | no Result declaration | — |
| FC-241 | `src/internationalisation/currency/presentation.rs` | explicit budget | LocaleError |
| FC-242 | `src/internationalisation/dates/mod.rs` | no Result declaration | — |
| FC-243 | `src/internationalisation/dates/presentation.rs` | explicit budget | LocaleError |
| FC-244 | `src/internationalisation/locale/identity.rs` | budget not explicit | LocaleError |
| FC-245 | `src/internationalisation/locale/mod.rs` | no Result declaration | — |
| FC-246 | `src/internationalisation/mod.rs` | no Result declaration | — |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | explicit budget | LocaleError |
| FC-248 | `src/internationalisation/numbers/mod.rs` | no Result declaration | — |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | explicit budget | LocaleError |
| FC-250 | `src/internationalisation/text/direction.rs` | no Result declaration | — |
| FC-251 | `src/internationalisation/text/messages.rs` | explicit budget | LocaleError |
| FC-252 | `src/internationalisation/text/mod.rs` | no Result declaration | — |
| FC-253 | `src/commodities/delivery/mod.rs` | no Result declaration | — |
| FC-254 | `src/commodities/delivery/reference.rs` | budget not explicit | CommodityError |
| FC-255 | `src/commodities/grades/mod.rs` | no Result declaration | — |
| FC-256 | `src/commodities/grades/specifications.rs` | budget not explicit | CommodityError |
| FC-257 | `src/commodities/history/mapping.rs` | budget not explicit | CommodityError |
| FC-258 | `src/commodities/history/mod.rs` | no Result declaration | — |
| FC-259 | `src/commodities/identity/mod.rs` | no Result declaration | — |
| FC-260 | `src/commodities/identity/registry.rs` | budget not explicit | CommodityError |
| FC-261 | `src/commodities/mod.rs` | no Result declaration | — |
| FC-262 | `src/commodities/pricing/mod.rs` | no Result declaration | — |
| FC-263 | `src/commodities/pricing/reference.rs` | budget not explicit | CommodityError |
| FC-264 | `src/commodities/quality/evidence.rs` | explicit budget | CommodityError |
| FC-265 | `src/commodities/quality/mod.rs` | no Result declaration | — |
| FC-266 | `src/commodities/quantity/basis.rs` | explicit budget | CommodityError |
| FC-267 | `src/commodities/quantity/mod.rs` | no Result declaration | — |
| FC-268 | `src/contracts/amendments/lineage.rs` | explicit budget | ContractError |
| FC-269 | `src/contracts/amendments/mod.rs` | no Result declaration | — |
| FC-270 | `src/contracts/evidence/mod.rs` | no Result declaration | — |
| FC-271 | `src/contracts/evidence/validation.rs` | explicit budget | ContractError |
| FC-272 | `src/contracts/identity/mod.rs` | no Result declaration | — |
| FC-273 | `src/contracts/identity/revisions.rs` | explicit budget | ContractError |
| FC-274 | `src/contracts/mod.rs` | no Result declaration | — |
| FC-275 | `src/contracts/terms/consideration.rs` | explicit budget | ContractError |
| FC-276 | `src/contracts/terms/contingencies.rs` | explicit budget | ContractError |
| FC-277 | `src/contracts/terms/mod.rs` | no Result declaration | — |
| FC-278 | `src/contracts/terms/rights.rs` | explicit budget | ContractError |
| FC-279 | `src/contracts/terms/schedules.rs` | explicit budget | ContractError |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | explicit budget | InstrumentError |
| FC-281 | `src/financial_instruments/classification/mod.rs` | no Result declaration | — |
| FC-282 | `src/financial_instruments/history/mod.rs` | no Result declaration | — |
| FC-283 | `src/financial_instruments/history/revisions.rs` | explicit budget | InstrumentError |
| FC-284 | `src/financial_instruments/identity/mod.rs` | no Result declaration | — |
| FC-285 | `src/financial_instruments/identity/registry.rs` | explicit budget | InstrumentError |
| FC-286 | `src/financial_instruments/mod.rs` | no Result declaration | — |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | explicit budget | InstrumentError |
| FC-288 | `src/financial_instruments/terms/collective.rs` | explicit budget | InstrumentError |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | explicit budget | InstrumentError |
| FC-290 | `src/financial_instruments/terms/debt.rs` | explicit budget | InstrumentError |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | explicit budget | InstrumentError |
| FC-292 | `src/financial_instruments/terms/equity.rs` | explicit budget | InstrumentError |
| FC-293 | `src/financial_instruments/terms/mod.rs` | no Result declaration | — |
| FC-294 | `src/economic_events/effects/mod.rs` | no Result declaration | — |
| FC-295 | `src/economic_events/effects/references.rs` | explicit budget | EventError |
| FC-296 | `src/economic_events/evidence/mod.rs` | no Result declaration | — |
| FC-297 | `src/economic_events/evidence/provenance.rs` | explicit budget | EventError |
| FC-298 | `src/economic_events/facts/mod.rs` | no Result declaration | — |
| FC-299 | `src/economic_events/facts/resources.rs` | explicit budget | EventError |
| FC-300 | `src/economic_events/identity/mod.rs` | no Result declaration | — |
| FC-301 | `src/economic_events/identity/occurrence.rs` | explicit budget | EventError |
| FC-302 | `src/economic_events/mod.rs` | no Result declaration | — |
| FC-303 | `src/economic_events/relationships/causality.rs` | explicit budget | EventError |
| FC-304 | `src/economic_events/relationships/mod.rs` | no Result declaration | — |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | explicit budget | EventError |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | no Result declaration | — |
| FC-307 | `src/economic_events/temporal/mod.rs` | no Result declaration | — |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | explicit budget | EventError |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | no Result declaration | — |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | explicit budget | FinancialMathError |
| FC-311 | `src/financial_math/curves/interpolation.rs` | explicit budget | FinancialMathError |
| FC-312 | `src/financial_math/curves/mod.rs` | no Result declaration | — |
| FC-313 | `src/financial_math/mod.rs` | no Result declaration | — |
| FC-314 | `src/financial_math/rates/conventions.rs` | explicit budget | FinancialMathError |
| FC-315 | `src/financial_math/rates/mod.rs` | no Result declaration | — |
| FC-316 | `src/financial_math/results/mod.rs` | no Result declaration | — |
| FC-317 | `src/financial_math/results/quantisation.rs` | explicit budget | FinancialMathError |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | explicit budget | FinancialMathError |
| FC-319 | `src/financial_math/schedules/mod.rs` | no Result declaration | — |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | explicit budget | FinancialMathError |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | no Result declaration | — |
| FC-322 | `src/financial_math/solvers/irr.rs` | explicit budget | FinancialMathError |
| FC-323 | `src/financial_math/solvers/mod.rs` | no Result declaration | — |
| FC-324 | `src/financial_math/time_value/discounting.rs` | explicit budget | FinancialMathError |
| FC-325 | `src/financial_math/time_value/mod.rs` | no Result declaration | — |
| FC-326 | `src/statistics/aggregation/mod.rs` | no Result declaration | — |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | explicit budget | StatisticsError |
| FC-328 | `src/statistics/descriptive/mod.rs` | no Result declaration | — |
| FC-329 | `src/statistics/descriptive/moments.rs` | explicit budget | StatisticsError |
| FC-330 | `src/statistics/distributions/continuous.rs` | explicit budget | StatisticsError |
| FC-331 | `src/statistics/distributions/discrete.rs` | explicit budget | StatisticsError |
| FC-332 | `src/statistics/distributions/mod.rs` | no Result declaration | — |
| FC-333 | `src/statistics/estimation/mod.rs` | no Result declaration | — |
| FC-334 | `src/statistics/estimation/regression.rs` | explicit budget | StatisticsError |
| FC-335 | `src/statistics/forecasting/mod.rs` | no Result declaration | — |
| FC-336 | `src/statistics/forecasting/time_series.rs` | explicit budget | StatisticsError |
| FC-337 | `src/statistics/mod.rs` | no Result declaration | — |
| FC-338 | `src/statistics/probability/mod.rs` | no Result declaration | — |
| FC-339 | `src/statistics/probability/weights.rs` | explicit budget | StatisticsError |
| FC-340 | `src/statistics/ranking/mod.rs` | no Result declaration | — |
| FC-341 | `src/statistics/ranking/quantiles.rs` | explicit budget | StatisticsError |
| FC-342 | `src/statistics/sampling/mod.rs` | no Result declaration | — |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | explicit budget | StatisticsError |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | explicit budget | StatisticsError |
| FC-345 | `src/statistics/uncertainty/mod.rs` | no Result declaration | — |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | explicit budget | ActuarialError |
| FC-347 | `src/actuarial/annuities/mod.rs` | no Result declaration | — |
| FC-348 | `src/actuarial/assumptions/editions.rs` | explicit budget | ActuarialError |
| FC-349 | `src/actuarial/assumptions/mod.rs` | no Result declaration | — |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | explicit budget | ActuarialError |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | no Result declaration | — |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | explicit budget | ActuarialError |
| FC-353 | `src/actuarial/experience/mod.rs` | no Result declaration | — |
| FC-354 | `src/actuarial/life_tables/mod.rs` | no Result declaration | — |
| FC-355 | `src/actuarial/life_tables/validation.rs` | explicit budget | ActuarialError |
| FC-356 | `src/actuarial/mod.rs` | no Result declaration | — |
| FC-357 | `src/actuarial/models/mod.rs` | no Result declaration | — |
| FC-358 | `src/actuarial/models/projection.rs` | explicit budget | ActuarialError |
| FC-359 | `src/actuarial/results/assurance.rs` | explicit budget | ActuarialError |
| FC-360 | `src/actuarial/results/mod.rs` | no Result declaration | — |
| FC-361 | `src/actuarial/survival/mod.rs` | no Result declaration | — |
| FC-362 | `src/actuarial/survival/transitions.rs` | explicit budget | ActuarialError |
| FC-363 | `src/market_data/curves/mod.rs` | no Result declaration | — |
| FC-364 | `src/market_data/curves/observations.rs` | explicit budget | MarketDataError |
| FC-365 | `src/market_data/datasets/mod.rs` | no Result declaration | — |
| FC-366 | `src/market_data/datasets/portability.rs` | explicit budget | MarketDataError |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | explicit budget | MarketDataError |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | no Result declaration | — |
| FC-369 | `src/market_data/mod.rs` | no Result declaration | — |
| FC-370 | `src/market_data/observations/identity.rs` | explicit budget | MarketDataError |
| FC-371 | `src/market_data/observations/mod.rs` | no Result declaration | — |
| FC-372 | `src/market_data/observations/time.rs` | explicit budget | MarketDataError |
| FC-373 | `src/market_data/quality/eligibility.rs` | explicit budget | MarketDataError |
| FC-374 | `src/market_data/quality/mod.rs` | no Result declaration | — |
| FC-375 | `src/market_data/quotes/mod.rs` | no Result declaration | — |
| FC-376 | `src/market_data/quotes/normalisation.rs` | explicit budget | MarketDataError |
| FC-377 | `src/market_data/selection/evidence.rs` | explicit budget | MarketDataError |
| FC-378 | `src/market_data/selection/mod.rs` | no Result declaration | — |
| FC-379 | `src/market_data/series/mod.rs` | no Result declaration | — |
| FC-380 | `src/market_data/series/revisions.rs` | explicit budget | MarketDataError |
| FC-381 | `src/valuation/approaches/cost.rs` | explicit budget | ValuationError |
| FC-382 | `src/valuation/approaches/income.rs` | explicit budget | ValuationError |
| FC-383 | `src/valuation/approaches/market.rs` | explicit budget | ValuationError |
| FC-384 | `src/valuation/approaches/mod.rs` | no Result declaration | — |
| FC-385 | `src/valuation/history/mod.rs` | no Result declaration | — |
| FC-386 | `src/valuation/history/reproduction.rs` | explicit budget | ValuationError |
| FC-387 | `src/valuation/inputs/evidence.rs` | explicit budget | ValuationError |
| FC-388 | `src/valuation/inputs/mod.rs` | no Result declaration | — |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | explicit budget | ValuationError |
| FC-390 | `src/valuation/measurement/mod.rs` | no Result declaration | — |
| FC-391 | `src/valuation/measurement/recoverable.rs` | explicit budget | ValuationError |
| FC-392 | `src/valuation/methods/mod.rs` | no Result declaration | — |
| FC-393 | `src/valuation/methods/registry.rs` | explicit budget | ValuationError |
| FC-394 | `src/valuation/mod.rs` | no Result declaration | — |
| FC-395 | `src/valuation/pricing/mod.rs` | no Result declaration | — |
| FC-396 | `src/valuation/pricing/options.rs` | explicit budget | ValuationError |
| FC-397 | `src/valuation/results/mod.rs` | no Result declaration | — |
| FC-398 | `src/valuation/results/quantisation.rs` | explicit budget | ValuationError |
| FC-399 | `src/valuation/uncertainty/mod.rs` | no Result declaration | — |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | explicit budget | ValuationError |

Error tokens are not resolved symbols. Require explicit owner, conversion and preservation of BudgetExceeded, AllocationFailed and Cancelled for every fallible budget-bearing operation; never map them to missing data or invalid input. Existing proposed amendments take precedence only after approval.


## B415 — Resource qualification of all 71 previously unbudgeted fallible entries

Design dispositions, not approved signatures. Classification uses B414 inventory and canonical work-package responsibilities; conservative defaults where cost bounds are not established. A bounded candidate is not an exemption until its representation and complete call path are proved. Conditional proof includes external clock failure semantics, not a promise of bounded wall-clock latency.

| FC | Path | Error | Disposition | Acceptance condition |
|---|---|---|---|---|
| FC-007 | `src/numeric/integer/conversion.rs` | NumericError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-011 | `src/numeric/precision/context.rs` | NumericError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-014 | `src/numeric/precision/scale.rs` | NumericError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-015 | `src/numeric/rounding/modes.rs` | NumericError | Bounded candidate | Only fixed-size tag/scalar or borrowed presence check; no allocation, variable comparison or traversal; otherwise budget required. |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | NumericError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-019 | `src/numeric/approximation/finite.rs` | NumericError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-020 | `src/numeric/approximation/tolerance.rs` | NumericError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-024 | `src/monetary/representation/amount.rs` | MoneyError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | MoneyError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-039 | `src/monetary/validation/amount.rs` | MoneyError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | MoneyError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-041 | `src/monetary/validation/scale.rs` | MoneyError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-042 | `src/foundation/types.rs` | CompatibilityError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-043 | `src/foundation/semantics.rs` | CompatibilityError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-044 | `src/foundation/invariants.rs` | ValidationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-045 | `src/foundation/capabilities.rs` | CompatibilityError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-053 | `src/primitives/identifiers/representation.rs` | ValidationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-056 | `src/primitives/identifiers/validation.rs` | ValidationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-059 | `src/primitives/versions/comparison.rs` | CompatibilityError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-060 | `src/primitives/versions/progression.rs` | ValidationError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-062 | `src/primitives/sequences/progression.rs` | SequenceError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-064 | `src/primitives/ranges/bounds.rs` | ValidationError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-065 | `src/primitives/ranges/intervals.rs` | ValidationError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-074 | `src/accumulation/signed_movement.rs` | ValidationError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-075 | `src/temporal/civil_date.rs` | TemporalError | Bounded candidate | Only fixed-size tag/scalar or borrowed presence check; no allocation, variable comparison or traversal; otherwise budget required. |
| FC-076 | `src/temporal/instant.rs` | TemporalError | Bounded candidate | Only fixed-size tag/scalar or borrowed presence check; no allocation, variable comparison or traversal; otherwise budget required. |
| FC-077 | `src/temporal/duration.rs` | TemporalError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-078 | `src/temporal/offset.rs` | TemporalError | Bounded candidate | Only fixed-size tag/scalar or borrowed presence check; no allocation, variable comparison or traversal; otherwise budget required. |
| FC-079 | `src/temporal/interval.rs` | TemporalError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-081 | `src/temporal/clocks/contract.rs` | TemporalError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-083 | `src/temporal/clocks/system.rs` | TemporalError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-084 | `src/cryptography/digest/algorithm.rs` | CompatibilityError | Bounded candidate | Only fixed-size tag/scalar or borrowed presence check; no allocation, variable comparison or traversal; otherwise budget required. |
| FC-085 | `src/cryptography/digest/representation.rs` | ValidationError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-086 | `src/cryptography/digest/validation.rs` | ValidationError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-089 | `src/cryptography/hashing/verification.rs` | CompatibilityError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-094 | `src/encoding/canonical/ordering.rs` | RepresentationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-096 | `src/encoding/structured/extraction.rs` | ValidationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-097 | `src/encoding/structured/presence.rs` | ValidationError | Bounded candidate | Only fixed-size tag/scalar or borrowed presence check; no allocation, variable comparison or traversal; otherwise budget required. |
| FC-100 | `src/validation/presence.rs` | ValidationError | Bounded candidate | Only fixed-size tag/scalar or borrowed presence check; no allocation, variable comparison or traversal; otherwise budget required. |
| FC-101 | `src/validation/range.rs` | ValidationError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-105 | `src/compatibility/legacy_decimal.rs` | ConversionError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-107 | `src/compatibility/legacy_identifier.rs` | ValidationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-108 | `src/compatibility/legacy_payload.rs` | ValidationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | TemporalError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-157 | `src/currency/compatibility/legacy.rs` | CurrencyError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-164 | `src/currency/denomination/subdivision.rs` | CurrencyError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-166 | `src/currency/identity/registry.rs` | CurrencyError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-175 | `src/units/identity/registry.rs` | UnitError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-180 | `src/calendar/business/editions.rs` | CalendarError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-183 | `src/calendar/civil/validation.rs` | CalendarError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-184 | `src/calendar/compatibility/legacy.rs` | CalendarError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-188 | `src/calendar/intervals/boundaries.rs` | CalendarError | Conditional proof | Prove fixed representation and bounded delegated work; otherwise propagate budget. Clock operations additionally require no hidden retries. |
| FC-192 | `src/calendar/temporal/zones.rs` | CalendarError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | JurisdictionError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | JurisdictionError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-199 | `src/jurisdiction/identity/authority.rs` | JurisdictionError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-213 | `src/classification/extensions/namespaces.rs` | ClassificationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-215 | `src/classification/history/retirement.rs` | ClassificationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-216 | `src/classification/labels/localisation.rs` | ClassificationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-221 | `src/classification/schemes/identity.rs` | ClassificationError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-226 | `src/standards/editions/validity.rs` | StandardsError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-227 | `src/standards/identity/issuers.rs` | StandardsError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-230 | `src/standards/policy/evidence.rs` | StandardsError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-233 | `src/standards/provisions/references.rs` | StandardsError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | LocaleError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-244 | `src/internationalisation/locale/identity.rs` | LocaleError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-254 | `src/commodities/delivery/reference.rs` | CommodityError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-256 | `src/commodities/grades/specifications.rs` | CommodityError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-257 | `src/commodities/history/mapping.rs` | CommodityError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-260 | `src/commodities/identity/registry.rs` | CommodityError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |
| FC-263 | `src/commodities/pricing/reference.rs` | CommodityError | Budget required | Variable-size representation, comparison, lookup, parsing, validation or evidence processing; propagate caller budget or explicitly reserved child budget. |

Counts: Budget required: 44, Conditional proof: 20, Bounded candidate: 7. All 71 remain open pending exact signatures and cost evidence. Test exhaustion before allocation, cancellation at checkpoints, nested budget conservation and no partial authoritative output. No new contracts or edges admitted.
