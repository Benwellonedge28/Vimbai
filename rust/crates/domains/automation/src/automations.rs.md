# automations.rs design contract

**Contract:** TRUST7-055 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/automations.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## As built, 2026-12-26

| Rule | Where tested |
|---|---|
| Switching a monthly rule on again moves it to the latest month due. The months its owner had it off are not made up | `apps/worker/tests/month_end.rs`, `months_a_rule_was_switched_off_are_not_made_up` |
| Any other rule keeps its due instant when switched on or off | `a_rule_runs_only_while_it_is_switched_on` |

The worker makes up months it missed itself; see `apps/worker/src/lib.rs.md`.

## Owned behavior

Bind Book, action owner and revision; activation distinct from proposal.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationApprovalStale prevents activation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-055-A1

Edit approved action and verify no publication under old approval. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Automation execution receipts across interrupted runs

### Ownership

This file owns durable exact rule-run and per-step attempt reporting.

### Does not own

This file does not own sending funds or granting authority; owning downstream business effects.

### Invariants

Legacy execute_automation walks steps before creating a run status; completed is compatibility, not sufficient receipt coverage. Qualified run persists scoped intent and rule revision before dispatch, records results per declared step, and treats missing result after a restart as unknown until queried from owner. Skipped and unexecuted steps cannot count as applied.

### Integration

~~~text
Authorized rule edition and inert owner results
   ↓
Automation execution receipts across interrupted runs
   ↓
Run history and exception queue
~~~

### Scalability

Page stable step sets and resume only from verified outcome frontier.

### Determinism

Use one original run key and stable step action IDs across retry; version changed rules separately.

### Resource safety

Revalidate current authority before resume, avoid reissuing unknown outcomes and never auto-send external effects from test fixtures.

### Errors

IntentConflict, RuleRevisionChanged, StepOutcomeUnknown.

### Serialization

Rule/run/step and attempt IDs, typed state, scope and versioned owner receipts.

### Testing

**Proposed; NotRun.** Step A application commits before status write and response is lost. Resume checks original A, preserves one effect, leaves B pending, and avoids declaring complete from legacy count.


## Candidate 121: future-split facade boundary (NotRun)

This planned facade enumerates definition and revision records, requested/historical activation/deactivation observations and a separately scoped legacy compatibility branch. None of those observations authorizes execution, and the existing flat automations.rs and its current public imports remain the sole active root until a separately reviewed change.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L623): automation.rs, automation_activation.rs, automation_deactivation.rs, automation_definition.rs, automation_history.rs, automation_metadata.rs, automation_owner.rs, automation_policy.rs, automation_query.rs, automation_request.rs, automation_revision.rs, automation_scope.rs, automation_status.rs, legacy/mod.rs.

**Proposed file-specific acceptance (NotRun).** An inert fixture has automation A1 definition revision 1 and a later requested activation at revision 2. The declared definition, recorded status, activation-request and legacy mapping descriptors remain distinct; no activation is performed and no owner result inferred.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the automations module surface contract for Automation `automations`. The future planned target `src/automations/mod.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 623.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose mapped local interfaces: `automation.rs`, `automation_activation.rs`, `automation_deactivation.rs`, `automation_definition.rs`, `automation_history.rs`, `automation_metadata.rs`, `automation_owner.rs`, `automation_policy.rs`, `automation_query.rs`, `automation_request.rs`, `automation_revision.rs`, `automation_scope.rs`, `automation_status.rs`, `legacy/`. Importing a module is inert and gives no execution authority. Keep the [existing flat module](automations.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
automations module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible automations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [J](../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/automation/src/automations.rs` to the master-planned future façade `rust/crates/domains/automation/src/automations/mod.rs` (master `rust/crates/domains/automation/AUTOMATION-DESIGN.md:623`). The current flat module remains the single active implementation. Current source SHA-256: `8ba5db75428ebe841833b602368bd16fe8462190c2c523b5c309e2bf44eabf14`, predecessor design SHA-256: `7e852ebccbd9d5868787d4df58fb6fb85cb4b2a17adc1d9978597d4913989968`. The current owner contract describes: Bind Book, action owner and revision; activation distinct from proposal.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 13 of 13 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `automations.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `RULE` (L35), `EXECUTION` (L37), `TRIGGERS` (L40), `create_automation_rule` (L63), `automations` (L102), `automation` (L117), `delete_automation` (L126), `toggle_automation` (L136), `RunOutcome` (L151), `walk_steps` (L162), `execute_automation` (L224), `executions` (L263), `execution` (L280).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
automations flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`automation.rs.md`](automations/automation.rs.md) (SHA-256 `ccf65fa879dd5856e25bbf3d296f44c948a77b778ed878f39eea0c71ced64c76`).
- [`automation_definition.rs.md`](automations/automation_definition.rs.md) (SHA-256 `b0a8db531f4a9705c5831e91ccdb21821350519325b1865847de43f3a91860f6`).
- [`automation_request.rs.md`](automations/automation_request.rs.md) (SHA-256 `7aef51b2bfae50976330623e486dad475ffa0f70d56291d9d663321a2e638545`).
- [`automation_metadata.rs.md`](automations/automation_metadata.rs.md) (SHA-256 `95a2bbdb1e1fadf7fb253d36cfdea9e28eb2d1dec3fe714d209f3edfbd6e23a3`).
- [`automation_owner.rs.md`](automations/automation_owner.rs.md) (SHA-256 `c54e0aa8e3d72cf7dbe503018dd6f9daf8f968b5725ddd03b29c8fc228048af6`).
- [`automation_scope.rs.md`](automations/automation_scope.rs.md) (SHA-256 `eb82a22724398b26c8b0bc9c98a645d77272978b635341708e9250fc8f6bac60`).
- [`automation_policy.rs.md`](automations/automation_policy.rs.md) (SHA-256 `fc7ed42589521974e507b74d19c8f61ed52223467e60be6e5fa7c26e50d1096f`).
- [`automation_revision.rs.md`](automations/automation_revision.rs.md) (SHA-256 `1109b01160d6d017d2a400637e05261d4527871640af84609a3124da9733ea0a`).
- [`automation_status.rs.md`](automations/automation_status.rs.md) (SHA-256 `222f5fd36cf07848ea706ce3a4878702cd20f67ba9b74df5d7b76813df3f4f89`).
- [`automation_activation.rs.md`](automations/automation_activation.rs.md) (SHA-256 `8c76206fac50f78066273ce1d41ab05eb4867e1131de3bdac0b91fadb420c47b`).
- [`automation_deactivation.rs.md`](automations/automation_deactivation.rs.md) (SHA-256 `3e81d2eb4e3414329fd685639e17dc20fd5a721d162e3df5dbc4b5ebb126fca9`).
- [`automation_query.rs.md`](automations/automation_query.rs.md) (SHA-256 `39bf17a1094a155574e980a19c1625f48567b5bee00bfb8b83f238acb667fb92`).
- [`automation_history.rs.md`](automations/automation_history.rs.md) (SHA-256 `df07a56f9c83eea29b63735262c0acb4454135bd4d6ade1f6c142c82bece3b2f`).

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

**Proposed EXT142-FACADE-4455 (NotRun).** Compare the pinned `RULE` declaration at source line 35 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_run_walks_its_steps_until_a_dependency_is_missing`, `a_step_reaches_the_hands_it_is_given_and_carries_a_reference`, `a_step_the_hands_refuse_stops_the_run_and_keeps_the_sentence`, `a_rule_runs_only_while_it_is_switched_on`, `deleting_is_safe_to_repeat_and_answers_what_it_found` No source migration, build, or runtime acceptance was performed.
