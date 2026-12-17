# Pause manufacturing intake

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-069-MANUFACTURING-JOB-COSTING-HANDOFF.md) · [Source trace](../../BATCH-069-SOURCE-TRACE.md).

**Scope and design owners:** [MANUFACTURING_INTEGRATION.md](../../../rust/apps/api-server/docs/integration/domains/MANUFACTURING_INTEGRATION.md) · [MANUFACTURING_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/operational/MANUFACTURING_DOCUMENTS.md) · [job_costing.rs.md](../../../rust/crates/domains/costing/src/job_costing.rs.md)

**Typed input / prestate:** CapabilityFence, JobRevisions, ReaderScope

**Decision / exact output:** Pause new effects; keep validation and resolution

**Qualification and no-effect condition:** No fallback around fences or deleting WIP

**Legacy compatibility:** Prior histories intact

## Acceptance cases

### B069-job-pause-manufacturing-intake-01: control

Run exact scoped job and evidence cut; verify physical, allocation-equivalent and money outcomes independently.

### B069-job-pause-manufacturing-intake-02: scope

Swap work order, Book, location, product, lot, UOM, quality revision or currency while retaining similar labels. No unsafe join or mutation.

### B069-job-pause-manufacturing-intake-03: weak-proof

Substitute reservation, production observation, inspection draft, standard estimate or projected total for required authority. Keep stages separate.

### B069-job-pause-manufacturing-intake-04: boundary

Exercise zero or missing quantities, one-unit/one-minor-unit mismatch, or incomplete completion basis as applicable. No inferred yield or plug.

### B069-job-pause-manufacturing-intake-05: replay

Replay original operation then change its digest. Verify no duplicate physical movement, cost charge, quality acceptance or posting.

### B069-job-pause-manufacturing-intake-06: interleaving

Reorder issue, labor qualification, output, rework, or approved allocation; verify durable revisions, exact cuts and no double use.

### B069-job-pause-manufacturing-intake-07: interruption

Interrupt before and after possible commit; recover through the same owner and original scoped operation, never a successor ID to guess.

### B069-job-pause-manufacturing-intake-08: legacy

Preserve existing job/projection/detail routes, fields, owner cuts and arithmetic; old completion-like labels do not confer new authority.

### B069-job-pause-manufacturing-intake-09: no-external-effect

Verify no assumption of inventory arrival from cost, no wage payment, supplier action, automatic sale or posted journal.
