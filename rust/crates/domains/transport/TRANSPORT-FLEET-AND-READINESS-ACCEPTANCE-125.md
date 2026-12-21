# Ownership

This file owns the Transport Rev125 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Transport is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic civilian operator, network and demand fixtures
   ↓
Transport civilian fleet and readiness acceptance suite
   ↓
Transport implementers and owner-port test harness
```

# Scalability

No semantic limit is imposed on valid service or trip history. Exercise multi-page cases with scoped cursor, TTL/expiry and a fixed authorized snapshot.

# Determinism

Pin effective editions, clock, civil timezone and accepted source order; replay duplicates and deliberately reversed client delivery.

# Resource safety

Use safe Rust; inject faults in isolated tests and narrowly scope credentials. Do not use real vehicles, infrastructure or operating credentials.

# Errors

Test authorization, incompatible editions, competing writes and unknown outcomes separately. Read pending original operation before retry.

# Serialization

Keep machine-readable state, source ID, units and effective time in fixtures; check exact replay and retained prior payload compatibility.

# Testing

## Handoff qualification

T125-A: equal display identifiers cannot merge scoped vehicles; losing reassignment cannot overwrite winner or confer readiness.

Pinned owner: `rust/crates/domains/transport/TRANSPORT-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All ten acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Assets uses a legacy disposed status when carrying value reaches salvage in its depreciation path; this does not establish physical vehicle withdrawal or release.

### T125-A

**Fleet allocation and asset identity.** Two tenant-scoped vehicles have the same display identifier but distinct verified IDs. Reassign one under current expected revision and leave prior membership intact; second concurrent reassignment cannot overwrite the winner. A registration, asset link or accounting disposal cannot grant readiness.

### T125-B

**Duty conflict and qualification expiry.** Person A is assigned [08:00,10:00) with qualification expiring 10:00; reject a concurrent [09:00,11:00) claim and [10:00,11:00) without an independent renewal. An unrecorded break cannot improve compliance status; approved time corrections never rewrite payroll.

### T125-C

**Maintenance complete but not released.** Vehicle configuration V2 has a hold and work-complete record. V1 inspection and a V2 work receipt are insufficient to clear it. Independently qualified V2 release with correct restriction link removes only that hold. A separate open restriction keeps operational readiness false.

### T125-D

**Closure and qualified replacement.** Cancel a future leg under authority and record proposed replacement. Keep passenger rebook and shipment reassign pending until separate accepted allocations. Prior carried/delivered facts stay intact; a queued alert does not prove it reached a recipient.

### T125-E

**Scope and delayed readings.** Deduplicate the same device sequence from the same installation epoch; reject different content on the same key. Preserve late approved history without rolling back most recent valid view. Hide precise location from unrelated Book; missing samples yield coverage gap, not zero or normal.

### T125-F

**Consumption versus purchase.** For 100 km accepted distance and 8 L metered consumption, with 10 L purchased, the qualified consumption metric is 8 L/100 km, not 10. Unknown distance gives unknown metric; known zero denominator is NotApplicable. Financial/payment outcome remains independent.

### T125-G

**Toll reconciliation.** Given proved passage, a USD 2 toll and no qualified settlement receipt, report observed usage and charged amount only. A waived charge needs issued exemption for the same occurrence; payment and posting remain separate.

### T125-H

**Denominator and incomplete coverage.** Out of ten eligible trips, eight have final outcomes, five of those completed, and two are unknown. Report five confirmed completed, eight observed, ten eligible; do not treat missing outcomes as failed or report 5/8 as the final population completion rate. Retain exact units and pinned method.

### T125-I

**Accessibility across legs.** Leg A has current accessible vehicle and station evidence; leg B has the vehicle evidence but no qualified destination evidence. Whole journey status is unknown. Historical reassignment preserves older obligation evidence and does not expose assistance details to unrelated staff.

### T125-J

**Confidential administrative context.** Track an authorized civilian priority request and accepted administrative assignment. No public disclosure, medical determination or movement command follows; absent matching handoff record leaves completion unknown. Revoked reader cannot replay protected data.
