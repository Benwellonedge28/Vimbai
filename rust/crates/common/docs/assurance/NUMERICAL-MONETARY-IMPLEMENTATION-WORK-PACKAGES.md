# Batch 179 — Numerical and monetary implementation enrichment

Design only. Source evidence inherited from pinned money.rs (blob b16044469561c837cd6dde8ab67bf3f6600dca05), document_money.rs and numbers.rs assessments; no fresh source retrieval. Proposed signatures are not verified exports. G1/G2/G3 remain open.

## FC-001 — `src/numeric/decimal/representation.rs`

- **Responsibility:** Exact coefficient and signed scale
- **Inputs:** Integer coefficient and scale
- **Outputs:** Validated decimal
- **Invariant:** No float conversion or fixed monetary scale
- **Failure:** Unrepresentable scale or budget exhaustion
- **Prerequisite anchor:** numeric/integer/checked
- **Acceptance counterexample:** Equal values with different scales compare equal; huge coefficient survives.

**Proposed interface:** `Decimal::from_parts(coefficient: BigInt, scale: Scale, budget: &mut WorkBudget) -> Result<Decimal, NumericError>`

**Implementation change:** Normalize coefficient and signed scale without expanding powers of ten unnecessarily; reserve coefficient work first.

**Inherited dependency routing:**

| FC-001 | `src/numeric/decimal/representation.rs` | 2 | 2 | FC-006 |  | Equal values with different scales compare equal; huge coefficient survives. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-002 — `src/numeric/decimal/parsing.rs`

- **Responsibility:** Strict decimal text parser
- **Inputs:** Text and explicit grammar version
- **Outputs:** Exact decimal
- **Invariant:** No implicit locale or rounding
- **Failure:** Malformed text or exhausted budget
- **Prerequisite anchor:** numeric/decimal/representation
- **Acceptance counterexample:** Reject NaN, infinity and ambiguous separators.

**Proposed interface:** `parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, NumericError>`

**Implementation change:** Validate lexical grammar and exponent before allocating; reject malformed or over-budget text.

**Inherited dependency routing:**

| FC-002 | `src/numeric/decimal/parsing.rs` | 3 | 3 | FC-001 |  | Reject NaN, infinity and ambiguous separators. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-003 — `src/numeric/decimal/comparison.rs`

- **Responsibility:** Exact total numerical ordering
- **Inputs:** Two decimals
- **Outputs:** Ordering
- **Invariant:** Scale alignment must preserve value
- **Failure:** Resource exhaustion
- **Prerequisite anchor:** numeric/decimal/representation
- **Acceptance counterexample:** Compare negative values and unequal scales without rounding.

**Proposed interface:** `compare_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Ordering, NumericError>`

**Implementation change:** Compare sign and magnitude before scale alignment; bound any required alignment.

**Inherited dependency routing:**

| FC-003 | `src/numeric/decimal/comparison.rs` | 3 | 3 | FC-001 |  | Compare negative values and unequal scales without rounding. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-004 — `src/numeric/decimal/arithmetic.rs`

- **Responsibility:** Exact addition subtraction multiplication and division classification
- **Inputs:** Decimals and operation
- **Outputs:** Exact decimal or rational result
- **Invariant:** Nonterminating quotient not silently rounded
- **Failure:** Zero divisor or budget exhaustion
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** 1/3 remains rational; 0.1+0.2 equals 0.3.

**Proposed interface:** `add_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Decimal, NumericError>`

**Implementation change:** Align scales with checked arithmetic; reserve intermediate coefficient growth before addition.

**Inherited dependency routing:**

| FC-004 | `src/numeric/decimal/arithmetic.rs` | 3 | 3 | FC-008 |  | 1/3 remains rational; 0.1+0.2 equals 0.3. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-005 — `src/numeric/decimal/canonical.rs`

- **Responsibility:** Canonical decimal semantic normalization
- **Inputs:** Exact decimal and version
- **Outputs:** Normalized decimal
- **Invariant:** Equivalent values normalize identically; historical bytes remain separate
- **Failure:** Unsupported version
- **Prerequisite anchor:** numeric/decimal/representation
- **Acceptance counterexample:** Negative zero and trailing zeros normalize under same version.

**Proposed interface:** `canonical_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, NumericError>`

**Implementation change:** Select encoding edition before rendering; normalize equivalent values only for new canonical output.

**Inherited dependency routing:**

| FC-005 | `src/numeric/decimal/canonical.rs` | 3 | 3 | FC-001 |  | Negative zero and trailing zeros normalize under same version. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-006 — `src/numeric/integer/checked.rs`

- **Responsibility:** Checked integer operations
- **Inputs:** Integers and operation
- **Outputs:** Exact integer or typed failure
- **Invariant:** No wraparound
- **Failure:** Overflow of bounded representation or budget exhaustion
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Maximum bounded integer plus one never wraps.

**Proposed interface:** `checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, NumericError>`

**Implementation change:** Reserve integer growth and reject resource exhaustion before mutation.

**Inherited dependency routing:**

| FC-006 | `src/numeric/integer/checked.rs` | 1 | 1 |  |  | Maximum bounded integer plus one never wraps. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-007 — `src/numeric/integer/conversion.rs`

- **Responsibility:** Lossless integer conversion
- **Inputs:** Integer and target representation
- **Outputs:** Converted integer
- **Invariant:** No truncation or saturation
- **Failure:** Out of range
- **Prerequisite anchor:** numeric/integer/checked
- **Acceptance counterexample:** Negative to unsigned fails.

**Proposed interface:** `to_i64(value: &BigInt) -> Result<i64, NumericError>`

**Implementation change:** Use checked narrowing conversion; reject both signed boundary overflows.

**Inherited dependency routing:**

| FC-007 | `src/numeric/integer/conversion.rs` | 2 | 2 | FC-006 |  | Negative to unsigned fails. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-008 — `src/numeric/fractions/rational.rs`

- **Responsibility:** Reduced exact rational representation
- **Inputs:** Numerator and denominator
- **Outputs:** Normalized rational
- **Invariant:** Positive denominator; zero represented uniquely
- **Failure:** Zero denominator
- **Prerequisite anchor:** numeric/integer/checked
- **Acceptance counterexample:** 2/6 equals 1/3; zero denominator rejected.

**Proposed interface:** `Rational::new(numerator: BigInt, denominator: BigInt, budget: &mut WorkBudget) -> Result<Rational, NumericError>`

**Implementation change:** Reject zero denominator; normalize denominator sign and reduce by gcd under budget.

**Inherited dependency routing:**

| FC-008 | `src/numeric/fractions/rational.rs` | 2 | 2 | FC-006 |  | 2/6 equals 1/3; zero denominator rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-009 — `src/numeric/fractions/ratio.rs`

- **Responsibility:** Dimensionless exact ratio
- **Inputs:** Comparable quantities
- **Outputs:** Rational ratio
- **Invariant:** Denominator nonzero; units compatible
- **Failure:** Undefined ratio or incompatible units
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** 0/0 is not zero.

**Proposed interface:** `Ratio::new(value: Rational) -> Ratio`

**Implementation change:** Keep dimensionless rational semantics; do not implicitly multiply by 100.

**Inherited dependency routing:**

| FC-009 | `src/numeric/fractions/ratio.rs` | 3 | 3 | FC-008 |  | 0/0 is not zero. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-010 — `src/numeric/fractions/percentage.rs`

- **Responsibility:** Explicit percentage convention
- **Inputs:** Exact ratio or percentage
- **Outputs:** Exact converted value
- **Invariant:** Factor 100 explicit; no rounding
- **Failure:** Invalid representation
- **Prerequisite anchor:** numeric/fractions/ratio
- **Acceptance counterexample:** 1/8 converts to 12.5 percent exactly.

**Proposed interface:** `Percentage::from_ratio(value: &Ratio, budget: &mut WorkBudget) -> Result<Percentage, NumericError>`

**Implementation change:** Convert ratio to percentage exactly once; retain unit distinction.

**Inherited dependency routing:**

| FC-010 | `src/numeric/fractions/percentage.rs` | 4 | 4 | FC-009 |  | 1/8 converts to 12.5 percent exactly. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-011 — `src/numeric/precision/context.rs`

- **Responsibility:** Explicit approximation and resource policy
- **Inputs:** Requested precision, rounding and budget
- **Outputs:** Validated context
- **Invariant:** No implicit global precision
- **Failure:** Unsupported policy or invalid budget
- **Prerequisite anchor:** numeric/rounding/modes
- **Acceptance counterexample:** Concurrent contexts cannot change each other.

**Proposed interface:** `PrecisionContext::validate(&self) -> Result<(), NumericError>`

**Implementation change:** Validate precision, rounding and resource policy together; reject contradictory configuration.

**Inherited dependency routing:**

| FC-011 | `src/numeric/precision/context.rs` | 2 | 2 | FC-015 |  | Concurrent contexts cannot change each other. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-012 — `src/numeric/precision/exactness.rs`

- **Responsibility:** Classify exact versus approximate results
- **Inputs:** Result and evidence
- **Outputs:** Exactness classification
- **Invariant:** Approximation cannot masquerade as exact
- **Failure:** Missing error evidence
- **Prerequisite anchor:** numeric/precision/context
- **Acceptance counterexample:** Rounded 1/3 never marked exact.

**Proposed interface:** `Exactness::is_exact(&self) -> bool`

**Implementation change:** Distinguish exact, rounded and bounded results; never infer exactness from display digits.

**Inherited dependency routing:**

| FC-012 | `src/numeric/precision/exactness.rs` | 3 | 3 | FC-011 |  | Rounded 1/3 never marked exact. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-013 — `src/numeric/precision/representability.rs`

- **Responsibility:** Determine exact decimal representability
- **Inputs:** Reduced rational and target scale policy
- **Outputs:** Representability result
- **Invariant:** Denominator factors determine termination
- **Failure:** Budget exhaustion
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** 1/8 terminates; 1/3 does not.

**Proposed interface:** `is_representable(value: &Rational, scale: Scale, budget: &mut WorkBudget) -> Result<bool, NumericError>`

**Implementation change:** Reduce denominator and check decimal representability at requested scale without approximate division.

**Inherited dependency routing:**

| FC-013 | `src/numeric/precision/representability.rs` | 3 | 3 | FC-008 |  | 1/8 terminates; 1/3 does not. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-014 — `src/numeric/precision/scale.rs`

- **Responsibility:** Checked scale manipulation
- **Inputs:** Scale and requested change
- **Outputs:** Validated scale
- **Invariant:** No implicit quantization
- **Failure:** Scale overflow
- **Prerequisite anchor:** numeric/integer/checked
- **Acceptance counterexample:** Extreme scale difference fails explicitly.

**Proposed interface:** `Scale::try_from_i64(value: i64) -> Result<Scale, NumericError>`

**Implementation change:** Validate signed scale and checked scale arithmetic; do not clamp negative values silently.

**Inherited dependency routing:**

| FC-014 | `src/numeric/precision/scale.rs` | 2 | 2 | FC-006 |  | Extreme scale difference fails explicitly. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-015 — `src/numeric/rounding/modes.rs`

- **Responsibility:** Define explicit rounding conventions
- **Inputs:** Versioned mode identifier
- **Outputs:** Validated mode
- **Invariant:** Unknown mode never defaults
- **Failure:** Unsupported mode
- **Prerequisite anchor:** none
- **Acceptance counterexample:** Half-even and half-away distinguish 2.5.

**Proposed interface:** `RoundingMode::validate_for(&self, policy: &QuantizationPolicy) -> Result<(), NumericError>`

**Implementation change:** Bind rounding mode to policy edition; reject unsupported mode rather than substitute half-even.

**Inherited dependency routing:**

| FC-015 | `src/numeric/rounding/modes.rs` | 1 | 1 |  |  | Half-even and half-away distinguish 2.5. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-016 — `src/numeric/rounding/quantization.rs`

- **Responsibility:** Round to explicit quantum
- **Inputs:** Exact rational, quantum and mode
- **Outputs:** Rounded decimal plus residual
- **Invariant:** Original equals rounded plus residual
- **Failure:** Invalid quantum or mode
- **Prerequisite anchor:** numeric/rounding/modes
- **Acceptance counterexample:** Negative ties obey selected mode.

**Proposed interface:** `quantize(value: &Rational, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Decimal>, NumericError>`

**Implementation change:** Compute integer quotient and remainder; apply selected tie rule and return residual.

**Inherited dependency routing:**

| FC-016 | `src/numeric/rounding/quantization.rs` | 2 | 2 | FC-015 |  | Negative ties obey selected mode. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-017 — `src/numeric/rounding/residual.rs`

- **Responsibility:** Represent exact quantization difference
- **Inputs:** Original and rounded value
- **Outputs:** Exact residual
- **Invariant:** Conservation identity
- **Failure:** Incompatible representation
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** Residual reconstructs original 1/3 exactly.

**Proposed interface:** `residual(original: &Rational, rounded: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>`

**Implementation change:** Compute original minus rounded exactly; preserve signed residual and unit.

**Inherited dependency routing:**

| FC-017 | `src/numeric/rounding/residual.rs` | 3 | 3 | FC-008 |  | Residual reconstructs original 1/3 exactly. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-018 — `src/numeric/approximation/error_bounds.rs`

- **Responsibility:** Represent certified error enclosure
- **Inputs:** Approximate value and bounds
- **Outputs:** Validated enclosure
- **Invariant:** Lower bound <= true value <= upper bound requires evidence
- **Failure:** Invalid or uncertified enclosure
- **Prerequisite anchor:** numeric/decimal/comparison
- **Acceptance counterexample:** Reject inverted interval.

**Proposed interface:** `Enclosure::new(lower: Decimal, upper: Decimal) -> Result<Enclosure, NumericError>`

**Implementation change:** Validate ordered endpoints; require outward rounding for approximate operations.

**Inherited dependency routing:**

| FC-018 | `src/numeric/approximation/error_bounds.rs` | 4 | 4 | FC-003 |  | Reject inverted interval. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-019 — `src/numeric/approximation/finite.rs`

- **Responsibility:** Validate finite decimal approximation outcomes
- **Inputs:** Candidate result and evidence
- **Outputs:** Finite typed outcome
- **Invariant:** No NaN or infinity sentinel
- **Failure:** Nonconvergence or undefined domain
- **Prerequisite anchor:** numeric/approximation/error_bounds
- **Acceptance counterexample:** Overflow cannot become infinity.

**Proposed interface:** `Finite::try_from_f64(value: f64) -> Result<Finite, NumericError>`

**Implementation change:** Reject NaN and infinities at approximate boundary; never use this type for authoritative Money.

**Inherited dependency routing:**

| FC-019 | `src/numeric/approximation/finite.rs` | 5 | 5 | FC-018 |  | Overflow cannot become infinity. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-020 — `src/numeric/approximation/tolerance.rs`

- **Responsibility:** Evaluate explicit stopping tolerance
- **Inputs:** Residual bound and tolerance
- **Outputs:** Satisfied or unsatisfied
- **Invariant:** Nonnegative tolerance; no hidden threshold
- **Failure:** Invalid tolerance
- **Prerequisite anchor:** numeric/approximation/error_bounds
- **Acceptance counterexample:** Zero tolerance cannot accept nonzero residual.

**Proposed interface:** `Tolerance::validate(&self) -> Result<(), NumericError>`

**Implementation change:** Validate absolute and relative tolerance and units; reject negative tolerances.

**Inherited dependency routing:**

| FC-020 | `src/numeric/approximation/tolerance.rs` | 5 | 5 | FC-018 |  | Zero tolerance cannot accept nonzero residual. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-021 — `src/numeric/approximation/interpolation.rs`

- **Responsibility:** Generic numerical interpolation
- **Inputs:** Ordered knots, query and method
- **Outputs:** Exact or bounded result
- **Invariant:** Duplicate knots and extrapolation policy explicit
- **Failure:** Invalid knots or unsupported extrapolation
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** Linear midpoint exact; duplicate abscissa rejected.

**Proposed interface:** `interpolate(points: &[Point], x: &Decimal, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>`

**Implementation change:** Validate ordered distinct knots and explicit extrapolation policy; return enclosure.

**Inherited dependency routing:**

| FC-021 | `src/numeric/approximation/interpolation.rs` | 3 | 3 | FC-008 |  | Linear midpoint exact; duplicate abscissa rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-022 — `src/numeric/approximation/solvers.rs`

- **Responsibility:** Bounded deterministic root solving
- **Inputs:** Function contract, bracket, tolerance and budget
- **Outputs:** Root enclosure or failure
- **Invariant:** No convergence claim without evidence
- **Failure:** No bracket, cancellation or exhaustion
- **Prerequisite anchor:** numeric/approximation/tolerance
- **Acceptance counterexample:** Nonconvergent function returns failure.

**Proposed interface:** `solve_root<F: ScalarFunction>(f: &F, bracket: &Interval, policy: &SolverPolicy, budget: &mut WorkBudget) -> Result<RootEvidence, NumericError>`

**Implementation change:** Validate bracket and convergence policy; stop on budget or iteration exhaustion with typed failure.

**Inherited dependency routing:**

| FC-022 | `src/numeric/approximation/solvers.rs` | 6 | 6 | FC-020 |  | Nonconvergent function returns failure. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-023 — `src/numeric/approximation/transcendental.rs`

- **Responsibility:** Decimal exp log and related approximations
- **Inputs:** Exact argument, function and precision context
- **Outputs:** Certified approximation
- **Invariant:** Domain and error bounds explicit; no float fallback
- **Failure:** Domain error or nonconvergence
- **Prerequisite anchor:** numeric/approximation/error_bounds
- **Acceptance counterexample:** log(1)=0; log(0) rejected.

**Proposed interface:** `evaluate_transcendental(op: TranscendentalOp, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>`

**Implementation change:** Check function domain; use qualified algorithm and return certified enclosure or failure.

**Inherited dependency routing:**

| FC-023 | `src/numeric/approximation/transcendental.rs` | 5 | 5 | FC-018 |  | log(1)=0; log(0) rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-024 — `src/monetary/representation/amount.rs`

- **Responsibility:** Canonical Money amount representation
- **Inputs:** Exact decimal
- **Outputs:** Money value
- **Invariant:** Single authoritative representation
- **Failure:** Invalid decimal or budget exhaustion
- **Prerequisite anchor:** numeric/decimal/representation
- **Acceptance counterexample:** More than six fractional places retained internally.

**Proposed interface:** `Money::parse(text: &str) -> Result<Money, MoneyError>`

**Implementation change:** Retain Money(BigDecimal) and root reexport; strict parsing routes through FC-032, not a second type.

**Inherited dependency routing:**

| FC-024 | `src/monetary/representation/amount.rs` | 3 | 3 | FC-001 |  | More than six fractional places retained internally. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-025 — `src/monetary/representation/currency_amount.rs`

- **Responsibility:** Bind amount to stable currency identity
- **Inputs:** Money and currency reference
- **Outputs:** Currency-tagged amount
- **Invariant:** Identity not inferred from display code
- **Failure:** Missing or ambiguous identity
- **Prerequisite anchor:** monetary/representation/amount
- **Acceptance counterexample:** Same code reused historically does not imply same currency.

**Proposed interface:** `CurrencyAmount::new(amount: Money, currency: CurrencyId) -> CurrencyAmount`

**Implementation change:** Compose Money with validated CurrencyId; preserve identity and edition.

**Inherited dependency routing:**

| FC-025 | `src/monetary/representation/currency_amount.rs` | 4 | 4 | FC-024 |  | Same code reused historically does not imply same currency. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-026 — `src/monetary/representation/signed_amount.rs`

- **Responsibility:** Signed monetary view
- **Inputs:** Money and sign semantics
- **Outputs:** Signed amount
- **Invariant:** No independent numeric storage engine
- **Failure:** Invalid sign encoding
- **Prerequisite anchor:** monetary/representation/amount
- **Acceptance counterexample:** Negative values retained without imposing ledger side rules.

**Proposed interface:** `SignedAmount::new(amount: Money) -> SignedAmount`

**Implementation change:** Use alias or validated view of Money; no second arithmetic representation.

**Inherited dependency routing:**

| FC-026 | `src/monetary/representation/signed_amount.rs` | 4 | 4 | FC-024 |  | Negative values retained without imposing ledger side rules. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-027 — `src/monetary/arithmetic/addition.rs`

- **Responsibility:** Exact monetary addition
- **Inputs:** Compatible amounts
- **Outputs:** Exact sum
- **Invariant:** No mixed currency addition
- **Failure:** Currency mismatch
- **Prerequisite anchor:** monetary/validation/currency_compatibility
- **Acceptance counterexample:** USD plus EUR rejected.

**Proposed interface:** `add_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>`

**Implementation change:** Check currency equality before exact addition; reserve intermediate growth.

**Inherited dependency routing:**

| FC-027 | `src/monetary/arithmetic/addition.rs` | 6 | 6 | FC-040 |  | USD plus EUR rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-028 — `src/monetary/arithmetic/subtraction.rs`

- **Responsibility:** Exact monetary difference
- **Inputs:** Compatible amounts
- **Outputs:** Exact difference
- **Invariant:** No implicit nonnegative restriction
- **Failure:** Currency mismatch
- **Prerequisite anchor:** monetary/validation/currency_compatibility
- **Acceptance counterexample:** Smaller minus larger yields negative amount.

**Proposed interface:** `subtract_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>`

**Implementation change:** Check currency equality before exact subtraction; preserve sign.

**Inherited dependency routing:**

| FC-028 | `src/monetary/arithmetic/subtraction.rs` | 6 | 6 | FC-040 |  | Smaller minus larger yields negative amount. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-029 — `src/monetary/arithmetic/comparison.rs`

- **Responsibility:** Compare compatible monetary amounts
- **Inputs:** Two amounts
- **Outputs:** Ordering
- **Invariant:** No comparison by currency code alone
- **Failure:** Currency mismatch
- **Prerequisite anchor:** monetary/validation/currency_compatibility
- **Acceptance counterexample:** Different historical identities rejected.

**Proposed interface:** `compare_money(a: &CurrencyAmount, b: &CurrencyAmount) -> Result<Ordering, MoneyError>`

**Implementation change:** Check currency identity before comparison; qualify budgeted comparison signature before admission.

**Inherited dependency routing:**

| FC-029 | `src/monetary/arithmetic/comparison.rs` | 6 | 6 | FC-040 |  | Different historical identities rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-030 — `src/monetary/arithmetic/multiplication.rs`

- **Responsibility:** Scale amount by exact scalar
- **Inputs:** Money and rational factor
- **Outputs:** Exact amount or rational intermediate
- **Invariant:** No currency change or implicit rounding
- **Failure:** Budget exhaustion
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** Multiply 0.01 by 1/3 retains exact intermediate.

**Proposed interface:** `multiply_money(a: &Money, factor: &Decimal, budget: &mut WorkBudget) -> Result<Money, MoneyError>`

**Implementation change:** Multiply exact coefficients with checked scale and resource reservation; no implicit quantization.

**Inherited dependency routing:**

| FC-030 | `src/monetary/arithmetic/multiplication.rs` | 3 | 3 | FC-008 |  | Multiply 0.01 by 1/3 retains exact intermediate. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-031 — `src/monetary/arithmetic/division.rs`

- **Responsibility:** Divide amount by scalar or compatible amount
- **Inputs:** Money and divisor
- **Outputs:** Exact amount intermediate or ratio
- **Invariant:** Result dimension explicit
- **Failure:** Zero divisor or currency mismatch
- **Prerequisite anchor:** numeric/fractions/rational
- **Acceptance counterexample:** Division by zero typed failure.

**Proposed interface:** `divide_checked(a: &Money, b: &Money, policy: &DivisionPolicy, budget: &mut WorkBudget) -> Result<DivisionEvidence, MoneyError>`

**Implementation change:** Reject zero divisor; return exact rational or explicitly rounded evidence under policy.

**Inherited dependency routing:**

| FC-031 | `src/monetary/arithmetic/division.rs` | 3 | 3 | FC-008 |  | Division by zero typed failure. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-032 — `src/monetary/conversion/exact.rs`

- **Responsibility:** Lossless representation conversion
- **Inputs:** Money and target representation
- **Outputs:** Equivalent value
- **Invariant:** No exchange rate selection
- **Failure:** Nonrepresentable target
- **Prerequisite anchor:** numeric/precision/representability
- **Acceptance counterexample:** Reject lossy fixed-scale conversion.

**Proposed interface:** `parse_money_exact(text: &str, budget: &mut WorkBudget) -> Result<Money, MoneyError>`

**Implementation change:** Parse original decimal lexeme with budget; reject float fallback and distinguish absence at caller boundary.

**Inherited dependency routing:**

| FC-032 | `src/monetary/conversion/exact.rs` | 4 | 4 | FC-013 |  | Reject lossy fixed-scale conversion. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-033 — `src/monetary/conversion/loss_detection.rs`

- **Responsibility:** Detect conversion loss
- **Inputs:** Original and candidate value
- **Outputs:** Exact loss evidence
- **Invariant:** No tolerance-based equality
- **Failure:** Incompatible currency
- **Prerequisite anchor:** monetary/arithmetic/subtraction
- **Acceptance counterexample:** One smallest nonzero residual detected.

**Proposed interface:** `detect_loss(original: &Decimal, converted: &Decimal, budget: &mut WorkBudget) -> Result<LossEvidence, MoneyError>`

**Implementation change:** Compare exact source and converted values; expose signed difference and loss classification.

**Inherited dependency routing:**

| FC-033 | `src/monetary/conversion/loss_detection.rs` | 7 | 7 | FC-028 |  | One smallest nonzero residual detected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-034 — `src/monetary/conversion/quantized.rs`

- **Responsibility:** Explicit monetary quantization
- **Inputs:** Money, quantum and mode
- **Outputs:** Amount plus residual
- **Invariant:** Conservation; policy supplied externally
- **Failure:** Invalid quantum
- **Prerequisite anchor:** numeric/rounding/quantization
- **Acceptance counterexample:** Six-place boundary rejects or explicitly quantizes per version.

**Proposed interface:** `quantize_money(value: &Money, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, MoneyError>`

**Implementation change:** Quantize once using FC-016; retain policy identity and residual.

**Inherited dependency routing:**

| FC-034 | `src/monetary/conversion/quantized.rs` | 3 | 3 | FC-016 |  | Six-place boundary rejects or explicitly quantizes per version. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-035 — `src/monetary/allocation/proportional.rs`

- **Responsibility:** Allocate by exact proportions
- **Inputs:** Amount, shares and policy
- **Outputs:** Allocation with residual evidence
- **Invariant:** Sum equals original
- **Failure:** Invalid shares or infeasible quantum
- **Prerequisite anchor:** monetary/allocation/remainder
- **Acceptance counterexample:** Split 0.01 across three recipients conserves total.

**Proposed interface:** `allocate_proportional(total: &Money, recipients: &[RecipientId], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>`

**Implementation change:** Delegate equal weights to FC-036; require unique stable recipient identities.

**Inherited dependency routing:**

| FC-035 | `src/monetary/allocation/proportional.rs` | 5 | 5 | FC-037 |  | Split 0.01 across three recipients conserves total. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-036 — `src/monetary/allocation/weighted.rs`

- **Responsibility:** Allocate using normalized weights
- **Inputs:** Amount and weights
- **Outputs:** Conserved allocation
- **Invariant:** Nonnegative weights and nonzero total
- **Failure:** All-zero weights
- **Prerequisite anchor:** monetary/allocation/proportional
- **Acceptance counterexample:** Zero weight receives no allocation.

**Proposed interface:** `allocate_checked(total: &Money, shares: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>`

**Implementation change:** Validate weights and identities; use absolute integer target, exact quotas, floors and bounded residual distribution; restore sign.

**Inherited dependency routing:**

| FC-036 | `src/monetary/allocation/weighted.rs` | 6 | 6 | FC-035 |  | Zero weight receives no allocation. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-037 — `src/monetary/allocation/remainder.rs`

- **Responsibility:** Distribute quantization residual deterministically
- **Inputs:** Exact shares, quantum and stable tie keys
- **Outputs:** Adjusted shares
- **Invariant:** No iteration-order dependence
- **Failure:** Infeasible quantum or duplicate tie keys
- **Prerequisite anchor:** numeric/rounding/residual
- **Acceptance counterexample:** Permutation preserves recipient results.

**Proposed interface:** `rank_remainders(shares: &[ExactQuota], budget: &mut WorkBudget) -> Result<Vec<RecipientId>, AllocationError>`

**Implementation change:** Rank exact fractional remainders descending with stable identity tie-break; no approximate sorting.

**Inherited dependency routing:**

| FC-037 | `src/monetary/allocation/remainder.rs` | 4 | 4 | FC-017 |  | Permutation preserves recipient results. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-038 — `src/monetary/allocation/reconciliation.rs`

- **Responsibility:** Verify allocation conservation
- **Inputs:** Original and allocated amounts
- **Outputs:** Conservation evidence
- **Invariant:** Exact equality in same currency
- **Failure:** Mismatch or missing share
- **Prerequisite anchor:** monetary/arithmetic/addition
- **Acceptance counterexample:** One-unit shortfall rejected.

**Proposed interface:** `reconcile_allocation(target: &Money, result: &AllocationResult, budget: &mut WorkBudget) -> Result<(), AllocationError>`

**Implementation change:** Verify sum equals quantized target, recipient coverage and sign; reject incomplete output.

**Inherited dependency routing:**

| FC-038 | `src/monetary/allocation/reconciliation.rs` | 7 | 7 | FC-027 |  | One-unit shortfall rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-039 — `src/monetary/validation/amount.rs`

- **Responsibility:** Validate monetary representation
- **Inputs:** Candidate amount
- **Outputs:** Validated amount
- **Invariant:** No business-specific magnitude cap
- **Failure:** Invalid representation or budget exhaustion
- **Prerequisite anchor:** monetary/representation/amount
- **Acceptance counterexample:** Negative amount valid as generic Money.

**Proposed interface:** `validate_amount(value: &Money, policy: &AmountPolicy) -> Result<(), MoneyError>`

**Implementation change:** Apply explicit amount policy without silently clamping; distinguish invalid and exhausted.

**Inherited dependency routing:**

| FC-039 | `src/monetary/validation/amount.rs` | 4 | 4 | FC-024 |  | Negative amount valid as generic Money. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-040 — `src/monetary/validation/currency_compatibility.rs`

- **Responsibility:** Validate identity equivalence
- **Inputs:** Two currency references
- **Outputs:** Compatibility evidence
- **Invariant:** No implicit FX or redenomination
- **Failure:** Different or unresolved identities
- **Prerequisite anchor:** monetary/representation/currency_amount
- **Acceptance counterexample:** Reused code does not imply compatibility.

**Proposed interface:** `require_same_currency(a: &CurrencyId, b: &CurrencyId) -> Result<(), MoneyError>`

**Implementation change:** Compare authoritative currency identity and edition; reject mismatch without conversion.

**Inherited dependency routing:**

| FC-040 | `src/monetary/validation/currency_compatibility.rs` | 5 | 5 | FC-025 |  | Reused code does not imply compatibility. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.

## FC-041 — `src/monetary/validation/scale.rs`

- **Responsibility:** Validate explicit boundary scale
- **Inputs:** Amount and versioned boundary rule
- **Outputs:** Validated boundary result
- **Invariant:** Internal scale unrestricted by wire rule
- **Failure:** Nonzero excess fractional digits
- **Prerequisite anchor:** numeric/precision/scale
- **Acceptance counterexample:** Trailing zero accepted if lossless; nonzero excess rejected.

**Proposed interface:** `validate_scale(value: &Money, policy: &ScalePolicy) -> Result<(), MoneyError>`

**Implementation change:** Validate scale against selected policy; reject or route explicit quantization, never silently round.

**Inherited dependency routing:**

| FC-041 | `src/monetary/validation/scale.rs` | 3 | 3 | FC-014 |  | Trailing zero accepted if lossless; nonzero excess rejected. |

**Completion:** Execute the inherited acceptance counterexample plus invalid input and resource exhaustion where applicable; compile actual provider and consumers; record commit, toolchain, features and test log digest. No partial authoritative result. Admission pending.
