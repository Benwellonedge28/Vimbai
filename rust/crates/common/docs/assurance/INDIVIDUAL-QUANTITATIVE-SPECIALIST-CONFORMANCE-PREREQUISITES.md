# Batch 168 — Quantitative specialist conformance prerequisites

Archive-based design review. No fresh source or executable Rust tests. All anchors remain open.

## FC-464 — prerequisite 1: Market observations

Original: | FC-464 `specifications/market_data/OBSERVATION-PROVENANCE.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Market provenance and freshness only; no price fabrication

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-464 — prerequisite 2: Market observations

Original: | FC-464 `specifications/market_data/OBSERVATION-PROVENANCE.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-363–377 against normative edition; future knowledge excluded; stale observations rejected; conflicting equal-time quotes remain ambiguous.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-465 — prerequisite 1: Market observations

Original: | FC-465 `test_vectors/market_data/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: future knowledge excluded; stale observations rejected; conflicting equal-time quotes remain ambiguous.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-465 — prerequisite 2: Market observations

Original: | FC-465 `test_vectors/market_data/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-466 — prerequisite 1: Market observations

Original: | FC-466 `tests/market_data/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: future knowledge excluded; stale observations rejected; conflicting equal-time quotes remain ambiguous.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-466 — prerequisite 2: Market observations

Original: | FC-466 `tests/market_data/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-467 — prerequisite 1: Valuation measurement

Original: | FC-467 `specifications/valuation/MEASUREMENT-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Measurement calculation only; no accounting recognition or posting

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-467 — prerequisite 2: Valuation measurement

Original: | FC-467 `specifications/valuation/MEASUREMENT-MODELS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-378–400 against normative edition; missing qualified price fails; zero quantity with valid price yields zero; uncertainty propagated.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-468 — prerequisite 1: Valuation measurement

Original: | FC-468 `test_vectors/valuation/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: missing qualified price fails; zero quantity with valid price yields zero; uncertainty propagated.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-468 — prerequisite 2: Valuation measurement

Original: | FC-468 `test_vectors/valuation/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-469 — prerequisite 1: Valuation measurement

Original: | FC-469 `tests/valuation/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: missing qualified price fails; zero quantity with valid price yields zero; uncertainty propagated.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-469 — prerequisite 2: Valuation measurement

Original: | FC-469 `tests/valuation/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-470 — prerequisite 1: Financial mathematics

Original: | FC-470 `specifications/financial_math/FINANCIAL-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Financial equations and economic conventions; shared numeric solvers

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-470 — prerequisite 2: Financial mathematics

Original: | FC-470 `specifications/financial_math/FINANCIAL-MODELS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-309–324 against normative edition; zero discount rate preserves cash flow; invalid compounding base fails; multiple roots remain explicit.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-471 — prerequisite 1: Financial mathematics

Original: | FC-471 `test_vectors/financial_math/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: zero discount rate preserves cash flow; invalid compounding base fails; multiple roots remain explicit.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-471 — prerequisite 2: Financial mathematics

Original: | FC-471 `test_vectors/financial_math/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-472 — prerequisite 1: Financial mathematics

Original: | FC-472 `tests/financial_math/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: zero discount rate preserves cash flow; invalid compounding base fails; multiple roots remain explicit.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-472 — prerequisite 2: Financial mathematics

Original: | FC-472 `tests/financial_math/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-473 — prerequisite 1: Actuarial contingencies

Original: | FC-473 `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Life contingent models; no insurance policy administration

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-473 — prerequisite 2: Actuarial contingencies

Original: | FC-473 `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-340–362 against normative edition; survival is nonincreasing; probabilities outside unit interval rejected; missing mortality edition fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-474 — prerequisite 1: Actuarial contingencies

Original: | FC-474 `test_vectors/actuarial/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: survival is nonincreasing; probabilities outside unit interval rejected; missing mortality edition fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-474 — prerequisite 2: Actuarial contingencies

Original: | FC-474 `test_vectors/actuarial/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-475 — prerequisite 1: Actuarial contingencies

Original: | FC-475 `tests/actuarial/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: survival is nonincreasing; probabilities outside unit interval rejected; missing mortality edition fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-475 — prerequisite 2: Actuarial contingencies

Original: | FC-475 `tests/actuarial/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-482 — prerequisite 1: Statistical models

Original: | FC-482 `specifications/statistics/STATISTICAL-MODELS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Statistical inference and distributions; no domain policy

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-482 — prerequisite 2: Statistical models

Original: | FC-482 `specifications/statistics/STATISTICAL-MODELS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-325–339 against normative edition; negative variance rejected; insufficient sample fails; tail error bounded by declared tolerance.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-483 — prerequisite 1: Statistical models

Original: | FC-483 `test_vectors/statistics/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: negative variance rejected; insufficient sample fails; tail error bounded by declared tolerance.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-483 — prerequisite 2: Statistical models

Original: | FC-483 `test_vectors/statistics/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-484 — prerequisite 1: Statistical models

Original: | FC-484 `tests/statistics/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: negative variance rejected; insufficient sample fails; tail error bounded by declared tolerance.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-484 — prerequisite 2: Statistical models

Original: | FC-484 `tests/statistics/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

Cumulative 272/312 individually assessed (prior count inherited). No reference calculations executed in this batch.
