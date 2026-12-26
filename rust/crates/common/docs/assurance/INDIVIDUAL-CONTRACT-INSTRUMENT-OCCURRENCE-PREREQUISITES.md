# Batch 155 — Contracts, instruments and occurrence prerequisites

Archive-based assessment; all anchors remain open. No fresh source retrieval.

## FC-271 — Common cryptography

Original: | FC-271 `src/contracts/evidence/validation.rs` | Common cryptography → provider candidate: FC-115 src/cryptography/mod.rs | 108 | Bind exact export of FC-115 `src/cryptography/mod.rs`; prove Common cryptography semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-089 `src/cryptography/hashing/verification.rs`. Verify digest against supplied canonical evidence; digest match is not proof of legal validity or signer identity. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-273 — Common identifiers

Original: | FC-273 `src/contracts/identity/revisions.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 103, 108 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Separate contract identity from revision identity; require namespace FC-054. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-273 — versions

Original: | FC-273 `src/contracts/identity/revisions.rs` | versions → provider candidate: FC-140 src/primitives/versions/mod.rs | 103, 108 | Bind exact export of FC-140 `src/primitives/versions/mod.rs`; prove versions semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-058 `src/primitives/versions/representation.rs`. Bind immutable revision edition; reject conflicting content under same revision. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-275 — Common Money

Original: | FC-275 `src/contracts/terms/consideration.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 108 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-024 `src/monetary/representation/amount.rs`. Preserve exact consideration amounts; bind currency separately and never aggregate unlike currencies. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-275 — Units

Original: | FC-275 `src/contracts/terms/consideration.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 108 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-175 `src/units/identity/registry.rs`. Resolve unit identity and dimension FC-172 before nonmonetary consideration comparison. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-279 — Calendar

Original: | FC-279 `src/contracts/terms/schedules.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 108 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-188 `src/calendar/intervals/boundaries.rs`. Require explicit interval boundaries, calendar edition and adjustment policy; do not infer settlement dates. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-280 — Classification

Original: | FC-280 `src/financial_instruments/classification/evidence.rs` | Classification → provider candidate: FC-220 src/classification/mod.rs | 108 | Bind exact export of FC-220 `src/classification/mod.rs`; prove Classification semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-221 `src/classification/schemes/identity.rs`. Bind scheme and edition to instrument classification evidence; no automatic accounting classification. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-285 — Common identifiers

Original: | FC-285 `src/financial_instruments/identity/registry.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 108 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Stable instrument identity independent of ticker and issuer display name. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-287 — Contracts

Original: | FC-287 `src/financial_instruments/terms/cash_flows.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | 108 | Bind exact export of FC-274 `src/contracts/mod.rs`; prove Contracts semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-275 `src/contracts/terms/consideration.rs`. Reuse consideration semantics for contractual cash flows; distinguish promised from actual settlement. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-287 — Calendar

Original: | FC-287 `src/financial_instruments/terms/cash_flows.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 108 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-188 `src/calendar/intervals/boundaries.rs`. Validate schedule boundaries and explicit date adjustment policy; preserve original due dates. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-287 — Common Money

Original: | FC-287 `src/financial_instruments/terms/cash_flows.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 108 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-024 `src/monetary/representation/amount.rs`. Exact signed cash flows with explicit currency; no silent netting across currencies. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-301 — Common identifiers

Original: | FC-301 `src/economic_events/identity/occurrence.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 103, 108 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Occurrence identity distinct from contract, posting and delivery identifiers. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-308 — Common temporal

Original: | FC-308 `src/economic_events/temporal/occurrence.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | 104, 108 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove Common temporal semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-076 `src/temporal/instant.rs`. Use qualified exact instant; distinguish occurrence, observation and recording time. Acceptance: exercise valid and invalid inputs, preserve evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## Reference verification

2646 exact Fraction assertions across 441 signed amount pairs and six permutations; currency-separated aggregation invariant passed. Synthetic model only, not settlement or Rust verification. Cumulative 52/312 assessed, all open.
