# Batch 160 — Market data prerequisites

Archive-based assessment; no fresh source. All anchors remain open.

## FC-366 — Common encoding

Original: | FC-366 `src/market_data/datasets/portability.rs` | Common encoding → provider candidate: FC-118 src/encoding/mod.rs | None | Bind exact export of FC-118 `src/encoding/mod.rs`; prove Common encoding semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-092 `src/encoding/canonical/decimal.rs`. Canonical decimal encoding is one constituent; require edition, framing, ordering and text contracts before portable dataset bytes are qualified. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-366 — digests

Original: | FC-366 `src/market_data/datasets/portability.rs` | digests → provider candidate: FC-113 src/cryptography/digest/mod.rs | None | Bind exact export of FC-113 `src/cryptography/digest/mod.rs`; prove digests semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-089 `src/cryptography/hashing/verification.rs`. Verify digest over exact edition-bound bytes; mismatch fails; matching digest is not source authentication. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-367 — Currency

Original: | FC-367 `src/market_data/exchange_rates/authority.rs` | Currency → provider candidate: FC-167 src/currency/mod.rs | 109 | Bind exact export of FC-167 `src/currency/mod.rs`; prove Currency semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-160 `src/currency/conversion/rates.rs`. Require validated directional positive rate; market observation selection remains Market Data; no assumed unity for missing pairs. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-370 — Common identifiers

Original: | FC-370 `src/market_data/observations/identity.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 103, 109 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-053 `src/primitives/identifiers/representation.rs`. Separate observation, source and revision identities; conflicting content under one revision fails. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-370 — Financial Instruments

Original: | FC-370 `src/market_data/observations/identity.rs` | Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs | 103, 109 | Bind exact export of FC-286 `src/financial_instruments/mod.rs`; prove Financial Instruments semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-285 `src/financial_instruments/identity/registry.rs`. Resolve instrument identity against explicit registry edition; ticker alone is insufficient. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-372 — Common temporal

Original: | FC-372 `src/market_data/observations/time.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | 109 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove Common temporal semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-076 `src/temporal/instant.rs`. Preserve observation and receipt instants independently; reject invalid or missing required timestamps. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-372 — Calendar

Original: | FC-372 `src/market_data/observations/time.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 109 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-188 `src/calendar/intervals/boundaries.rs`. Explicit interval boundaries and market session context; no implicit timezone or holiday assumptions. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-376 — Currency

Original: | FC-376 `src/market_data/quotes/normalisation.rs` | Currency → provider candidate: FC-167 src/currency/mod.rs | 101, 109 | Bind exact export of FC-167 `src/currency/mod.rs`; prove Currency semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-166 `src/currency/identity/registry.rs`. Resolve both quotation currency identities before normalisation; unknown currency fails. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-376 — Units

Original: | FC-376 `src/market_data/quotes/normalisation.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 101, 109 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-170 `src/units/conversion/linear.rs`. Linear conversion only for compatible dimensions; contextual or affine cases require separate qualified providers. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-376 — Common numeric

Original: | FC-376 `src/market_data/quotes/normalisation.rs` | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | 101, 109 | Bind exact export of FC-132 `src/numeric/mod.rs`; prove Common numeric semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Use exact rational scaling and preserve original quotation; nonterminating decimal conversion requires explicit precision and residual. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## Reference verification

1920 synthetic eligibility comparisons: six permutations, eight effective cutoffs, eight knowledge cutoffs, five freshness windows. Inclusive freshness boundary; all eligible claims retained, no precedence inferred. This checks equivalent predicates, not actual Rust selection or authenticity. Cumulative 101/312 assessed; all open.
