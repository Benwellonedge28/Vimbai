# Ratios and statements facade

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Ten files in exact decimals; amounts and ratios are answered as text. Every calculator is used under the name of its file and has an address in the engine. The three files that were second copies are at their living copy, and their pages say where.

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


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/ratios_statements/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ratios_statements/src/lib.rs). Start at the pinned review anchor **mod comparative**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/ratios_statements/src/lib.rs:9` (`pub mod comparative;`): The facade exports comparative calculations separately from consolidation and income-statement helpers.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep result kind and exact request schema per exported module separate; no comparative response is an independently reviewed statement itself.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/ratios_statements/src/lib.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock comparative result and no consolidation result; facade retains both module identifiers and independent outcome availability.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0793 · rust/crates/calculations/ratios_statements/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ratios_statements/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ratios_statements/src/lib.rs.md)

Source Git blob: f3edc1c6d0a2f3bf43921097db029662ba82cef5. Companion SHA-256: f90d57d59102f47b470c67b3009ee7a603be99a739fbce9941ca4e6ce27e59bd.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ratios_statements/Cargo.toml): vimbai_ratios_statements. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod comparative, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ratios_statements/src/lib.rs#L9)
- [mod consolidation, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ratios_statements/src/lib.rs#L10)
- [mod income_statement, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ratios_statements/src/lib.rs#L11)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
