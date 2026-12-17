# witness-independent-balance

**Proposed acceptance contract / NotRun.** Area: Database and Data. [Implementation gates](../../BATCH-043-IMPLEMENTATION-GATES.md) · [Baseline checksums](../../BATCH-043-SOURCE-TRACE.md).

**Owning design references:** [DATABASE-DESIGN.md](../../../rust/crates/adapters/database/DATABASE-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md). **Pinned source references:** [journal_admission.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_admission.rs) · [replica_receipt.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/replica_receipt.rs).

## Given and action

Source and migrated target both use same wrong total routine on identical rows

## Required observable outcome and stop

Require independent canonical comparator or exact arithmetic oracle; matching wrong totals not enough.

Verify the observable with appropriately authorized independent owner readback, admission audit, or exact candidate evidence as applicable. Compare scope, generation and admitted legacy semantics to the candidate without republishing historical effects. When an owner result is unresolved, record unknown and preserve the original resolver identity. Do not infer a Pass from formatting, receipt-shaped data, an unexecuted build job, or a simulated run for another profile.
