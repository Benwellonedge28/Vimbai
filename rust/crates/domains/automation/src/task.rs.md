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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/automation/src/task.rs` to the master-planned future façade `rust/crates/domains/automation/src/task/mod.rs` (master `rust/crates/domains/automation/AUTOMATION-DESIGN.md:667`). The current flat module remains the single active implementation. Current source SHA-256: `6aa6b0cec13bac45dc3a4d97103f6e235200584bcc07b670b1d83f4aea19a584`, predecessor design SHA-256: `618a4777ebd7ba49cba842f5f082f22da93acb564f70b93b0ee41c9b3a3c23b9`. The current owner contract describes: Keep stable task identity and pinned input revisions through retry; staged task does not authorize effect.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 10 of 10 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `task.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `TaskDefinition` (L12), `from_request` (L32), `TaskRequest` (L55), `from_value` (L86).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
task flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`task_definition.rs.md`](task/task_definition.rs.md) (SHA-256 `b053a592b7bc6b31e9f685373a9d3b3e345792290fac81a2812e85dab2528941`).
- [`task_request.rs.md`](task/task_request.rs.md) (SHA-256 `e13fa520a6c98349b7b00e79ed19013325bbb4e367ac76f744359cba52aad184`).
- [`task_type.rs.md`](task/task_type.rs.md) (SHA-256 `f33ac313aba2f4f9ca14ee90337420c01f2a2ab1c47f6008b45bf4a6f35edbab`).
- [`task_descriptor.rs.md`](task/task_descriptor.rs.md) (SHA-256 `d718b2809d916b96fcd10898ba38a5898e1c79e36e5bf59a6dc7df0d17d90e54`).
- [`task_instance.rs.md`](task/task_instance.rs.md) (SHA-256 `1d27508d4b9533e129d5ef1638c35a40d2cd6ebab1baa856c50ad2564319d0ad`).
- [`task_parameters.rs.md`](task/task_parameters.rs.md) (SHA-256 `9f7a441c0f262328bf45e1e04bb5f2223ce046fbd0a04e34ddf703043878ac23`).
- [`task_requirements.rs.md`](task/task_requirements.rs.md) (SHA-256 `28d0b1d0d1a68738295815cd8d76e92b4dcfc6b0c7e271e22088a5840ceff528`).
- [`task_policy.rs.md`](task/task_policy.rs.md) (SHA-256 `05a574c60ac9753affb356e8b7f421b8f3240d55bfef6411cb9775c9bfcaecc5`).
- [`task_revision.rs.md`](task/task_revision.rs.md) (SHA-256 `dc3a86554b564b4bd77e0338ea0eae64732728eafed6abaa33efed766bfcb14b`).
- [`task_validation.rs.md`](task/task_validation.rs.md) (SHA-256 `9fc74d0ff42ea58ececb8663576b1e4b1806e9e97cfd74a1d782c5ab164be53c`).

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

**Proposed EXT142-FACADE-4602 (NotRun).** Compare the pinned `TaskDefinition` declaration at source line 12 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: No local test function was identified by the source inventory; trace existing consumers and test targets before cutover. No source migration, build, or runtime acceptance was performed.
