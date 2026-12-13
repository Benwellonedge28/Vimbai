# Batch 167 — Specialist semantic conformance prerequisites

Archive-based design review. No fresh source or executable Rust tests. All anchors remain open.

## FC-443 — prerequisite 1: Instrument payoff

Original: | FC-443 `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Instrument terms and payoff only; no execution or valuation policy

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-443 — prerequisite 2: Instrument payoff

Original: | FC-443 `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-283–296 against normative edition; long/short sign symmetry; unsupported payoff fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-444 — prerequisite 1: Instrument payoff

Original: | FC-444 `test_vectors/financial_instruments/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: long/short sign symmetry; unsupported payoff fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-444 — prerequisite 2: Instrument payoff

Original: | FC-444 `test_vectors/financial_instruments/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-445 — prerequisite 1: Instrument payoff

Original: | FC-445 `tests/financial_instruments/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: long/short sign symmetry; unsupported payoff fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-445 — prerequisite 2: Instrument payoff

Original: | FC-445 `tests/financial_instruments/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-449 — prerequisite 1: Commodity reference

Original: | FC-449 `specifications/commodities/REFERENCE-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Commodity grade and contextual measurement; no inventory ownership

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-449 — prerequisite 2: Commodity reference

Original: | FC-449 `specifications/commodities/REFERENCE-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-253–267 against normative edition; missing moisture basis fails; exact dry mass conservation.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-450 — prerequisite 1: Commodity reference

Original: | FC-450 `test_vectors/commodities/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: missing moisture basis fails; exact dry mass conservation.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-450 — prerequisite 2: Commodity reference

Original: | FC-450 `test_vectors/commodities/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-451 — prerequisite 1: Commodity reference

Original: | FC-451 `tests/commodities/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: missing moisture basis fails; exact dry mass conservation.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-451 — prerequisite 2: Commodity reference

Original: | FC-451 `tests/commodities/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-461 — prerequisite 1: Standards edition

Original: | FC-461 `specifications/standards/EDITION-AND-ADOPTION.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Edition and adoption evidence; no compliance verdict

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-461 — prerequisite 2: Standards edition

Original: | FC-461 `specifications/standards/EDITION-AND-ADOPTION.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-223–237 against normative edition; overlapping adoption remains ambiguous; unknown edition fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-462 — prerequisite 1: Standards edition

Original: | FC-462 `test_vectors/standards/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: overlapping adoption remains ambiguous; unknown edition fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-462 — prerequisite 2: Standards edition

Original: | FC-462 `test_vectors/standards/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-463 — prerequisite 1: Standards edition

Original: | FC-463 `tests/standards/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: overlapping adoption remains ambiguous; unknown edition fails.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-463 — prerequisite 2: Standards edition

Original: | FC-463 `tests/standards/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-476 — prerequisite 1: Economic occurrence

Original: | FC-476 `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Occurrence identity and effective time; no ledger posting

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-476 — prerequisite 2: Economic occurrence

Original: | FC-476 `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-297–308 against normative edition; duplicate occurrence identity distinguished from correction; missing evidence unresolved.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-477 — prerequisite 1: Economic occurrence

Original: | FC-477 `test_vectors/economic_events/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: duplicate occurrence identity distinguished from correction; missing evidence unresolved.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-477 — prerequisite 2: Economic occurrence

Original: | FC-477 `test_vectors/economic_events/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-478 — prerequisite 1: Economic occurrence

Original: | FC-478 `tests/economic_events/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: duplicate occurrence identity distinguished from correction; missing evidence unresolved.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-478 — prerequisite 2: Economic occurrence

Original: | FC-478 `tests/economic_events/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-479 — prerequisite 1: Contract terms

Original: | FC-479 `specifications/contracts/TERM-SEMANTICS.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Shared term representation; no enforcement or legal verdict

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-479 — prerequisite 2: Contract terms

Original: | FC-479 `specifications/contracts/TERM-SEMANTICS.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-268–282 against normative edition; ambiguous terms retained; invalid interval rejected.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-480 — prerequisite 1: Contract terms

Original: | FC-480 `test_vectors/contracts/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: ambiguous terms retained; invalid interval rejected.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-480 — prerequisite 2: Contract terms

Original: | FC-480 `test_vectors/contracts/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-481 — prerequisite 1: Contract terms

Original: | FC-481 `tests/contracts/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: ambiguous terms retained; invalid interval rejected.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-481 — prerequisite 2: Contract terms

Original: | FC-481 `tests/contracts/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-485 — prerequisite 1: Internationalisation

Original: | FC-485 `specifications/internationalisation/PRESENTATION.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Presentation only; no change to canonical monetary value

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-485 — prerequisite 2: Internationalisation

Original: | FC-485 `specifications/internationalisation/PRESENTATION.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Decision: Qualify FC-238–252 against normative edition; locale round trip preserves exact value; ambiguous separators rejected.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-486 — prerequisite 1: Internationalisation

Original: | FC-486 `test_vectors/internationalisation/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-01/05/06: locale round trip preserves exact value; ambiguous separators rejected.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-486 — prerequisite 2: Internationalisation

Original: | FC-486 `test_vectors/internationalisation/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-419: bind immutable vector bytes, edition and unique case identity.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-487 — prerequisite 1: Internationalisation

Original: | FC-487 `tests/internationalisation/contracts.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Decision: PC-05: execute positive and negative cases: locale round trip preserves exact value; ambiguous separators rejected.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

## FC-487 — prerequisite 2: Internationalisation

Original: | FC-487 `tests/internationalisation/contracts.rs` | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

Decision: FC-438: register cases once, preserve unsupported, failed and not-run outcomes; enforce caller resource budgets.

Acceptance: owner approval, exact edition, independent expected outcomes, executable Rust evidence; no production dependency or closure from this design.

Cumulative 242/312 individually assessed (prior count inherited). No reference calculations executed in this batch.
