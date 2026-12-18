# MIGRATION-02

**Proposed acceptance contract / NotRun.** Area: Release engineering and Gateway. [Implementation gates](../../BATCH-043-IMPLEMENTATION-GATES.md) · [Baseline checksums](../../BATCH-043-SOURCE-TRACE.md).

**Owning design references:** [WORKFLOWS-DESIGN.md](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md) · [GO-GATEWAY-DESIGN.md](../../../gateway/go/GO-GATEWAY-DESIGN.md). **Pinned source references:** [cd-production.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml) · [cd-rollback.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-rollback.yml).

## Given and action

SourceInventory=S4; MigrationRevision=M8; ExpectedTargetRevision=20; source/destination counts equal but identity differs

## Required observable outcome and stop

Stop on identity mismatch; do not certify completeness

Verify the observable with appropriately authorized independent owner readback, admission audit, or exact candidate evidence as applicable. Compare scope, generation and admitted legacy semantics to the candidate without republishing historical effects. When an owner result is unresolved, record unknown and preserve the original resolver identity. Do not infer a Pass from formatting, receipt-shaped data, an unexecuted build job, or a simulated run for another profile.
