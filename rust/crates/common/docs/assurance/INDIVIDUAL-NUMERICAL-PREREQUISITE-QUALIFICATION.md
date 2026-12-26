# Batch 151 — Individual numerical prerequisite qualification

Archive-based assessment; no fresh source. All ten anchors remain open for implementation. Proposed leaf binding replaces facade ambiguity, not an admitted graph edge.

## FC-042 — `src/foundation/types.rs`

Original register: | FC-042 `src/foundation/types.rs` | numeric representation → provider candidate: FC-001 src/numeric/decimal/representation.rs | 101 | Bind exact export of FC-001 `src/numeric/decimal/representation.rs`; prove numeric representation semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-001 `src/numeric/decimal/representation.rs`. Opaque Decimal scalar only; marker cannot mint Money or domain identity. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: Equal decimal scales compare equal; unchecked monetary construction rejected. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-069 — `src/accumulation/sum.rs`

Original register: | FC-069 `src/accumulation/sum.rs` | numeric/decimal arithmetic → provider candidate: FC-004 src/numeric/decimal/arithmetic.rs | 101 | Bind exact export of FC-004 `src/numeric/decimal/arithmetic.rs`; prove numeric/decimal arithmetic semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-004 `src/numeric/decimal/arithmetic.rs`. Checked exact addition, compatible units and staged accumulation; no rounding per item. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: Large cancellation retains residual; exhaustion leaves accumulator unchanged. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-077 — `src/temporal/duration.rs`

Original register: | FC-077 `src/temporal/duration.rs` | numeric representation → provider candidate: FC-001 src/numeric/decimal/representation.rs | 101, 104 | Bind exact export of FC-001 `src/numeric/decimal/representation.rs`; prove numeric representation semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-001 `src/numeric/decimal/representation.rs`. Exact decimal duration magnitude with explicit fixed unit; calendar months excluded. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: 0.125 seconds equals 125 milliseconds; month conversion rejected. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-160 — `src/currency/conversion/rates.rs`

Original register: | FC-160 `src/currency/conversion/rates.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | 101, 105 | Bind exact export of FC-130 `src/numeric/fractions/mod.rs`; prove numeric/fractions semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-008 `src/numeric/fractions/rational.rs`. Positive reduced rational directional rate; explicit inversion and provenance. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: 2/3 times 3 equals 2; zero rate rejected. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-161 — `src/currency/conversion/redenomination.rs`

Original register: | FC-161 `src/currency/conversion/redenomination.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | 101, 105 | Bind exact export of FC-130 `src/numeric/fractions/mod.rs`; prove numeric/fractions semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-008 `src/numeric/fractions/rational.rs`. Positive rational transition ratio with pinned legal evidence; no historical rewrite. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: 1000 old units at 1/1000 equals 1 new unit. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-164 — `src/currency/denomination/subdivision.rs`

Original register: | FC-164 `src/currency/denomination/subdivision.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | 101, 105 | Bind exact export of FC-130 `src/numeric/fractions/mod.rs`; prove numeric/fractions semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-008 `src/numeric/fractions/rational.rs`. Positive exact subdivision ratio; consistent graph; no decimal-only assumption. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: 12 minor per major valid; inconsistent cycles rejected. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-168 — `src/units/conversion/affine.rs`

Original register: | FC-168 `src/units/conversion/affine.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | 101, 105 | Bind exact export of FC-130 `src/numeric/fractions/mod.rs`; prove numeric/fractions semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-008 `src/numeric/fractions/rational.rs`. Exact affine transform for absolute quantities only; differences omit offset. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: 0 Celsius maps to 273.15 K; difference 1 maps to 1. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-169 — `src/units/conversion/contextual.rs`

Original register: | FC-169 `src/units/conversion/contextual.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | 101, 105 | Bind exact export of FC-130 `src/numeric/fractions/mod.rs`; prove numeric/fractions semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-008 `src/numeric/fractions/rational.rs`. Exact contextual factor only with valid dimensional evidence; bounded evidence uses enclosure. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: Missing density fails; 3 litres at 2 kg/L equals 6 kg. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-170 — `src/units/conversion/linear.rs`

Original register: | FC-170 `src/units/conversion/linear.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | 101, 105 | Bind exact export of FC-130 `src/numeric/fractions/mod.rs`; prove numeric/fractions semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-008 `src/numeric/fractions/rational.rs`. Exact nonzero scale ratio; compatible dimensions and kind; round only at boundary. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: Metre to centimetre and back exact. Compile exact export, verify visibility, graph and consumer migration before admission.

## FC-186 — `src/calendar/day_count/conventions.rs`

Original register: | FC-186 `src/calendar/day_count/conventions.rs` | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | 101, 104 | Bind exact export of FC-130 `src/numeric/fractions/mod.rs`; prove numeric/fractions semantics with valid and invalid input; compile consumer with declared features. |

Proposed provider: FC-008 `src/numeric/fractions/rational.rs`. Exact year fraction with pinned convention and schedule; no default denominator. Failure: typed invalid input, resource exhaustion or unsupported evidence; no partial authoritative result. Acceptance: ACT/365F one day equals 1/365. Compile exact export, verify visibility, graph and consumer migration before admission.

Reference verification: 2020 rational cases, three assertions each (linear inverse, affine inverse, large cancellation), all passed. No Rust execution; domain evidence validation not tested. All 312 anchors remain open; 10 individually refined here.
