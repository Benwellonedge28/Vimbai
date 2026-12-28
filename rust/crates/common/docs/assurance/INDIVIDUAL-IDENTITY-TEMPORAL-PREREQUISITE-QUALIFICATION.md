# Batch 152 — Individual identity and temporal prerequisites

Archive-based; no fresh repository retrieval. Ten distinct original anchors assessed, all remain open. Leaf providers are proposals; companion namespace, validation and edition contracts remain required.

## FC-043 — version representation

Original: | FC-043 `src/foundation/semantics.rs` | version representation → provider candidate: FC-058 src/primitives/versions/representation.rs | None | Bind exact export of FC-058 `src/primitives/versions/representation.rs`; prove version representation semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-058 `src/primitives/versions/representation.rs`. Edition identity is immutable; compatibility is not equality. Acceptance: Different editions remain distinct. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-073 — primitives/sequences

Original: | FC-073 `src/accumulation/ordered.rs` | primitives/sequences → provider candidate: FC-138 src/primitives/sequences/mod.rs | None | Bind exact export of FC-138 `src/primitives/sequences/mod.rs`; prove primitives/sequences semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-061 `src/primitives/sequences/representation.rs`. Ordering requires common scope; duplicate sequence positions fail. Acceptance: Cross-scope comparison rejected. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-080 — civil_date

Original: | FC-080 `src/temporal/parsing.rs` | civil_date → provider candidate: FC-075 src/temporal/civil_date.rs | 104 | Bind exact export of FC-075 `src/temporal/civil_date.rs`; prove civil_date semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-075 `src/temporal/civil_date.rs`. Validate Gregorian day/month/leap rules before construction. Acceptance: 1900-02-29 fails; 2000-02-29 succeeds. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-081 — duration

Original: | FC-081 `src/temporal/clocks/contract.rs` | duration → provider candidate: FC-077 src/temporal/duration.rs | 104 | Bind exact export of FC-077 `src/temporal/duration.rs`; prove duration semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-077 `src/temporal/duration.rs`. Clock uncertainty uses nonnegative exact fixed duration; no calendar periods. Acceptance: Negative uncertainty fails. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-151 — primitives/identifiers

Original: | FC-151 `src/ids.rs` | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | None | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove primitives/identifiers semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-053 `src/primitives/identifiers/representation.rs`. Legacy service ID adapter cannot promise distributed uniqueness; preserve namespace. Acceptance: Identical local values in distinct namespaces differ. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-166 — primitives/identifiers

Original: | FC-166 `src/currency/identity/registry.rs` | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 105 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove primitives/identifiers semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-053 `src/primitives/identifiers/representation.rs`. Currency identity is not display code; registry resolves aliases. Acceptance: Code reuse across editions does not merge identity. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-166 — temporal

Original: | FC-166 `src/currency/identity/registry.rs` | temporal → provider candidate: FC-142 src/temporal/mod.rs | 105 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove temporal semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-079 `src/temporal/interval.rs`. Use explicit half-open validity intervals and pinned registry edition. Acceptance: Adjacent intervals do not overlap. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-175 — primitives/identifiers

Original: | FC-175 `src/units/identity/registry.rs` | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 105 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove primitives/identifiers semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-053 `src/primitives/identifiers/representation.rs`. Unit identity distinct from symbol and dimension. Acceptance: Same symbol in different namespaces is ambiguous. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-180 — primitives/identifiers

Original: | FC-180 `src/calendar/business/editions.rs` | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 104 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove primitives/identifiers semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-053 `src/primitives/identifiers/representation.rs`. Calendar edition references stable authority and calendar identity. Acceptance: Same local ID under different authorities differs. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

## FC-180 — temporal

Original: | FC-180 `src/calendar/business/editions.rs` | temporal → provider candidate: FC-142 src/temporal/mod.rs | 104 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove temporal semantics with valid and invalid input; compile consumer with declared features. |

Proposed leaf FC-079 `src/temporal/interval.rs`. Calendar effective interval separate from publication time. Acceptance: Future edition cannot be used before effective date. Reject invalid or ambiguous evidence; propagate resource failure. Verify exact export, companion contracts, consumer compilation and dependency admission before closure.

Reference check: 148800 Gregorian date validity comparisons between Python datetime and calendar, all passed. This is not Rust validation or independent calendar authority certification. Cumulative phase assessments 20/312; all anchors open.
