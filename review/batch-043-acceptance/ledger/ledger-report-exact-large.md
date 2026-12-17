# ledger-report-exact-large

**Proposed acceptance contract / NotRun.** Area: Accounting and Ledger Services. [Implementation gates](../../BATCH-043-IMPLEMENTATION-GATES.md) · [Baseline checksums](../../BATCH-043-SOURCE-TRACE.md).

**Owning design references:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). **Pinned source references:** [state_machine.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs) · [journal_reversal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_reversal.rs).

## Given and action

Journal contains admitted USD coefficient for 9007199254740993.0100 and independent conversion precision context.

## Required observable outcome and stop

Old compatible report/writer preserves exact digits and declared scale; profile unable to render them is unavailable, never rounded silently.

Verify the observable with appropriately authorized independent owner readback, admission audit, or exact candidate evidence as applicable. Compare scope, generation and admitted legacy semantics to the candidate without republishing historical effects. When an owner result is unresolved, record unknown and preserve the original resolver identity. Do not infer a Pass from formatting, receipt-shaped data, an unexecuted build job, or a simulated run for another profile.
