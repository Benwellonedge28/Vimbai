# mod.rs design contract

**Contract:** TRUST8-004 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs). Pinned source sampled (180e6a72fff206256feaab6f6d1e8511563c331c). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Qualify candidate restore and expected authority generation at single isolated promotion gate; keep state private before verified accept.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryActivationVersionStale retains existing active state. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-004-A1

Race two same-generation promotions and observe at most one known qualified winner. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Resolve exact backend target and unknown final link

[Review scope](../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `180e6a72fff206256feaab6f6d1e8511563c331c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Activation adapter and store

**Typed input and preconditions:** Typed destination including backend identity, new path/schema, expected checkpoint and current approval; pinned Unix SQLite isolated publish and feature-gated Postgres separate paths..

**Required result:** Require created/committed isolated target and independent matching receipt. Post-publication response loss resolves original identity before any rerun.

**Failure/no-effect boundary:** Wrong backend, unsupported platform or unreadable destination never falls back to alternate target.

**Acceptance cases (NotRun):**

- B110-21-A: SQLite readback mismatch leaves final candidate absent.
- B110-21-B: After possible final link with lost acknowledgment, return Unknown until original exact target and receipt verified.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs:22](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs#L22).

Observed source: Pinned isolated activation source distinguishes unpublished state as a separate type.

Required boundary: Maintain intermediate unpublished versus owner-confirmed activated outcome explicitly; a prepared artifact is not published or writable.

**File-specific proposed acceptance (NotRun):** Toy restore artifact descriptors Prepared versus owner result Unknown retain distinct states, no activation, publication or data modification.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the entry point’s registration and dispatch boundary in [`rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs). Start at the pinned review anchor **fn publish_isolated_sqlite**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own the business, policy or persistence rules delegated to authoritative providers. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Pin selected provider and configuration versions; do not use request arrival as durable ordering.

## Resource safety

Bound startup, cancellation and bounded dispatch; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Preserve the external request/response adapter contract and internal typed boundaries.

## Testing

Check the exercised entry point with both available and unavailable dependencies. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0442 · rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs.md)

Source Git blob: 180e6a72fff206256feaab6f6d1e8511563c331c. Companion SHA-256: 02263b330f8f55acbff706aeacdc1bc3e1b298cb6ef1db9f4e8d63137a3c7fa4.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: entry point. Static source verified; runtime NotRun.

#### Review anchors

- [fn publish_isolated_sqlite, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs#L11)
- [struct Unpublished, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs#L22)
- [fn drop, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs#L24)

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
