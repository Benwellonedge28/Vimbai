# Numerical and monetary signature reconciliation

## Batch 124 — Individual interface signatures: numerical and monetary core

Scope: FC-001–041 only. Source evidence reused from Batch 122 money.rs and Batch 123 document_money.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. No fresh repository fetch or Rust compilation. All signatures below are proposed except the existing Money::parse signature. Names are not verified exports. Preserve root Money identity; SignedAmount must be an alias or validated view, not another arithmetic engine. BigInt is a provisional integer abstraction, not an approved dependency. Ratio and Percentage must specify units and conversion exactly. WorkBudget is caller-owned, monotonically consumed, and must cover coefficient sizes, allocation and intermediate work; no partial authoritative result on exhaustion. Borrowed inputs do not escape calls; outputs own their data. Error enums must distinguish invalid input, zero denominator, currency mismatch, unsupported policy, inexactness and resource exhaustion. No implicit f64 monetary conversion. Comparison may require budget qualification for large scales; the proposed compare_money signature must be revisited if its implementation cannot bound work. Quantized results carry residual and policy identity. DivisionEvidence must distinguish exact rational from explicitly rounded output. Allocation uses stable unique recipient identities and exact integer quotas, no residual loop proportional to amount. Existing unbudgeted Money::parse is compatibility only; strict callers use parse_money_exact. No new edges admitted; all existing prerequisite statuses retained.

| Contract | Canonical path | Proposed signature |
|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | `Decimal::from_parts(coefficient: BigInt, scale: Scale, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-002 | `src/numeric/decimal/parsing.rs` | `parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-003 | `src/numeric/decimal/comparison.rs` | `compare_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Ordering, NumericError>` |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | `add_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-005 | `src/numeric/decimal/canonical.rs` | `canonical_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, NumericError>` |
| FC-006 | `src/numeric/integer/checked.rs` | `checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, NumericError>` |
| FC-007 | `src/numeric/integer/conversion.rs` | `to_i64(value: &BigInt) -> Result<i64, NumericError>` |
| FC-008 | `src/numeric/fractions/rational.rs` | `Rational::new(numerator: BigInt, denominator: BigInt, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-009 | `src/numeric/fractions/ratio.rs` | `Ratio::new(value: Rational) -> Ratio` |
| FC-010 | `src/numeric/fractions/percentage.rs` | `Percentage::from_ratio(value: &Ratio, budget: &mut WorkBudget) -> Result<Percentage, NumericError>` |
| FC-011 | `src/numeric/precision/context.rs` | `PrecisionContext::validate(&self) -> Result<(), NumericError>` |
| FC-012 | `src/numeric/precision/exactness.rs` | `Exactness::is_exact(&self) -> bool` |
| FC-013 | `src/numeric/precision/representability.rs` | `is_representable(value: &Rational, scale: Scale, budget: &mut WorkBudget) -> Result<bool, NumericError>` |
| FC-014 | `src/numeric/precision/scale.rs` | `Scale::try_from_i64(value: i64) -> Result<Scale, NumericError>` |
| FC-015 | `src/numeric/rounding/modes.rs` | `RoundingMode::validate_for(&self, policy: &QuantizationPolicy) -> Result<(), NumericError>` |
| FC-016 | `src/numeric/rounding/quantization.rs` | `quantize(value: &Rational, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Decimal>, NumericError>` |
| FC-017 | `src/numeric/rounding/residual.rs` | `residual(original: &Rational, rounded: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | `Enclosure::new(lower: Decimal, upper: Decimal) -> Result<Enclosure, NumericError>` |
| FC-019 | `src/numeric/approximation/finite.rs` | `Finite::try_from_f64(value: f64) -> Result<Finite, NumericError>` |
| FC-020 | `src/numeric/approximation/tolerance.rs` | `Tolerance::validate(&self) -> Result<(), NumericError>` |
| FC-021 | `src/numeric/approximation/interpolation.rs` | `interpolate(points: &[Point], x: &Decimal, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-022 | `src/numeric/approximation/solvers.rs` | `solve_root<F: ScalarFunction>(f: &F, bracket: &Interval, policy: &SolverPolicy, budget: &mut WorkBudget) -> Result<RootEvidence, NumericError>` |
| FC-023 | `src/numeric/approximation/transcendental.rs` | `evaluate_transcendental(op: TranscendentalOp, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-024 | `src/monetary/representation/amount.rs` | `Money::parse(text: &str) -> Result<Money, MoneyError>` |
| FC-025 | `src/monetary/representation/currency_amount.rs` | `CurrencyAmount::new(amount: Money, currency: CurrencyId) -> CurrencyAmount` |
| FC-026 | `src/monetary/representation/signed_amount.rs` | `SignedAmount::new(amount: Money) -> SignedAmount` |
| FC-027 | `src/monetary/arithmetic/addition.rs` | `add_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | `subtract_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | `compare_money(a: &CurrencyAmount, b: &CurrencyAmount) -> Result<Ordering, MoneyError>` |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | `multiply_money(a: &Money, factor: &Decimal, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-031 | `src/monetary/arithmetic/division.rs` | `divide_checked(a: &Money, b: &Money, policy: &DivisionPolicy, budget: &mut WorkBudget) -> Result<DivisionEvidence, MoneyError>` |
| FC-032 | `src/monetary/conversion/exact.rs` | `parse_money_exact(text: &str, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | `detect_loss(original: &Decimal, converted: &Decimal, budget: &mut WorkBudget) -> Result<LossEvidence, MoneyError>` |
| FC-034 | `src/monetary/conversion/quantized.rs` | `quantize_money(value: &Money, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, MoneyError>` |
| FC-035 | `src/monetary/allocation/proportional.rs` | `allocate_proportional(total: &Money, recipients: &[RecipientId], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-036 | `src/monetary/allocation/weighted.rs` | `allocate_checked(total: &Money, shares: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-037 | `src/monetary/allocation/remainder.rs` | `rank_remainders(shares: &[ExactQuota], budget: &mut WorkBudget) -> Result<Vec<RecipientId>, AllocationError>` |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | `reconcile_allocation(target: &Money, result: &AllocationResult, budget: &mut WorkBudget) -> Result<(), AllocationError>` |
| FC-039 | `src/monetary/validation/amount.rs` | `validate_amount(value: &Money, policy: &AmountPolicy) -> Result<(), MoneyError>` |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | `require_same_currency(a: &CurrencyId, b: &CurrencyId) -> Result<(), MoneyError>` |
| FC-041 | `src/monetary/validation/scale.rs` | `validate_scale(value: &Money, policy: &ScalePolicy) -> Result<(), MoneyError>` |

Acceptance: compile each signature against the actual provider and consumer, verify type identity and visibility, check all supported feature/target combinations, exercise typed failures and resource budgets, verify historical canonical bytes unchanged. Remaining FC-042–487 require subsequent signature review; no claim of full interface closure.


## Batch 179 — Numerical and monetary work-package enrichment

See `common/rust/crates/common/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md` for FC-001–041: individual implementation changes, inherited signatures, canonical acceptance and dependency routing. All proposed; no fresh source or Rust execution, no admission or gate closure.


## B407 — Numerical interface completion proposal (not admitted)

Existing representative declarations remain historical until ratification. FC-006 `src/numeric/integer/checked.rs` owns checked integer add/subtract/multiply, negation, comparison, Euclidean quotient/remainder and gcd. For nonzero b, a=b*q+r, 0<=r<abs(b); zero divisor is a typed error. Truncating division, if exposed, must be separately named. No bounded integer wrap or unchecked allocation.

FC-008 `src/numeric/fractions/rational.rs` owns normalized Rational construction (positive denominator, gcd reduction, zero represented as 0/1), checked add/subtract/multiply/divide/negate and exact comparison. All expensive operations take the same caller WorkBudget; preflight bit lengths and reserve memory fallibly. Comparison may use cross products only within budget; exhaustion is not equality. No conversion to float or decimal for exact comparison. Candidate signatures: `checked_div(&self, rhs: &Rational, budget: &mut WorkBudget) -> Result<Rational, NumericError>` and `checked_cmp(&self, rhs: &Rational, budget: &mut WorkBudget) -> Result<Ordering, NumericError>`; names and error variants remain provisional.

FC-018 `src/numeric/approximation/error_bounds.rs` owns validated closed enclosures. Propose `Enclosure<T>` with private bounds and a qualified budgeted ordering contract, initially Decimal and Rational only; do not use unrestricted PartialOrd or assume arbitrary user-defined ordering is trustworthy. `new(lower: T, upper: T, budget: &mut WorkBudget) -> Result<Enclosure<T>, NumericError>` is illustrative; trait ownership and FC-008 dependency admission remain open. Reject inverted/unordered bounds; equal bounds allowed. Construction proves ordering, not containment of an unknown true value; approximation producers must supply containment evidence. Decode through same constructor. No implicit clipping or rounding. Probability validates both bounds within [0,1]. Preserve existing Decimal compatibility via qualified adapter, not an independent implementation.

Reference checks executed in Python: 1640 nonzero integer divisor pairs (Euclidean reconstruction and remainder bounds); 1849 rational pairs (add/subtract inverse, division inverse when defined, exact comparison); 946 ordered rational intervals (midpoint containment). These are finite mathematical checks, not Rust conformance, resource tests or proof of numerical error bounds.

Candidate path check: all three B406 paths are absent from the 487 canonical work-package paths. This does not establish absence from the entire noncanonical inventory; no identifiers assigned. No dependency edges admitted. FC-018 rational ordering binding requires explicit G3 review. All existing contracts and gates preserved.


## B410 — Atomic numerical interface amendment draft

Retain the original representative signatures as historical evidence until owner approval. Proposed exact symbol bindings (not compiled):

| Owner | Candidate declaration | Semantics |
|---|---|---|
| FC-002 | `parse_decimal(text: &str, grammar: &DecimalGrammarEdition, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` | Immutable grammar; no ambient locale |
| FC-004 | `subtract_decimal`, `multiply_decimal` with same arguments/result as `add_decimal` | Exact decimal results or typed failure |
| FC-004 | `divide_decimal_exact(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>` | No implicit rounding; zero divisor rejected |
| FC-006 | `div_rem_euclid(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<(BigInt, BigInt), NumericError>` | Nonnegative remainder smaller than absolute divisor |
| FC-008 | `checked_add`, `checked_sub`, `checked_mul`, `checked_div` on Rational, each with borrowed rhs and mutable budget, returning `Result<Rational, NumericError>` | Normalized exact output |
| FC-008 | `checked_cmp(&self, rhs: &Rational, budget: &mut WorkBudget) -> Result<Ordering, NumericError>` | Exhaustion is not equality |
| FC-018 | `Enclosure<T = Decimal>` with private bounds and budgeted `new` | Default type parameter preserves existing Decimal return notation, not constructor compatibility |

Propose sealed bound-ordering capability owned internally by FC-018, implemented only for Decimal via FC-003 and Rational via FC-008. No unrestricted PartialOrd or consumer-defined ordering. Constructor budget change requires explicit compatibility review; do not claim source compatibility. FC-021 and FC-023 retain Decimal enclosure outputs, explicitly `Enclosure<Decimal>` in the amended signatures. The lexical audit of eight signature registers found exactly three representative rows containing Enclosure (FC-018/021/023); this is not an exhaustive symbol usage audit. Probability candidate uses `Enclosure<Rational>` only with separate containment evidence and interval validation. Grammar edition type placement and cross-module visibility remain approval conditions. FC-029 unbudgeted monetary comparison also needs explicit qualification; do not silently treat it as bounded. No new canonical edges or identifiers admitted.


## B411 — grammar and monetary comparison amendment candidates

FC-002 owns `DecimalGrammarEdition` alongside parsing, with private fields and validated immutable grammar identity; FC-129 selectively exports it only if required by the admitted parser API. Grammar selection is explicit, independent of locale; unsupported editions fail. Legacy FC-105 must bind an explicit compatible edition; FC-249 owns locale interpretation before canonical parsing, not another decimal engine. No new file required. Proposed `parse_decimal(text: &str, grammar: &DecimalGrammarEdition, budget: &mut WorkBudget) -> Result<Decimal, NumericError>`.

FC-029 proposed `compare_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<Ordering, MoneyError>`. FC-040 checks qualified currency identity before numerical comparison; FC-003 is a candidate exact comparison provider, not an admitted edge. Charge identity validation and magnitude comparison; preserve typed exhaustion and cancellation through MoneyError without mapping to equality. No implicit FX or quantization. Acceptance: equal exact amounts at different representational scales compare equal; same code with different historical identity fails; exhausted budget never returns Ordering. FC-123 selectively exports the admitted signature. Existing declarations above are historical candidates until atomic approval.
