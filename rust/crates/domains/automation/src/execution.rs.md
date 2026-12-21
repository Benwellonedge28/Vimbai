# execution.rs design contract

**Contract:** TRUST7-058 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/execution.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Record queued, dispatched and owner-known outcomes separately with exact original key.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationOutcomeUnknown requires original resolution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-058-A1

Lost acknowledgement does not produce a fresh write. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Separate attempt status and independent owner outcome

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `dddd3ae1fefc37950dd8152ea8e0b837d77ba21b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Automation execution log and effect owner

**Typed input and preconditions:** OccurrenceId, child AttemptId, original owner operation, events and receipt; pinned attempt states start/complete/fail distinct from stub..

**Required result:** Append attempt history without rewriting effect; retry under policy only after known noncommit or idempotent authoritative resolution.

**Failure/no-effect boundary:** Failed attempt label cannot prove downstream absence of effect.

**Acceptance cases (NotRun):**

- B111-25-A: Interrupted call stays Unknown while owner query inaccessible.
- B111-25-B: Proven noncommit hands off approved retry under same semantic owner operation.


## Local cancellation versus dispatch outcome

### Ownership

This file owns the local TaskExecution cancellation transition and caller-supplied completion time.

### Does not own

This file does not own transport cancellation, remote effects or rollback evidence.

### Invariants

Legacy cancel sets Cancelled and completed_at without proving an action was stopped. Preserve the original dispatch identity and unresolved outcome independently of local status.

### Integration

~~~text
task cancellation command
   ↓
TaskExecution cancellation record
   ↓
workflow outcome reconciler
~~~

### Scalability

No semantic limit on task history; reconcile one attempt identity at a time without scanning all task logs.

### Determinism

The same completion timestamp and prior record yield the same local cancellation; outcome resolution uses dispatch evidence, not timestamp order.

### Resource safety

Cancellation must not initiate a second dispatch, release remote resources or erase a known applied result.

### Errors

Expose UnknownOutcome while a sent action has no qualified response; absent reply is not evidence of noncommit.

### Serialization

Retain the existing status and completed_at encoding; record the reconciliation outcome and original attempt reference separately.

### Testing

Proposed; NotRun. WA72-06: Given an action dispatched before cancellation and a lost reply, the local record is Cancelled but the outcome remains unknown. Original-attempt reconciliation must preserve a proved result and issue zero duplicate dispatches.

Provenance: pinned owner source, line 101; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#WA72-06`.


## Candidate 125: future-split facade boundary (NotRun)

This future execution interface catalogue keeps logical run identity, declared plan, historical execution and context observation, separate step/attempt and checkpoint evidence, requested admission and result records distinct. It is a descriptor surface, not authority, an execution mechanism or evidence of owner effect. Existing flat execution.rs remains the sole active implementation root; existing public paths are unchanged until a separately reviewed source change.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1239): attempts/mod.rs, checkpoints/mod.rs, execution.rs, execution_context.rs, execution_failure.rs, execution_identity.rs, execution_instance.rs, execution_plan.rs, execution_request.rs, execution_result.rs, execution_status.rs, runs/mod.rs, steps/mod.rs.

**Proposed file-specific acceptance (NotRun).** A synthetic run R1 refers to declared plan P1, step instance I1, separate attempts A1 and A2 and historical checkpoint C1. A1 has dispatch label without owner receipt, A2 outcome unknown. The facade lists distinct declaration and observation references without inferring run completion, changing the existing root, dispatching work or creating a new attempt.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the execution module surface contract for Automation `execution`. The planned target `src/execution/mod.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 1239.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `attempts/`, `checkpoints/`, `execution.rs`, `execution_context.rs`, `execution_failure.rs`, `execution_identity.rs`, `execution_instance.rs`, `execution_plan.rs`, `execution_request.rs`, `execution_result.rs`, `execution_status.rs`, `runs/`, `steps/`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](execution.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
execution module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [N](../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/automation/src/execution.rs` to the master-planned future façade `rust/crates/domains/automation/src/execution/mod.rs` (master `rust/crates/domains/automation/AUTOMATION-DESIGN.md:1239`). The current flat module remains the single active implementation. Current source SHA-256: `321d6e53334801035d3d040e0fed14b3fe84b15ec57d62fda4758f54e31fa3fa`, predecessor design SHA-256: `9dade6564325acc07f818e5d2c443ffad5624163ef388ed41acb33a55034a57f`. The current owner contract describes: Record queued, dispatched and owner-known outcomes separately with exact original key.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 9 of 9 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `execution.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `TaskExecution` (L9), `starting` (L26), `pending_stub` (L52), `complete` (L77), `fail` (L89), `cancel` (L101), `sort_key` (L108).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
execution flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`execution.rs.md`](execution/execution.rs.md) (SHA-256 `a85ab1c3422298773b2ce39f10768541af75fd4ded2402f53bd79f7efe71d257`).
- [`execution_request.rs.md`](execution/execution_request.rs.md) (SHA-256 `a95cf887a564ff5b1fc1effcbf1d38e8a645f88396ef8dd58b955f57686b1546`).
- [`execution_plan.rs.md`](execution/execution_plan.rs.md) (SHA-256 `aa3fb01a3a98d0919960dc5fa2426849c267c84bf6042cb8aa39d975733a6a18`).
- [`execution_instance.rs.md`](execution/execution_instance.rs.md) (SHA-256 `9e9a30e3c90ad68099df1a359e0303bd6a567ee8fb94f718e32a6724d5b8e089`).
- [`execution_identity.rs.md`](execution/execution_identity.rs.md) (SHA-256 `443328f4b6ef98a40ee78db8afba5671aee1e422d701cd28ada2fd268540f398`).
- [`execution_context.rs.md`](execution/execution_context.rs.md) (SHA-256 `160fd84446597a8dce90118df0e2b98ba3165b83b6598b859b4f38a8a95a0d36`).
- [`execution_status.rs.md`](execution/execution_status.rs.md) (SHA-256 `186bf8ff2eb6c71d17d3f438c07de181a370594472291ed03a1a09379d6023a5`).
- [`execution_result.rs.md`](execution/execution_result.rs.md) (SHA-256 `49417caae075b60a968cf89274c892a66034d333f3606c58271da17d642d0de2`).
- [`execution_failure.rs.md`](execution/execution_failure.rs.md) (SHA-256 `1139c5eb257fa8349f2cb3df86869eea275cc6318d85065746c0176b8f3bf1b1`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4540 (NotRun).** Compare the pinned `TaskExecution` declaration at source line 9 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: No local test function was identified by the source inventory; trace existing consumers and test targets before cutover. No source migration, build, or runtime acceptance was performed.
