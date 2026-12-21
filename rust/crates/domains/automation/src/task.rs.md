# task.rs design contract

**Contract:** TRUST7-061 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/task.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep stable task identity and pinned input revisions through retry; staged task does not authorize effect.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationTaskStale requires updated qualification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-061-A1

Task with approved revision 3 cannot dispatch changed revision 4. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Version occurrence input independently of task editing

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `729e45f57cc0282d15da5825dda2043057551b1f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Automation domain

**Typed input and preconditions:** TaskId, TaskRevision/digest, default/explicit inputs, expected generation; pinned parser and task creation retain caller-request style..

**Required result:** Pin revision on acceptance; updates affect new admissions only and do not rewrite previously staged payloads.

**Failure/no-effect boundary:** Rename/replace cannot overwrite past approved command or grant extra retries.

**Acceptance cases (NotRun):**

- B111-24-A: Edit before claim permits only expected new revision.
- B111-24-B: Edit after claim preserves admitted old revision; future run can use new.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/automation/src/task.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/task.rs). Start at the pinned review anchor **struct TaskDefinition**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/automation/src/task.rs:12` (`struct TaskDefinition {`): Automation source defines a task descriptor distinct from a task request record.

Revision 40 source observation at 2187ba166dcc (blob 729e45f57cc0282d15da5825dda2043057551b1f): TaskDefinition and TaskRequest are separately typed admission records.

Proposed protected behavior: Publish immutable rule revision and explicit method for overflow/catch-up; unknown action schema prevents commitment.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Preserve task definition edition and request identity separately in administrative history; a definition label cannot stand for an actual accepted request or completed outcome.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/domains/automation/src/task.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic task definition D1 and later D2, historical request R cites D1; display D1 reference unchanged and completion unknown.

Proposed acceptance IDs RQ03, RQ05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0953 · rust/crates/domains/automation/src/task.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/task.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/task.rs.md)

Source Git blob: 729e45f57cc0282d15da5825dda2043057551b1f. Companion SHA-256: 90ef01ecaa94e015e52fb3e87809d2877779f9fb58ed0d1384c6d4ee0053a296.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/Cargo.toml): vimbai_automation. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct TaskDefinition, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/task.rs#L12)
- [fn from_request, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/task.rs#L32)
- [struct TaskRequest, L55](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/automation/src/task.rs#L55)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


## Candidate 121: future-split facade boundary (NotRun)

This future facade groups authored task definition, request, type descriptor, parameter and requirements metadata, instance history and legacy compatibility branch. Existing flat task.rs remains sole active root; no actual task is created, assigned or run by importing this documentation.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L667): legacy/mod.rs, task_definition.rs, task_descriptor.rs, task_instance.rs, task_parameters.rs, task_policy.rs, task_request.rs, task_requirements.rs, task_revision.rs, task_type.rs, task_validation.rs.

**Proposed file-specific acceptance (NotRun).** A synthetic task T1 has declared parameter code X absent, task instance I1, and a legacy request Q1 with unresolved mapping. The descriptor catalogue distinguishes definition, instance and legacy request, no task activity or effect.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the task module surface contract for Automation `task`. The future planned target `src/task/mod.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 667.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Expose mapped local interfaces: `legacy/`, `task_definition.rs`, `task_descriptor.rs`, `task_instance.rs`, `task_parameters.rs`, `task_policy.rs`, `task_request.rs`, `task_requirements.rs`, `task_revision.rs`, `task_type.rs`, `task_validation.rs`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](task.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified trigger, clock and scoped approved schedule
   ↓
task module surface
   ↓
bounded task generation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible task module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `OccurrenceDuplicate`, `MisfireUnqualified`, `ThresholdExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ScheduleId`, `OccurrenceId`, `Scope`, `Zone`, `ClockBasis`, `DefinitionEdition`, `AdmissionRule`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [L](../AUTOMATION-ACCEPTANCE-163.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
