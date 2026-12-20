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
