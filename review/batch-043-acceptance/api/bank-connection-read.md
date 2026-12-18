# bank-connection-read

**Proposed acceptance contract / NotRun.** Area: API and wire compatibility. [Implementation gates](../../BATCH-043-IMPLEMENTATION-GATES.md) · [Baseline checksums](../../BATCH-043-SOURCE-TRACE.md).

**Owning design references:** [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md). **Pinned source references:** [records.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs) · [accounting_standards.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_standards.rs).

## Given and action

Authorized connection c, compare /bank-feed/connections/{c} and /bank-account-connections/{c}.

## Required observable outcome and stop

Same admitted owner identity where both qualified; retain prior shapes, no fetch or rotation.

Verify the observable with appropriately authorized independent owner readback, admission audit, or exact candidate evidence as applicable. Compare scope, generation and admitted legacy semantics to the candidate without republishing historical effects. When an owner result is unresolved, record unknown and preserve the original resolver identity. Do not infer a Pass from formatting, receipt-shaped data, an unexecuted build job, or a simulated run for another profile.
