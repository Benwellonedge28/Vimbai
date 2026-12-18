# ledger-journal-cross-cut-validation

**Proposed acceptance contract / NotRun.** Area: Accounting and Ledger Services. [Implementation gates](../../BATCH-043-IMPLEMENTATION-GATES.md) · [Baseline checksums](../../BATCH-043-SOURCE-TRACE.md).

**Owning design references:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). **Pinned source references:** [state_machine.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs) · [journal_reversal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_reversal.rs).

## Given and action

Compare debit and credit projections with identical amount totals but different qualified cuts across day boundary.

## Required observable outcome and stop

Report incomparable until re-read at common proof/cut; no automatic zero discrepancy.

Verify the observable with appropriately authorized independent owner readback, admission audit, or exact candidate evidence as applicable. Compare scope, generation and admitted legacy semantics to the candidate without republishing historical effects. When an owner result is unresolved, record unknown and preserve the original resolver identity. Do not infer a Pass from formatting, receipt-shaped data, an unexecuted build job, or a simulated run for another profile.
