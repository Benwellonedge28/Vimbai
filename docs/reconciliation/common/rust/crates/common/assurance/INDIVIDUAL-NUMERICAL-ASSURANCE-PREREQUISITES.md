# Batch 162 — Numerical assurance prerequisites

Archive-based review. All anchors remain open. These are supporting artifact prerequisites, not new production dependencies.

## FC-404 — specifications/RESOURCE-AND-FAILURE-MODEL.md

Original: | FC-404 `benches/allocation.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

RFM-01, RFM-02, RFM-04: measure work, growth and failure atomicity separately; no fixed business limits.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-404 — qualified allocation interfaces

Original: | FC-404 `benches/allocation.rs` | qualified allocation interfaces → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for qualified allocation interfaces; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Owner review: monetary allocation must conserve signed quantum; generic quantity allocation cannot inherit currency semantics. Bind exact exported interface before benchmarking.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-409 — specifications/RESOURCE-AND-FAILURE-MODEL.md

Original: | FC-409 `benches/numerical.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

RFM-01, RFM-02, RFM-03: measure input size, coefficient growth and cancellation; report exhausted runs separately.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-409 — qualified numerical interfaces

Original: | FC-409 `benches/numerical.rs` | qualified numerical interfaces → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for qualified numerical interfaces; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Owner review: benchmark checked arithmetic, interpolation and solver operations separately; record precision and method edition, never treat speed as accuracy.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-413 — Common ownership register

Original: | FC-413 `specifications/EXACT-NUMERIC-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Owner review: numerical representation and precision belong to Common; Money remains authoritative for monetary values. No duplicate algorithms.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-413 — applicable FC contracts

Original: | FC-413 `specifications/EXACT-NUMERIC-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Owner review: bind each normative clause to exact canonical interface and edition before approval; do not treat a specification as executable evidence.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-422 — conformance/PORTABLE-CONFORMANCE.md

Original: | FC-422 `tests/allocation/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

PC-01, PC-02, PC-05: signed allocation vectors, conservation, invalid weights and exhaustion.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-422 — tests/conformance.rs

Original: | FC-422 `tests/allocation/cases.rs` | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

FC-426 harness: register allocation fixtures once; retain vector digest and execution results.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-434 — conformance/PORTABLE-CONFORMANCE.md

Original: | FC-434 `tests/precision/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

PC-01, PC-02, PC-05: exact rational oracle, enclosure containment and invalid precision policy.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## FC-434 — tests/conformance.rs

Original: | FC-434 `tests/precision/cases.rs` | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

FC-426 harness: register precision fixtures once; distinguish exact, bounded and failed outcomes.

Acceptance: approved clause/interface edition, independent vectors, typed failure evidence and target execution; no production import.

## Reference verification

34371 assertions across 11,457 signed rational/quantum combinations. Floor/ceiling enclosure containment, width and exact representability verified. No Rust execution, benchmark timing, solver or allocation test. Cumulative 132/312 assessed; all open.
