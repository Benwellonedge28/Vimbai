# Distinguish finished quantity from cost

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-069-MANUFACTURING-JOB-COSTING-HANDOFF.md) · [Source trace](../../BATCH-069-SOURCE-TRACE.md).

**Scope and design owners:** [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md) · [MANUFACTURING_INTEGRATION.md](../../../rust/crates/domains/inventory/docs/MANUFACTURING_INTEGRATION.md) · [quality-model.md](../../../rust/crates/domains/inventory/docs/architecture/quality-model.md)

**Typed input / prestate:** FinishedLotId, Qty7, OptionalCostOwnerReceipt

**Decision / exact output:** Seven accepted units and cost pending or separately qualified

**Qualification and no-effect condition:** Missing cost is not zero and does not undo physical acceptance

**Legacy compatibility:** Old quantity view remains readable

## Acceptance cases

### B069-stock-distinguish-finished-quantity-from-cost-01: control

Run exact scoped job and evidence cut; verify physical, allocation-equivalent and money outcomes independently.

### B069-stock-distinguish-finished-quantity-from-cost-02: scope

Swap work order, Book, location, product, lot, UOM, quality revision or currency while retaining similar labels. No unsafe join or mutation.

### B069-stock-distinguish-finished-quantity-from-cost-03: weak-proof

Substitute reservation, production observation, inspection draft, standard estimate or projected total for required authority. Keep stages separate.

### B069-stock-distinguish-finished-quantity-from-cost-04: boundary

Exercise zero or missing quantities, one-unit/one-minor-unit mismatch, or incomplete completion basis as applicable. No inferred yield or plug.

### B069-stock-distinguish-finished-quantity-from-cost-05: replay

Replay original operation then change its digest. Verify no duplicate physical movement, cost charge, quality acceptance or posting.

### B069-stock-distinguish-finished-quantity-from-cost-06: interleaving

Reorder issue, labor qualification, output, rework, or approved allocation; verify durable revisions, exact cuts and no double use.

### B069-stock-distinguish-finished-quantity-from-cost-07: interruption

Interrupt before and after possible commit; recover through the same owner and original scoped operation, never a successor ID to guess.

### B069-stock-distinguish-finished-quantity-from-cost-08: legacy

Preserve existing job/projection/detail routes, fields, owner cuts and arithmetic; old completion-like labels do not confer new authority.

### B069-stock-distinguish-finished-quantity-from-cost-09: no-external-effect

Verify no assumption of inventory arrival from cost, no wage payment, supplier action, automatic sale or posted journal.
