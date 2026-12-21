# Ownership

This file owns committed effect for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1658; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1658 specifies src/cancellation/committed_effect.rs.

Required behavior: Preserve effects already committed and independently reconcile unknown effects before claiming all work stopped.

Reconciliation rule: An existing independently confirmed effect record remains part of history even when later cancellation metadata is observed.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
committed effect for Automation
   ↓
authorised runtime and domain-effect consumer
```

# Scalability

No semantic limit is imposed on qualified workflow instances, occurrences or retained receipts. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, workflow cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, definition and step identity, receipt type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical named case `WA72-06` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1581.

File-specific proposed acceptance (NotRun): A1 confirmed effect R1 then receives cancelled status; preserve R1 and later cancellation as distinct observations.

WA72-06 (NotRun): A cancelled workflow already dispatched an action whose reply was lost. Expected: Mark cancellation requested or partial/unknown as warranted. Do not claim rollback; reconcile committed results first.


---



### Revision 72: Committed Effect For Automation

**Planned; NotRun.** `src/cancellation/committed_effect.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1658.

Preserve effects already committed and independently reconcile unknown effects before claiming all work stopped.

Acceptance: WA72-06 (NotRun): A cancelled workflow already dispatched an action whose reply was lost. Expected: Mark cancellation requested or partial/unknown as warranted. Do not claim rollback; reconcile committed results first.


## Reconciled original owner-local alias requirements (NotRun)

Committed-effect metadata records the owner-provided observation on the original operation identity. A later cancel or timeout label does not retract confirmed history or certify an unresolved owner outcome.

Proposed local fixture (NotRun): Two synthetic history records each show Cancelled. Operation O1 has verified owner receipt R1 and O2 has only a missing reply. Preserve R1 and leave O2 unknown without mutation, reversal or retry.

## Ownership

This file owns the committed effect contract for Automation `cancellation`. The planned target `src/cancellation/committed_effect.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1658.

## Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

## Invariants

Pin time zone and occurrence identity. Replays and local clock changes cannot create duplicates. Approved missed-occurrence policy explicitly suppresses or queues known inert task; trigger is not standing effect approval. External carrier events are inert data only. Carry committed effect as an explicit cancellation record within approved scope, keeping planned, acknowledged and independently applied states separate.

## Integration

```text
qualified trigger, clock and scoped approved schedule
   ↓
committed effect
   ↓
bounded task generation
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

## Scalability

No semantic limit is imposed on eligible committed effect work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `OccurrenceDuplicate`, `MisfireUnqualified`, `ThresholdExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `ScheduleId`, `OccurrenceId`, `Scope`, `Zone`, `ClockBasis`, `DefinitionEdition`, `AdmissionRule`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

Apply [L](../../AUTOMATION-ACCEPTANCE-163.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
