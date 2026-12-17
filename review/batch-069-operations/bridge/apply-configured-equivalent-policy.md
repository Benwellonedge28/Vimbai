# Apply configured equivalent policy

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-069-MANUFACTURING-JOB-COSTING-HANDOFF.md) · [Source trace](../../BATCH-069-SOURCE-TRACE.md).

**Scope and design owners:** [PAYROLL-DESIGN.md](../../../rust/crates/domains/payroll/PAYROLL-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Total35, alloc basis 7/2/1, PolicyRev

**Decision / exact output:** USD24.50 finished,7 scrap,3.50 WIP candidate

**Qualification and no-effect condition:** Explicit qualification required; no universal accounting method

**Legacy compatibility:** Preserve all native units

## Acceptance cases

### B069-bridge-apply-configured-equivalent-policy-01: control

Run exact scoped job and evidence cut; verify physical, allocation-equivalent and money outcomes independently.

### B069-bridge-apply-configured-equivalent-policy-02: scope

Swap work order, Book, location, product, lot, UOM, quality revision or currency while retaining similar labels. No unsafe join or mutation.

### B069-bridge-apply-configured-equivalent-policy-03: weak-proof

Substitute reservation, production observation, inspection draft, standard estimate or projected total for required authority. Keep stages separate.

### B069-bridge-apply-configured-equivalent-policy-04: boundary

Exercise zero or missing quantities, one-unit/one-minor-unit mismatch, or incomplete completion basis as applicable. No inferred yield or plug.

### B069-bridge-apply-configured-equivalent-policy-05: replay

Replay original operation then change its digest. Verify no duplicate physical movement, cost charge, quality acceptance or posting.

### B069-bridge-apply-configured-equivalent-policy-06: interleaving

Reorder issue, labor qualification, output, rework, or approved allocation; verify durable revisions, exact cuts and no double use.

### B069-bridge-apply-configured-equivalent-policy-07: interruption

Interrupt before and after possible commit; recover through the same owner and original scoped operation, never a successor ID to guess.

### B069-bridge-apply-configured-equivalent-policy-08: legacy

Preserve existing job/projection/detail routes, fields, owner cuts and arithmetic; old completion-like labels do not confer new authority.

### B069-bridge-apply-configured-equivalent-policy-09: no-external-effect

Verify no assumption of inventory arrival from cost, no wage payment, supplier action, automatic sale or posted journal.
