# main.rs design contract

**Contract:** TRUST9-028 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/src/main.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind explicit source/target and stated mode before invoking migration authorities. Preview has no production write right.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveTargetUnqualified blocks activation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-028-A1

Preview valid fixture and invalid target produce no live writer or route change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Never treat an unsuccessful exit as proof of no writes

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `002205e1f418aba420c87d6516084c3cb336fb60`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** CLI reports observed state; durable move owner resolves a phase.

**Typed input and preconditions:** OperatorDecision, MoveId, plan/execute/rehearse command, EvidenceDestination and verified endpoint identity.

**Required result:** Keep legacy exit and receipt semantics. New protected operator output distinguishes Rehearsal, Staged, Unknown and ReadyForActivation. Emit safe endpoint aliases only and a same-ID lookup for ambiguous outcomes.

**Failure/no-effect boundary:** Pinned optional receipt write happens after data move; if logging fails, do not announce rollback or start a fresh move. Rehearsal must use isolated targets in protected mode.

**Acceptance cases (NotRun):**

- B105-02-A: Move committed but optional text file write fails: verify target remains staged and same-ID recovery supplies receipt.
- B105-02-B: Rehearsal against an active destination is refused before writing, even if legacy switch is present.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/apps/store-move/src/main.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/main.rs). Start at the pinned review anchor **const USAGE**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/store-move/src/main.rs:12` (`const USAGE: &str =`): The utility source declares usage text as a distinct constant from command invocation result.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Record documented usage edition and independently observed invocation outcome separately; presence of an option description does not establish supported migration completion.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/store-move/src/main.rs
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Read mock usage text identifying a utility mode and no invocation logs; record documented capability metadata only and execution NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0595 · rust/apps/store-move/src/main.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/main.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/main.rs.md)

Source Git blob: 002205e1f418aba420c87d6516084c3cb336fb60. Companion SHA-256: c2132b7c90d9b5900a5a8675b6308f6bc31beb6584aff0c6e29c8de7fceff793.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/Cargo.toml): vimbai_store_move. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [const USAGE, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/main.rs#L12)
- [struct Asked, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/main.rs#L32)
- [fn asked, L42](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/main.rs#L42)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
