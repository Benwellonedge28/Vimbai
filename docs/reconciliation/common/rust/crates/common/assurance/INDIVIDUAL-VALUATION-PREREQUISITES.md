# Batch 161 — Valuation prerequisites

Archive-based assessment; no fresh source. All anchors remain open.

## FC-381 — Common Money

Original: | FC-381 `src/valuation/approaches/cost.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 109 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Cost components retain currency identity and exact signed amounts; no implicit conversion. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-381 — Units

Original: | FC-381 `src/valuation/approaches/cost.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 109 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-172 `src/units/dimensions/algebra.rs`. Validate dimensional compatibility before multiplying replacement quantities by unit costs. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-382 — Financial Mathematics

Original: | FC-382 `src/valuation/approaches/income.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 109 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-310 `src/financial_math/cash_flows/present_value.rs`. Delegate dated cash-flow present value; valuation selects assumptions and method, not a duplicate discount engine. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-383 — Market Data

Original: | FC-383 `src/valuation/approaches/market.rs` | Market Data → provider candidate: FC-369 src/market_data/mod.rs | 109 | Bind exact export of FC-369 `src/market_data/mod.rs`; prove Market Data semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-377 `src/market_data/selection/evidence.rs`. Require comparable observation selection evidence; adjustments and comparability remain valuation responsibilities. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-386 — Common encoding

Original: | FC-386 `src/valuation/history/reproduction.rs` | Common encoding → provider candidate: FC-118 src/encoding/mod.rs | 109 | Bind exact export of FC-118 `src/encoding/mod.rs`; prove Common encoding semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-092 `src/encoding/canonical/decimal.rs`. Decimal encoding is only one constituent; require canonical framing, ordering, text and edition binding for reproducibility. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-387 — Market Data

Original: | FC-387 `src/valuation/inputs/evidence.rs` | Market Data → provider candidate: FC-369 src/market_data/mod.rs | 103, 109 | Bind exact export of FC-369 `src/market_data/mod.rs`; prove Market Data semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-377 `src/market_data/selection/evidence.rs`. Preserve selection evidence and rejected candidates; missing evidence is not zero. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-387 — Currency

Original: | FC-387 `src/valuation/inputs/evidence.rs` | Currency → provider candidate: FC-167 src/currency/mod.rs | 103, 109 | Bind exact export of FC-167 `src/currency/mod.rs`; prove Currency semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-166 `src/currency/identity/registry.rs`. Resolve quotation currency against explicit registry edition; conversion requires separate qualified rate. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-387 — Units

Original: | FC-387 `src/valuation/inputs/evidence.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 103, 109 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-175 `src/units/identity/registry.rs`. Resolve units against registry edition; dimensional and contextual conversion require additional contracts. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-387 — Calendar

Original: | FC-387 `src/valuation/inputs/evidence.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 103, 109 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-076 `src/temporal/instant.rs`. Preserve observation, effective and knowledge instants separately; calendar conventions remain companion prerequisites. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-389 — Standards

Original: | FC-389 `src/valuation/measurement/hierarchy.rs` | Standards → provider candidate: FC-229 src/standards/mod.rs | 109 | Bind exact export of FC-229 `src/standards/mod.rs`; prove Standards semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-230 `src/standards/policy/evidence.rs`. Require qualified policy evidence for hierarchy; do not infer classification from method name. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-391 — Standards

Original: | FC-391 `src/valuation/measurement/recoverable.rs` | Standards → provider candidate: FC-229 src/standards/mod.rs | 109 | Bind exact export of FC-229 `src/standards/mod.rs`; prove Standards semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-230 `src/standards/policy/evidence.rs`. Recoverable amount comparison requires applicable policy and comparable measurement bases; no universal max rule outside qualified context. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-393 — Common identifiers

Original: | FC-393 `src/valuation/methods/registry.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 109 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-053 `src/primitives/identifiers/representation.rs`. Stable method identity independent of display name. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-393 — versions

Original: | FC-393 `src/valuation/methods/registry.rs` | versions → provider candidate: FC-140 src/primitives/versions/mod.rs | 109 | Bind exact export of FC-140 `src/primitives/versions/mod.rs`; prove versions semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-058 `src/primitives/versions/representation.rs`. Immutable method edition; conflicting content under same edition fails. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-393 — Standards

Original: | FC-393 `src/valuation/methods/registry.rs` | Standards → provider candidate: FC-229 src/standards/mod.rs | 109 | Bind exact export of FC-229 `src/standards/mod.rs`; prove Standards semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-230 `src/standards/policy/evidence.rs`. Bind applicability evidence separately from method identity. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-396 — Financial Instruments

Original: | FC-396 `src/valuation/pricing/options.rs` | Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs | 109 | Bind exact export of FC-286 `src/financial_instruments/mod.rs`; prove Financial Instruments semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-291 `src/financial_instruments/terms/derivatives.rs`. Use qualified derivative payoff terms; do not infer exercise or settlement conventions. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-396 — Financial Mathematics

Original: | FC-396 `src/valuation/pricing/options.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 109 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-324 `src/financial_math/time_value/discounting.rs`. Delegate discounting; pricing model assumptions remain explicit. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-396 — Statistics

Original: | FC-396 `src/valuation/pricing/options.rs` | Statistics → provider candidate: FC-337 src/statistics/mod.rs | 109 | Bind exact export of FC-337 `src/statistics/mod.rs`; prove Statistics semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-330 `src/statistics/distributions/continuous.rs`. Require qualified distribution approximation and tail error bounds. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-398 — Common monetary

Original: | FC-398 `src/valuation/results/quantisation.rs` | Common monetary → provider candidate: FC-125 src/monetary/mod.rs | 101, 109 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common monetary semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-034 `src/monetary/conversion/quantized.rs`. Preserve unrounded result and monetary residual. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-398 — rounding

Original: | FC-398 `src/valuation/results/quantisation.rs` | rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | 101, 109 | Bind exact export of FC-134 `src/numeric/rounding/mod.rs`; prove rounding semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-016 `src/numeric/rounding/quantization.rs`. Explicit quantum and rounding policy; no intermediate silent rounding. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-400 — Financial Mathematics

Original: | FC-400 `src/valuation/uncertainty/sensitivity.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 109 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-320 `src/financial_math/sensitivity/derivatives.rs`. Delegate qualified sensitivity calculations; differentiation extension remains conditional. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-400 — Statistics

Original: | FC-400 `src/valuation/uncertainty/sensitivity.rs` | Statistics → provider candidate: FC-337 src/statistics/mod.rs | 109 | Bind exact export of FC-337 `src/statistics/mod.rs`; prove Statistics semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-329 `src/statistics/descriptive/moments.rs`. Statistical moments only when uncertainty model supports them; do not equate sensitivity with probability. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## Reference verification

3528 assertions across 1764 signed two-period cash-flow combinations and four rates (441 amount pairs × four rates). Exact rational discounted sum compared with common-denominator identity and sum expression. Second assertion is definitional, not independent implementation. No Rust, market valuation or accounting conformance tested. Cumulative 122/312 assessed; all open.
