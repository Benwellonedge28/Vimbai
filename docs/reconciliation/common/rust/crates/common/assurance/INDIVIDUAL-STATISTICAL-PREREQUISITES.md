# Batch 158 — Statistical prerequisites

Archive-based assessment; no fresh source. All anchors remain open.

## FC-327 — Common accumulation

Original: | FC-327 `src/statistics/aggregation/scenarios.rs` | Common accumulation → provider candidate: FC-111 src/accumulation/mod.rs | 107 | Bind exact export of FC-111 `src/accumulation/mod.rs`; prove Common accumulation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-069 `src/accumulation/sum.rs`. Weighted scenario totals use exact sums; reject missing weights and incompatible currencies; preserve scenario identity. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-329 — Common rational

Original: | FC-329 `src/statistics/descriptive/moments.rs` | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | 101, 107 | Bind exact export of FC-008 `src/numeric/fractions/rational.rs`; prove Common rational semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Compute exact mean and central moments; distinguish population and sample denominators. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-329 — accumulation

Original: | FC-329 `src/statistics/descriptive/moments.rs` | accumulation → provider candidate: FC-111 src/accumulation/mod.rs | 101, 107 | Bind exact export of FC-111 `src/accumulation/mod.rs`; prove accumulation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-069 `src/accumulation/sum.rs`. Use exact mergeable sums; empty sample and insufficient degrees of freedom are explicit failures. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-330 — Common approximation

Original: | FC-330 `src/statistics/distributions/continuous.rs` | Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | 101, 107 | Bind exact export of FC-128 `src/numeric/approximation/mod.rs`; prove Common approximation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-018 `src/numeric/approximation/error_bounds.rs`. Require certified error bounds, tail stability and domain checks; FC-023 supplies transcendental primitives. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-331 — Common rational

Original: | FC-331 `src/statistics/distributions/discrete.rs` | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | 101, 107 | Bind exact export of FC-008 `src/numeric/fractions/rational.rs`; prove Common rational semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Validate nonnegative masses and exact normalization; no silent renormalization. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-334 — Common solvers

Original: | FC-334 `src/statistics/estimation/regression.rs` | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | 101, 107, 116 | Bind exact export of FC-022 `src/numeric/approximation/solvers.rs`; prove Common solvers semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-022 `src/numeric/approximation/solvers.rs`. Scalar root solving only where mathematically appropriate; general regression requires conditional matrix solve extension; rank deficiency explicit. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-336 — Calendar

Original: | FC-336 `src/statistics/forecasting/time_series.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 107 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-076 `src/temporal/instant.rs`. Use exact instants and declared calendar edition; distinguish irregular sampling and missing observations; calendar facade remains companion. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-339 — Common rational arithmetic

Original: | FC-339 `src/statistics/probability/weights.rs` | Common rational arithmetic → provider candidate: FC-008 src/numeric/fractions/rational.rs | 101, 107 | Bind exact export of FC-008 `src/numeric/fractions/rational.rs`; prove Common rational arithmetic semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Reject negative weights and zero total; normalize exactly under explicit policy. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## Reference verification

9604 exact Fraction assertions across 2401 ordered four-element samples from -3 to 3: central/raw moment equivalence, nonnegative variance, translation invariance at 10^50, reversal invariance. No Rust, distribution, regression or sampling implementation tested. Cumulative 84/312 assessed; all open.
