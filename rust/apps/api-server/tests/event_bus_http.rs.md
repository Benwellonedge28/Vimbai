# event_bus_http.rs design contract

**Contract:** TRUST9-009 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/event_bus_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify owner-authorized durable event identity and separately scoped cursor; rejected transaction produces no committed event.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EventHttpCommitEvidenceMissing cannot qualify delivery as effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-009-A1

Interrupt after app commit before event and replay same id; one logical event. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Retain compatibility fan-out while testing exact persisted effects

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `bdb989053e53fc0040ab724ee270ac57c81cd893`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API event qualification suite

**Typed input and preconditions:** Pinned routes and synthetic publish, eligible subscription and attempt log fixtures; candidate scope and stored evidence references..

**Required result:** Require independent event/attempt readbacks and verify intended observer vs effect status in separate tests.

**Failure/no-effect boundary:** HTTP 2xx or work in fake transport does not certify broker or consumer deployment.

**Acceptance cases (NotRun):**

- B111-07-A: Fixture proves store succeeds while delivery mock is unavailable and attempts stay independently visible.
- B111-07-B: Synthetic other Book read cannot observe first Book's attempt evidence.


---

## Candidate 110: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`rust/apps/api-server/tests/event_bus_http.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/event_bus_http.rs). Start at the pinned review anchor **fn router**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/api-server/tests/event_bus_http.rs:202` (`the_bus_answers_at_the_addresses_the_service_published`): The baseline checks event bus address contracts.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: Route presence alone does not certify accepted event delivery or consumer effect.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/tests/event_bus_http.rs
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

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): A published test route accepts an inert event descriptor, recipient effect absent; assert route available but effect unknown.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0496 · rust/apps/api-server/tests/event_bus_http.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/event_bus_http.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/event_bus_http.rs.md)

Source Git blob: bdb989053e53fc0040ab724ee270ac57c81cd893. Companion SHA-256: b3e2ce1196e2e2590413a4bb91b4a8e919ff02cdeddd148ccdc757de9b7fc3be.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [fn router, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/event_bus_http.rs#L11)
- [fn call, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/event_bus_http.rs#L15)
- [fn an_event_is_published_heard_and_audited, L41](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/tests/event_bus_http.rs#L41)

Local test declarations located: 2; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
