# Workflow and financial operation integration

**Design only; NotRun.** Required by [Workflow master §83](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L3225-L3250) and reconciled to the [Accounting–Ledger authority decisions](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/docs/reconciliation/LEDGER-AUTHORITY-RECONCILIATION.md). No new Rust interface or dependency is approved.

Workflow coordinates intent, approvals and durable outcomes over approved ports. Accounting retains recognition and correction semantics; Ledger Services orchestrates the authorized ledger-facing operation; Ledger Core owns posting and exact integrity rules; storage owns the authorized atomic outcome and durable receipt. Security/access and tenancy/Book facts come from their existing owners. Workflow cannot calculate recognized amounts, mutate a posted record, mint ledger receipts or transfer users’ funds.

1. Bind exact intent, authority revision, scope and operation identity. Carry exact monetary representation supplied by its owner; do not recompute it from a workflow UI or projected document.
2. Obtain applicable scoped approval and security decision. An approval document or completed task is evidence to the effect owner, not the effect itself. A correction requires owner review and is a separate authorized immutable operation.
3. Hand the same operation reference to the owning service. Keep validation, submitted or pending, rejected, unknown and committed as distinct observations. Surface committed only from verified durable receipt.
4. Resume/follow-on tasks from the verified result. Notifications, integrations and offline synchronization transport or project scoped evidence; they may not independently mark the original financial effect committed. If receipt is missing, resolve original attempt before retry.

**Acceptance:** completed approval followed by storage failure never shows posted. Replayed submission of an exact operation does not produce a second journal. Changed amount or Book rejects approval reuse. After verified reversal the original remains reviewable and linked. Scope the read and write flows separately; a user who may see a task may not be entitled to see every referenced amount.
