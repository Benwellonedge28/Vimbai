# offline.rs design contract

**Contract:** TRUST10-028 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/worker/tests/offline.rs). Pinned source sampled (14197410d5ef0bfcb1bf8492858cf4eea50b7e88). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Verify disconnected pending intent and stable original identity after reconnection.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WorkerOfflineOutcomeUnknown no auto-replay. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-028-A1

Lost response after possible delivery resolves original operation only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Qualify repeat passes on actual persistent fixture

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `14197410d5ef0bfcb1bf8492858cf4eea50b7e88`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Offline worker qualification owner

**Typed input and preconditions:** Pinned scratch file-backed worker process fixture and recorded runs; exact Book and due identity..

**Required result:** Read persistence independently across separate invocations and preserve isolation between fixtures.

**Failure/no-effect boundary:** No claim about active production or Postgres from file scenario.

**Acceptance cases (NotRun):**

- B111-22-A: First pass runs, second finds same receipt with no second effect.
- B111-22-B: Two Books with equal rule labels retain separate occurrences.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/worker/tests/offline.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/worker/tests/offline.rs). Start at the pinned review anchor **fn scratch**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/worker/tests/offline.rs:103` (`fn the_run_the_worker_recorded_outlives_the_process() {`): The existing worker fixture explicitly checks persistence of a run record after the originating process exits.

Revision 40 source observation at 2187ba166dcc (blob 14197410d5ef0bfcb1bf8492858cf4eea50b7e88): Existing tests assert completed outcomes in an offline workflow.

Proposed protected behavior: Add separate effect-receipt and process restart assertions; inject lost response after persistence using test adapters and preserve original fenced writer identity.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Record run identity, observed process exit and independently observed persistent record readback as separate fixture evidence; memory-only observation cannot qualify restart persistence.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/worker/tests/offline.rs
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

# Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Provide mock run identity recorded before a synthetic process exit and no reopened readback; initial observation retained, reopened verification NotRun.

Proposed acceptance IDs RQ02, RQ04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0606 · rust/apps/worker/tests/offline.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/worker/tests/offline.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/worker/tests/offline.rs.md)

Source Git blob: 14197410d5ef0bfcb1bf8492858cf4eea50b7e88. Companion SHA-256: 9a2e9bcb4450cb10436a1be5314ebf46e5d4fdb0953489d3ea7abfccaff14503.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/worker/Cargo.toml): vimbai_worker. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn scratch, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/worker/tests/offline.rs#L13)
- [fn seeded, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/worker/tests/offline.rs#L21)
- [fn pass, L48](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/worker/tests/offline.rs#L48)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
