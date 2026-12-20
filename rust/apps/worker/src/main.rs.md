# main.rs design contract

**Contract:** TRUST10-026 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/worker/src/main.rs). Pinned source sampled (258aa00d1ce58212f8414d29aa687ed253618a17). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Require exact approved environment, provider and shutdown profile before worker admission.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WorkerProfileUnsupported leaves executor unopened. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-026-A1

Synthetic admitted target starts; wrong target cannot open privileged role. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Verify selected store before qualifying a pass

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `258aa00d1ce58212f8414d29aa687ed253618a17`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Worker supervisor and store selection

**Typed input and preconditions:** Backend/provider evidence, time source, interval and one-shot configuration; pinned picks configured store and supports once/periodic passes..

**Required result:** Produce per-pass outcome with actual backend/instance and attempted occurrences, not just process start/exit.

**Failure/no-effect boundary:** No unintended storage fallback or secret-bearing diagnostics.

**Acceptance cases (NotRun):**

- B111-20-A: Authorized dedicated fixture with once mode yields one attempted pass.
- B111-20-B: No supported store produces NotExecuted with no fallback.


## One-shot exit versus qualified tick evidence

### Ownership

This file owns process-level single-pass and periodic execution observation.

### Does not own

This file does not own backend durability, scheduler authority or approving domain effects.

### Invariants

Baseline once mode performs a pass and returns; pass logs failure. Preserve CLI compatibility and distinguish no eligible jobs, completed pass, unresolved work, failed or not attempted pass. A process's clean exit is not an acceptance or application receipt.

### Integration

~~~text
CLI profile, admitted provider and tick result
   ↓
One-shot exit versus qualified tick evidence
   ↓
Supervisor and deployment fixtures
~~~

### Scalability

Bound diagnostic output without removing unresolved work from state.

### Determinism

Pin tick time, mode and provider generation.

### Resource safety

Use redacted diagnostics and refuse unqualified provider without fallback.

### Errors

ProviderNotReady, PassFailed, OutcomesUnresolved.

### Serialization

Mode, provider generation, pass ID and separately qualified outcome counts.

### Testing

**Proposed; NotRun.** Empty successful tick and provider-backed failure remain distinct even if both legacy commands exit normally; missing provider is not ready.
