# Batch 159 — Actuarial prerequisites

Archive-based assessment; no fresh source. All anchors remain open.

## FC-346 — Financial Mathematics

Original: | FC-346 `src/actuarial/annuities/life_contingent.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 107 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-324 `src/financial_math/time_value/discounting.rs`. Discount each survival-contingent payment at its qualified time; no assumed payment timing. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-348 — Common versions

Original: | FC-348 `src/actuarial/assumptions/editions.rs` | Common versions → provider candidate: FC-140 src/primitives/versions/mod.rs | 107 | Bind exact export of FC-140 `src/primitives/versions/mod.rs`; prove Common versions semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-058 `src/primitives/versions/representation.rs`. Bind immutable assumption edition; preserve historical revisions. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-348 — Calendar

Original: | FC-348 `src/actuarial/assumptions/editions.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 107 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-079 `src/temporal/interval.rs`. Separate effective and knowledge intervals; reject ambiguous selection. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-350 — Contracts

Original: | FC-350 `src/actuarial/cash_flows/contingencies.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | 107 | Bind exact export of FC-274 `src/contracts/mod.rs`; prove Contracts semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-276 `src/contracts/terms/contingencies.rs`. Represent trigger evidence separately from probability; unknown trigger is not false. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-350 — Common Money

Original: | FC-350 `src/actuarial/cash_flows/contingencies.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 107 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Use exact signed Money; separate currencies and preserve residual. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-352 — Statistics

Original: | FC-352 `src/actuarial/experience/assumption_changes.rs` | Statistics → provider candidate: FC-337 src/statistics/mod.rs | 107 | Bind exact export of FC-337 `src/statistics/mod.rs`; prove Statistics semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-329 `src/statistics/descriptive/moments.rs`. Compare qualified experience moments with explicit exposure and sample conventions; no automatic assumption replacement. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-355 — Statistics weights

Original: | FC-355 `src/actuarial/life_tables/validation.rs` | Statistics weights → owner review: Exact interface or artifact binding required | 107 | Approve owner and exact interface for Statistics weights; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-339 `src/statistics/probability/weights.rs`. Validate conditional mortality probabilities individually; do not normalize across ages as mutually exclusive weights. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## Reference verification

4375 exact Fraction assertions across 625 four-period conditional mortality sequences: survival monotonicity, conservation, nonnegative death mass and product identity. No Rust or actuarial table validation tested. Cumulative 91/312 assessed; all open.
