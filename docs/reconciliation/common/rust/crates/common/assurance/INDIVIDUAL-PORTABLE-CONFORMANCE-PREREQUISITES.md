# Batch 165 — Portable conformance and reference-data assurance

Archive-based review, no fresh repository source. All original anchors remain open. No production dependency admission.

## FC-410 — prerequisite 1

Original: | FC-410 `conformance/PORTABLE-CONFORMANCE.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: PC-03: foundational and specialist harnesses must register cases exactly once; ownership approval remains required.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-410 — prerequisite 2

Original: | FC-410 `conformance/PORTABLE-CONFORMANCE.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: PC-01–09: map each case to a specific FC invariant and edition; reject missing or unknown cases.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-414 — prerequisite 1

Original: | FC-414 `specifications/MONETARY-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: CO-02/03: Money is the sole amount representation; ledger posting remains external.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-414 — prerequisite 2

Original: | FC-414 `specifications/MONETARY-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: FC-024–041: require exact currency compatibility, explicit quantisation and signed allocation conservation.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-415 — prerequisite 1

Original: | FC-415 `specifications/RESOURCE-AND-FAILURE-MODEL.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Common owns typed resource contracts; Runtime owns execution; no reverse dependency.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-415 — prerequisite 2

Original: | FC-415 `specifications/RESOURCE-AND-FAILURE-MODEL.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Require checked cumulative work and memory accounting, cancellation and failure atomicity at each applicable FC boundary.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-416 — prerequisite 1

Original: | FC-416 `test_vectors/arithmetic/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/02/05: exact rational arithmetic vectors with typed invalid denominator cases.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-416 — prerequisite 2

Original: | FC-416 `test_vectors/arithmetic/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: manifest must pin exact vector bytes, edition and unique case IDs.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-420 — prerequisite 1

Original: | FC-420 `test_vectors/monetary/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: signed amounts, currency mismatch and residual evidence; preserve historical lexical bytes.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-420 — prerequisite 2

Original: | FC-420 `test_vectors/monetary/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: pin monetary vector digest and currency/rounding editions.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-421 — prerequisite 1

Original: | FC-421 `test_vectors/temporal/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: civil-date invalidity, offset precision and historical editions.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-421 — prerequisite 2

Original: | FC-421 `test_vectors/temporal/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: pin calendar and temporal vector editions and digest.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-423 — prerequisite 1

Original: | FC-423 `tests/arithmetic/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-02/05: independent rational oracle and negative arithmetic cases.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## FC-423 — prerequisite 2

Original: | FC-423 `tests/arithmetic/cases.rs` | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-426: register arithmetic cases once; report not-run separately from pass.

Acceptance: owner review, versioned fixtures, executable evidence and explicit failure reporting; no closure from documentation alone.

## Reference checks

6050 Python Fraction assertions across 3025 signed rational pairs: cross-multiplied sum and inverse subtraction. Same rational library; not Rust, fixture manifest execution or independent library validation. Cumulative 176/312 individually assessed; all open.
