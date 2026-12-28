# Batch 157 — Financial mathematics prerequisites

Archive-based assessment; no fresh repository retrieval. All anchors remain open.

## FC-310 — Calendar

Original: | FC-310 `src/financial_math/cash_flows/present_value.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 106 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-186 `src/calendar/day_count/conventions.rs`. Explicit day count and valuation date; no implicit annual fraction. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-310 — Common Money

Original: | FC-310 `src/financial_math/cash_flows/present_value.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 106 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Preserve signed exact cash flows; currency identity via FC-025; no intermediate quantisation. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-311 — Common numeric interpolation

Original: | FC-311 `src/financial_math/curves/interpolation.rs` | Common numeric interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs | 101, 106 | Bind exact export of FC-021 `src/numeric/approximation/interpolation.rs`; prove Common numeric interpolation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-021 `src/numeric/approximation/interpolation.rs`. Require ordered distinct knots, declared extrapolation and curve convention; no hidden extrapolation. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-314 — Calendar

Original: | FC-314 `src/financial_math/rates/conventions.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 101, 106 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-186 `src/calendar/day_count/conventions.rs`. Bind day count edition; distinguish compounding frequency from elapsed time. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-314 — Common numeric

Original: | FC-314 `src/financial_math/rates/conventions.rs` | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | 101, 106 | Bind exact export of FC-132 `src/numeric/mod.rs`; prove Common numeric semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Exact rational periodic rates; noninteger powers require FC-023 and FC-018. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-317 — Common rounding

Original: | FC-317 `src/financial_math/results/quantisation.rs` | Common rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | 101, 106 | Bind exact export of FC-134 `src/numeric/rounding/mod.rs`; prove Common rounding semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-016 `src/numeric/rounding/quantization.rs`. Explicit quantum and rounding mode; preserve residual via FC-017. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-317 — monetary conversion

Original: | FC-317 `src/financial_math/results/quantisation.rs` | monetary conversion → provider candidate: FC-124 src/monetary/conversion/mod.rs | 101, 106 | Bind exact export of FC-124 `src/monetary/conversion/mod.rs`; prove monetary conversion semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-034 `src/monetary/conversion/quantized.rs`. Return qualified monetary quantisation, not FX conversion. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-318 — Calendar

Original: | FC-318 `src/financial_math/schedules/amortisation.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 106 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-186 `src/calendar/day_count/conventions.rs`. Day count plus schedule boundaries FC-188; reject missing schedule policy. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-318 — Common Money

Original: | FC-318 `src/financial_math/schedules/amortisation.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 106 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Conserve principal; distinguish accrued interest, payment and closing balance. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-320 — Common numerical approximation

Original: | FC-320 `src/financial_math/sensitivity/derivatives.rs` | Common numerical approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | 101, 106, 116 | Bind exact export of FC-128 `src/numeric/approximation/mod.rs`; prove Common numerical approximation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-018 `src/numeric/approximation/error_bounds.rs`. Enclose sensitivity error; derivative provider remains conditional on extension admission. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-322 — Common solvers

Original: | FC-322 `src/financial_math/solvers/irr.rs` | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | 101, 106 | Bind exact export of FC-022 `src/numeric/approximation/solvers.rs`; prove Common solvers semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-022 `src/numeric/approximation/solvers.rs`. Require bracket and residual certificate; distinguish multiple roots, no root and unresolved search. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-324 — Common transcendental algorithms

Original: | FC-324 `src/financial_math/time_value/discounting.rs` | Common transcendental algorithms → provider candidate: FC-023 src/numeric/approximation/transcendental.rs | 101, 106 | Bind exact export of FC-023 `src/numeric/approximation/transcendental.rs`; prove Common transcendental algorithms semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-023 `src/numeric/approximation/transcendental.rs`. Qualify fractional powers and domain; exact integer powers where possible; bound error. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## Reference verification

14432 exact Fraction assertions across 7216 signed principal, rate and integer-period combinations. Forward and inverse compounding identities only; no fractional powers, root search, actual Rust or amortisation verification. Cumulative 76/312 assessed, all open.
