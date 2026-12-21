# Ownership

This file owns the proposed Rev120 Maintenance foundation and planning conformance suite at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Maintenance has no Cargo manifest or runtime implementation at this pin.

# Does not own

This file does not own repair procedures, equipment safety/protected commands, asset activation, inventory custody, cost posting, or settlement.

# Invariants

Pinned [Costing source](../costing/src/job_costing.rs) records a job cost entry in `add_cost` before updating the running job summary. Do not interpret entry existence as reconciled summary or posting proof. Preserve current adjacent service behavior.

# Integration

```text
scoped Maintenance candidates and verified owner fixtures
   ↓
Maintenance foundation and planning acceptance
   ↓
Maintenance implementers and verification reviewers
```

# Scalability

No semantic limit is imposed on eligible object or work records. Validate stable pages, bounded processing and observable contention outcomes.

# Determinism

Drive tests using fixed time, context and source editions, and explicit interruption points. Preserve exact units and stable IDs.

# Resource safety

Use isolated fixtures and fake qualified owner ports; do not issue equipment control instructions, move stock, make a payment, or alter production authority.

# Errors

Report NotRun, verified, blocked, unavailable and incorrect distinctly; a passing adjacent test does not cover the proposed Maintenance case.

# Serialization

Record pin, fixture version, backend, typed outcome and relevant evidence identities outside the design archive.

# Testing

## Handoff qualification

S02: counts alone cannot verify slot-to-component identity or equipment readiness.

Pinned owner: `rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## S01

**NotRun.** Two Books contain the same equipment label. Qualified scope A can act only on exact scoped object A; a stale revision conflicts and a retry at the original identity returns original outcome without leaking B.

## S02

**NotRun.** Two configuration baselines have equal slot and component counts but swap verified component IDs. Block qualification until exact installed identity reconciles; do not clear return-to-service.

## S03

**NotRun.** A facility position changes after the work assessment and has the same display label. Retain older links for history, revalidate current eligibility and never reassign physical responsibility on name alone.

## S04

**NotRun.** A formerly approved task is superseded while an older approved plan still references it. Retain and audit the older edition; require explicit applicability and approval before rolling the new task into active work.

## S05

**NotRun.** One provider slot and two overlapping candidate jobs. Confirm at most one qualified reservation. If the linked costing call returns only a cost-entry reference without an updated summary, preserve unknown summary and resolve the original charge without duplicating it.

## S06

**NotRun.** Usage and calendar triggers identify the same planned service. Create one qualifying recurrence. A logged work draft does not reset its meter/calendar anchor; only separately accepted service does.

## S07

**NotRun.** A stale observation exceeds a bound while a forecast indicates an issue. Report stale/unqualified input and advisory forecast; neither alone confirms a defect or authorizes work.

## S08

**NotRun.** Temporary repair recorded and deferral is now expired. Preserve the performed repair, flag restriction/review status and do not return the equipment to service without qualified authority.

## S09

**NotRun.** A Hustle Book has no explicit maintenance profile mapping and another Book has valid profile but no action decision. First reports unresolved binding; second remains unauthorized for protected work. Both preserve separately authorized record views.
