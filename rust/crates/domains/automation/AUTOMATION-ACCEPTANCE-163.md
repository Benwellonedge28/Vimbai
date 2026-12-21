# Ownership

This file owns the stable named acceptance cases for planned Automation contracts and compatibility with existing implementations. It does not certify their completion.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Current [scheduler](src/engine.rs) uses caller-owned state; preserve isolation. [Automation step handlers](src/handler.rs) separate inert rule description from the caller-supplied owned action adapter. Do not broaden accepted actions or create a general remote executor. [Run records](src/automations.rs) and dependencies must retain legacy product behavior while the qualified route distinguishes a refused/attempted step from a confirmed independent owner effect.

- `src/automations/mod.rs` (planned; not included yet) overlaps [automations.rs](src/automations.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.
- `src/defaults/mod.rs` (planned; not included yet) overlaps [defaults.rs](src/defaults.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.
- `src/engine/mod.rs` (planned; not included yet) overlaps [engine.rs](src/engine.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.
- `src/execution/mod.rs` (planned; not included yet) overlaps [execution.rs](src/execution.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.
- `src/handler/mod.rs` (planned; not included yet) overlaps [handler.rs](src/handler.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.
- `src/task/mod.rs` (planned; not included yet) overlaps [task.rs](src/task.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Automation qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use inert approved internal business fixtures only. No live effects, money movement, actual communication, arbitrary external calls or offensive testing.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

The test adapter is an inert local sink with a counter. Selection, queued task, application receipt and external delivery are separate observations. A missing result is NotRun or Blocked, never an applied action. All following cases remain proposed, and require scoped assertions at the named owner boundary.

## J

**NotRun.** Create a planned review task from an approved template; it remains disabled until authority and exact revision qualify. Unregistered external executable payload is refused without running.

## K

**NotRun.** Two eligible rules conflict at same rank and no approved tie rule. Return explicit conflict and do not enqueue effect. Replay with permuted observations preserves candidate set.

## L

**NotRun.** A scheduled occurrence is replayed after downtime; produce one qualified pending task. Quiet or revoked scheduling does not create an approved downstream effect.

## M

**NotRun.** A signed-off inert draft has protected data, and recipient grant revokes before dispatch. Block any effect and suppress metadata; R1 approval cannot approve R2.

## N

**NotRun.** An inert fixture reports successful schedule admission, but owner application is not independently evidenced. Show attempted not applied, no financial effect and no automatic retry using a new ID.

## P

**NotRun.** After committing a synthetic local effect, lose the reply. Reconcile original ID, then record outcome without repeating. Stale writer/fence cannot do work after replacement.

## Q

**NotRun.** A legacy run has Complete but no adapter receipt. Preserve its historical label and classify new evidence as unqualified; matching statistics do not make it applied.

## R

**NotRun.** An inert fixture simulates timeout after commit and asserts one scoped effect. Missing Runtime or owner receipt yields Blocked, never a verified production pass.
