# LAY-LANDED-ROLE

**Proposed acceptance contract / NotRun.** Area: Catalogue, Inventory and Costing. [Implementation gates](../../BATCH-043-IMPLEMENTATION-GATES.md) · [Baseline checksums](../../BATCH-043-SOURCE-TRACE.md).

**Owning design references:** [CATALOGUE-DESIGN.md](../../../rust/crates/domains/catalogue/CATALOGUE-DESIGN.md) · [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md) · [COSTING-DESIGN.md](../../../rust/crates/domains/costing/COSTING-DESIGN.md). **Pinned source references:** [read.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/read.rs) · [offline_journal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/offline_journal.rs).

## Given and action

Same freight evidence digest appears in two candidate pools.

## Required observable outcome and stop

Require explicit attribution/remaining amount; unsupported second claim does not double count freight.

Verify the observable with appropriately authorized independent owner readback, admission audit, or exact candidate evidence as applicable. Compare scope, generation and admitted legacy semantics to the candidate without republishing historical effects. When an owner result is unresolved, record unknown and preserve the original resolver identity. Do not infer a Pass from formatting, receipt-shaped data, an unexecuted build job, or a simulated run for another profile.
