# automations.rs design contract

**Contract:** TRUST7-055 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/automations.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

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
