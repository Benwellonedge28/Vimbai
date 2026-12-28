# engine.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The success rate is hundredths of all runs, as text with two places, and null before the first run. Seconds of duration stay a plain number | `rust/crates/domains/automation/src/tests.rs` |

**Contract:** TRUST7-057 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/engine.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Capture immutable qualified trigger and exact intent; dispatch only after current admission.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationTriggerAmbiguous leaves no dispatch. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-057-A1

Repeat same trigger with fixed date and ID: one logical effect attempt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Do not turn local rule evaluation into durable dispatch

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0cb80895b7e4709c6449eb48514fb42d12c2fea6`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Automation domain and worker store

**Typed input and preconditions:** RuleVersion, BookScope, exact evaluation snapshot and execution ref; pinned engine holds caller-owned state and separate Book contexts..

**Required result:** Return typed evaluation and qualified requested effects; claim and owner commitment are separate durable operations.

**Failure/no-effect boundary:** Engine success or recreation does not create committed receipt or imply safe replay.

**Acceptance cases (NotRun):**

- B111-23-A: Two independent synthetic Book configurations retain isolated results.
- B111-23-B: After crash, new engine resolves original durable state without minting successor occurrence.


## Schedule occurrence admission versus execution attempts

### Ownership

This file owns exactly one qualified logical occurrence plus append-only execution attempts.

### Does not own

This file does not own performing business effects, granting approvals, or confirming externally scheduled effects.

### Invariants

Legacy trigger creates pending and started rows under separate IDs. Qualified scheduling binds both to one occurrence keyed by schedule edition and intended instant under the approved clock policy. Replaying downtime cannot duplicate the occurrence. Two ambiguous wall-time readings must resolve via the pinned offset/fold policy, never via the worker clock or task name.

### Integration

~~~text
Schedule edition and resolved time occurrence
   ↓
Schedule occurrence admission versus execution attempts
   ↓
Pending task queue and eligible runners
~~~

### Scalability

Resume occurrence scan in bounded windows with deterministic cursor and explicit late handling.

### Determinism

Persist resolved occurrence UTC and scheduled local policy plus original operation; distinguish attempt ids.

### Resource safety

Guard admission with current schedule authority; stale worker ownership cannot change occurrence disposition.

### Errors

OccurrenceTimeUnresolved, AdmissionConflict, ScheduleRevoked.

### Serialization

Schedule/task/occurrence IDs, intended local representation, UTC, zone edition and current attempt refs.

### Testing

**Proposed; NotRun.** Duplicate timer notifications for the same resolved instant create one pending logical occurrence even if restart makes a new attempt. No downstream effect follows merely from admission.


## Candidate 122: future-split facade boundary (NotRun)

The future engine facade groups declared command and configuration profiles, observed event/state/transition/decision and result descriptions, recovery and legacy evidence categories. It does not execute a command, confer authority, create an effect or classify an owner outcome as confirmed. Existing flat engine.rs remains sole active implementation root with unchanged public paths until a separately reviewed future migration.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1207): automation_engine.rs, engine_command.rs, engine_configuration.rs, engine_context.rs, engine_decision.rs, engine_effect.rs, engine_error.rs, engine_event.rs, engine_recovery.rs, engine_result.rs, engine_state.rs, engine_transition.rs, legacy/mod.rs.

**Proposed file-specific acceptance (NotRun).** An inert hypothetical engine record contains declared command C1, proposed transition T1, reported result unknown and absent external owner receipt. The catalogue keeps command, transition, state and result-field descriptors distinct and leaves all owner outcomes unknown; enumeration creates no operation or execution.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the engine module surface contract for Automation `engine`. The planned target `src/engine/mod.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 1207.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `automation_engine.rs`, `engine_command.rs`, `engine_configuration.rs`, `engine_context.rs`, `engine_decision.rs`, `engine_effect.rs`, `engine_error.rs`, `engine_event.rs`, `engine_recovery.rs`, `engine_result.rs`, `engine_state.rs`, `engine_transition.rs`, `legacy/`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](engine.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
engine module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible engine module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

This file owns the documentary mapping of the current flat module `rust/crates/domains/automation/src/engine.rs` to the master-planned future façade `rust/crates/domains/automation/src/engine/mod.rs` (master `rust/crates/domains/automation/AUTOMATION-DESIGN.md:1207`). The current flat module remains the single active implementation. Current source SHA-256: `2ec548d16da4ea0741425947d198b010a1a42f141c4e92685a065142c90c3b00`, predecessor design SHA-256: `587ffa13f3d707c5fd3576d8424410e2edaf94b72ce3102573eb99e1d7879475`. The current owner contract describes: Capture immutable qualified trigger and exact intent; dispatch only after current admission.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 12 of 12 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `engine.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `EngineError` (L16), `status_code` (L27), `message` (L34), `Trigger` (L50), `Metrics` (L56), `to_json` (L67), `Engine` (L81), `new` (L88), `with_defaults` (L93), `tasks` (L101), `list_tasks` (L105), `get_task` (L113), `create_task` (L120), `create_from_value` (L128), `update_task` (L144), `delete_task` (L165), `set_enabled` (L175), `trigger` (L187), `complete_execution` (L224), `fail_execution` (L238), `cancel_execution` (L251), `cancel_execution_at` (L262), `cancel_task` (L274), `running` (L285), `executions_for` (L291), `task_types` (L310), `metrics` (L314).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
engine flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`automation_engine.rs.md`](engine/automation_engine.rs.md) (SHA-256 `3e450096d46c0ca15f5fedde52d6fe7c9b1bc58bd2aa8de975859bea48b60af3`).
- [`engine_context.rs.md`](engine/engine_context.rs.md) (SHA-256 `2fc4ba7ff7597cbf1399007750cfaee4b386ef8d2cd5d666585b00c869012411`).
- [`engine_configuration.rs.md`](engine/engine_configuration.rs.md) (SHA-256 `59fa47aeea4c89dab34ec9152880dad449219da93243782a4083c3ed4142cdf8`).
- [`engine_command.rs.md`](engine/engine_command.rs.md) (SHA-256 `fe4a48f8aa467d6fbb8daa34d8fe953cfac37324bcf6d8407a07a7ab7f7b201a`).
- [`engine_event.rs.md`](engine/engine_event.rs.md) (SHA-256 `22d32c6a3239d6bf7f4d2c34d08c418335b5a1dfd2b699194e279506c01f2990`).
- [`engine_state.rs.md`](engine/engine_state.rs.md) (SHA-256 `a7364d27354ccb03daeef86ef6e8c03d4162c2e4bf02d956ad79661823069a98`).
- [`engine_transition.rs.md`](engine/engine_transition.rs.md) (SHA-256 `1175dca57675f5d1fac08d3da0c14cfed80e805ee33fe6fca62eb9ced906059a`).
- [`engine_decision.rs.md`](engine/engine_decision.rs.md) (SHA-256 `612376b0daa80484a8b798935e0c67fb844e5acadb9f9241b5fcd3ee8f1c1fe7`).
- [`engine_effect.rs.md`](engine/engine_effect.rs.md) (SHA-256 `866e3d8214ac64e26df257e2dc6cab764bef66e188867c9f6d4d2c5799708b33`).
- [`engine_result.rs.md`](engine/engine_result.rs.md) (SHA-256 `8a74f85084f506ce02edde5cadf1ef70db6474f4362821c140756b1499144cd5`).
- [`engine_error.rs.md`](engine/engine_error.rs.md) (SHA-256 `4fcd4a63e95e1ba9dbdde235d5b449b55961596d4e1a665b7deab29acecd185b`).
- [`engine_recovery.rs.md`](engine/engine_recovery.rs.md) (SHA-256 `284caa0e3a67a3992129cae949276bb32c256536cfe82157cf5c61488994b73f`).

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

**Proposed EXT142-FACADE-4531 (NotRun).** Compare the pinned `EngineError` declaration at source line 16 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: No local test function was identified by the source inventory; trace existing consumers and test targets before cutover. No source migration, build, or runtime acceptance was performed.
