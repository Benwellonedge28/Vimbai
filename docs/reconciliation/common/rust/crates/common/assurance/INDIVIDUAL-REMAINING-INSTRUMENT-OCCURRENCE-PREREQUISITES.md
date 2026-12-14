# Batch 156 — Remaining instrument and occurrence prerequisites

Archive-based assessment; no fresh repository retrieval. All anchors remain open.

## FC-288 — Contracts

Original: | FC-288 `src/financial_instruments/terms/collective.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | None | Bind exact export of FC-274 `src/contracts/mod.rs`; prove Contracts semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-278 `src/contracts/terms/rights.rs`. Represent participation rights separately from underlying assets; no inferred ownership of each asset. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-289 — Contracts

Original: | FC-289 `src/financial_instruments/terms/contingent.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | 108 | Bind exact export of FC-274 `src/contracts/mod.rs`; prove Contracts semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-276 `src/contracts/terms/contingencies.rs`. Preserve contingent trigger, evidence and unresolved state; do not infer occurrence. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-289 — Common Money

Original: | FC-289 `src/financial_instruments/terms/contingent.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 108 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Exact signed contingent amounts; currency and settlement remain explicit. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-290 — Contracts

Original: | FC-290 `src/financial_instruments/terms/debt.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | 108 | Bind exact export of FC-274 `src/contracts/mod.rs`; prove Contracts semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-275 `src/contracts/terms/consideration.rs`. Represent principal and interest obligations without implying payment. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-290 — Calendar

Original: | FC-290 `src/financial_instruments/terms/debt.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 108 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-279 `src/contracts/terms/schedules.rs`. Use contractual schedule with explicit calendar and adjustment policy; FC-279 is a Contracts facade over qualified calendar leaves, not a replacement calendar. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-290 — Financial Mathematics

Original: | FC-290 `src/financial_instruments/terms/debt.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 108 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-318 `src/financial_math/schedules/amortisation.rs`. Reuse amortisation calculation; distinguish contractual schedule from effective-interest accounting policy. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-291 — Contracts

Original: | FC-291 `src/financial_instruments/terms/derivatives.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | 101, 108 | Bind exact export of FC-274 `src/contracts/mod.rs`; prove Contracts semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-276 `src/contracts/terms/contingencies.rs`. Represent exercise conditions and contingent settlement terms. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-291 — Common numeric

Original: | FC-291 `src/financial_instruments/terms/derivatives.rs` | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | 101, 108 | Bind exact export of FC-132 `src/numeric/mod.rs`; prove Common numeric semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-004 `src/numeric/decimal/arithmetic.rs`. Use exact checked payoff arithmetic; approximation requires explicit uncertainty. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-292 — Contracts

Original: | FC-292 `src/financial_instruments/terms/equity.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | 108 | Bind exact export of FC-274 `src/contracts/mod.rs`; prove Contracts semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-278 `src/contracts/terms/rights.rs`. Represent voting, distribution and residual rights separately; no inferred market value. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-297 — Common cryptography

Original: | FC-297 `src/economic_events/evidence/provenance.rs` | Common cryptography → provider candidate: FC-115 src/cryptography/mod.rs | 103, 108 | Bind exact export of FC-115 `src/cryptography/mod.rs`; prove Common cryptography semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-089 `src/cryptography/hashing/verification.rs`. Verify content digest under declared algorithm and encoding; no inference of authenticity. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-299 — Units

Original: | FC-299 `src/economic_events/facts/resources.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 108 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-172 `src/units/dimensions/algebra.rs`. Validate dimensional algebra and bind unit identity via FC-175; reject incompatible aggregation. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## FC-305 — Classification

Original: | FC-305 `src/economic_events/taxonomy/kinds.rs` | Classification → provider candidate: FC-220 src/classification/mod.rs | 108 | Bind exact export of FC-220 `src/classification/mod.rs`; prove Classification semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-221 `src/classification/schemes/identity.rs`. Bind occurrence kind to scheme and edition; classification is not accounting recognition. Acceptance: valid and invalid inputs, typed failure, explicit provenance and budget, compile consumer and qualify dependency before admission.

## Reference verification

5043 exact Fraction assertions across 1681 nonnegative spot/strike pairs: intrinsic call-minus-put identity, absolute difference and nonnegativity. This is expiry payoff arithmetic only, not option pricing, settlement or Rust verification. Cumulative 64/312 assessed, all open.
