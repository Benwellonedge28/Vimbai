# Ratios and statements facade

Pinned source: [rust/crates/calculations/ratios_statements/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/lib.rs). Git blob `f3edc1c6d0a2f3bf43921097db029662ba82cef5`.

**Observed at the pin.** Forbids unsafe_code, exposes 15 modules and typed exports, delegates management/ratio/trial balance JSON. Comments describe consolidation queued despite public module.

**Implementation and preservation contract.** Retain actual exports and parser boundaries, no source or route status from stale comments.

**Acceptance and floor.** Compile existing imports including consolidation; compare wrappers and direct outputs and preserve malformed payload errors.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Separate qualified facade and legacy shims

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f3edc1c6d0a2f3bf43921097db029662ba82cef5`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ratios Statements maintains versioned pure dispatch.

**Typed input and preconditions:** QualificationVersion, OperationId, scoped exact facts and BudgetRevision.

**Required result:** Route to one supported typed method; return method revision and classified result. Leave legacy JSON wire behavior separate.

**Failure/no-effect boundary:** Unknown version before execution; NaN and infinities cannot be used as an exact fact or coerced to null.

**Acceptance cases (NotRun):**

- B103-17-A: Exact decimal 9007199254740993 survives the typed facade.
- B103-17-B: NaN or Infinity compatibility value fails qualification without evaluating an operation.
