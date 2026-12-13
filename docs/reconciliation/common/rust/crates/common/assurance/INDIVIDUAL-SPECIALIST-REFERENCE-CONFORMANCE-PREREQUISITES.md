# Batch 166 — Specialist reference-data conformance

Archive-based assessment; no fresh repository source. All anchors remain open. No production imports.

## FC-440 — prerequisite 1

Original: | FC-440 `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Currency owns denomination editions, not monetary posting.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-440 — prerequisite 2

Original: | FC-440 `specifications/currency/IDENTITY-AND-DENOMINATION.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: FC-157–167: bind identity, minor units and directional rates; unknown code must fail.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-441 — prerequisite 1

Original: | FC-441 `test_vectors/currency/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: include redenomination and unknown code cases.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-441 — prerequisite 2

Original: | FC-441 `test_vectors/currency/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: pin catalogue edition and exact vector bytes.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-442 — prerequisite 1

Original: | FC-442 `tests/currency/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: Test distinct currency identities, missing rates and explicit rounding.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-442 — prerequisite 2

Original: | FC-442 `tests/currency/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register currency cases once and preserve failures.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-446 — prerequisite 1

Original: | FC-446 `specifications/units/DIMENSIONAL-ALGEBRA.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Units owns dimensional algebra, not commodity quality or accounting.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-446 — prerequisite 2

Original: | FC-446 `specifications/units/DIMENSIONAL-ALGEBRA.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: FC-168–178: qualify linear versus affine conversions and dimensional compatibility.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-447 — prerequisite 1

Original: | FC-447 `test_vectors/units/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05: exact conversion, incompatible dimensions, affine temperature cases.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-447 — prerequisite 2

Original: | FC-447 `test_vectors/units/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: pin unit definitions and vector bytes.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-448 — prerequisite 1

Original: | FC-448 `tests/units/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: Test inverse linear conversion and reject affine multiplication without explicit semantics.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-448 — prerequisite 2

Original: | FC-448 `tests/units/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register unit cases and retain resource failures.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-452 — prerequisite 1

Original: | FC-452 `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Jurisdiction owns applicability evidence, not tax or legal decisions.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-452 — prerequisite 2

Original: | FC-452 `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: FC-193–207: qualify authority, effective dates and conflicts.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-453 — prerequisite 1

Original: | FC-453 `test_vectors/jurisdiction/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/06: overlapping authority and historical edition fixtures.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-453 — prerequisite 2

Original: | FC-453 `test_vectors/jurisdiction/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: pin source edition and vector bytes.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-454 — prerequisite 1

Original: | FC-454 `tests/jurisdiction/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: Test conflicting applicability and missing authority without defaults.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-454 — prerequisite 2

Original: | FC-454 `tests/jurisdiction/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: retain unresolved and unsupported outcomes.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-455 — prerequisite 1

Original: | FC-455 `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Calendar owns civil conventions, not system clock or posting periods.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-455 — prerequisite 2

Original: | FC-455 `specifications/calendar/TEMPORAL-CONVENTIONS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: FC-179–192: qualify civil validity, day count and boundary conventions.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-456 — prerequisite 1

Original: | FC-456 `test_vectors/calendar/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05: leap centuries, invalid dates and end-exclusive intervals.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-456 — prerequisite 2

Original: | FC-456 `test_vectors/calendar/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: pin calendar edition and vector bytes.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-457 — prerequisite 1

Original: | FC-457 `tests/calendar/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: Test Gregorian leap rules and explicit day-count conventions.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-457 — prerequisite 2

Original: | FC-457 `tests/calendar/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register calendar cases without claiming named-zone coverage.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-458 — prerequisite 1

Original: | FC-458 `specifications/classification/SCHEME-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Classification owns schemes and crosswalks, not accounting policy.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-458 — prerequisite 2

Original: | FC-458 `specifications/classification/SCHEME-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: FC-208–222: qualify scheme identity, hierarchy and ambiguous mappings.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-459 — prerequisite 1

Original: | FC-459 `test_vectors/classification/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/06: cycle, ambiguous crosswalk and historical scheme cases.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-459 — prerequisite 2

Original: | FC-459 `test_vectors/classification/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: pin scheme editions and vector bytes.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-460 — prerequisite 1

Original: | FC-460 `tests/classification/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: Test cycle rejection and preservation of multiple mapping candidates.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## FC-460 — prerequisite 2

Original: | FC-460 `tests/classification/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register classification cases and retain ambiguity evidence.

Acceptance: approved ownership and exact normative edition, executable positive and negative fixtures, retained evidence; no closure by design alone.

## Reference checks

1600 assertions across 800 Gregorian years (1600–2399), explicit leap rule compared with Python calendar and February duration from datetime. Not Rust or other calendar systems. Cumulative 206/312 assessed; all open.
