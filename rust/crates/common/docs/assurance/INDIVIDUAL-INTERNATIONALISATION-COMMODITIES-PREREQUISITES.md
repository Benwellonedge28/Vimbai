# Batch 154 — Internationalisation and commodities prerequisites

Archive-based assessment; all 12 anchors remain open. No fresh source retrieval.

## FC-241 — currency registry

Original: | FC-241 `src/internationalisation/currency/presentation.rs` | currency registry → provider candidate: FC-166 src/currency/identity/registry.rs | 115 | Bind exact export of FC-166 `src/currency/identity/registry.rs`; prove currency registry semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-166 `src/currency/identity/registry.rs`. Resolve currency edition before formatting; unknown code fails, no default two places. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-243 — calendar civil validation

Original: | FC-243 `src/internationalisation/dates/presentation.rs` | calendar civil validation → provider candidate: FC-183 src/calendar/civil/validation.rs | 115 | Bind exact export of FC-183 `src/calendar/civil/validation.rs`; prove calendar civil validation semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-183 `src/calendar/civil/validation.rs`. Validate civil date in selected calendar before rendering; no normalization of invalid dates. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-244 — Common identifiers

Original: | FC-244 `src/internationalisation/locale/identity.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 115 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Locale identity is namespaced; aliases require explicit mapping, not display equality. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-247 — Common numeric rounding

Original: | FC-247 `src/internationalisation/numbers/formatting.rs` | Common numeric rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | 101, 115 | Bind exact export of FC-134 `src/numeric/rounding/mod.rs`; prove Common numeric rounding semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-016 `src/numeric/rounding/quantization.rs`. Quantize only a presentation copy under explicit rounding mode FC-015; retain residual FC-017. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-249 — Common decimal parsing

Original: | FC-249 `src/internationalisation/numbers/parsing.rs` | Common decimal parsing → provider candidate: FC-002 src/numeric/decimal/parsing.rs | 101, 115 | Bind exact export of FC-002 `src/numeric/decimal/parsing.rs`; prove Common decimal parsing semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-002 `src/numeric/decimal/parsing.rs`. Validate locale grammar before exact decimal parsing; ambiguous separators fail. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-254 — Common identifiers

Original: | FC-254 `src/commodities/delivery/reference.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 114 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Delivery reference uses stable namespaced identity, not location label. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-254 — temporal

Original: | FC-254 `src/commodities/delivery/reference.rs` | temporal → provider candidate: FC-142 src/temporal/mod.rs | 114 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove temporal semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-079 `src/temporal/interval.rs`. Delivery validity uses explicit interval and qualified instant FC-076; no inferred timezone. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-256 — Units

Original: | FC-256 `src/commodities/grades/specifications.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 114 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-172 `src/units/dimensions/algebra.rs`. Grade thresholds require compatible dimensions and registry FC-175; reject incompatible units. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-260 — Common identifiers

Original: | FC-260 `src/commodities/identity/registry.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 114 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Commodity identity is distinct from grade and trading symbol; require namespace FC-054. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-264 — Units

Original: | FC-264 `src/commodities/quality/evidence.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 114 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-175 `src/units/identity/registry.rs`. Quality evidence binds validated unit identity and dimension; retain source and method, no fabricated measurement. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-266 — Units

Original: | FC-266 `src/commodities/quantity/basis.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 101, 114 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-169 `src/units/conversion/contextual.rs`. Contextual conversion requires explicit wet/dry basis and evidence; no generic mass conversion assumption. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-266 — Common numeric

Original: | FC-266 `src/commodities/quantity/basis.rs` | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | 101, 114 | Bind exact export of FC-132 `src/numeric/mod.rs`; prove Common numeric semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-008 `src/numeric/fractions/rational.rs`. Use exact rational mass fractions; reject moisture outside [0,1] and inverse at 1. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## Reference verification

20200 exact Fraction assertions across 10,100 synthetic wet-mass and moisture pairs; conservation and inverse passed. This assumes wet-basis moisture, not a certified commodity conversion. No Rust tests. Cumulative 39/312 assessed, all open.
