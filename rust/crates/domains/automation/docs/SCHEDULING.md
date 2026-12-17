# Scheduling

**Batch 068 implementation handoff reconciliation.** Use immutable monthly anchor, recurrence timezone and explicit clamp policy; replay occurrence identity is independent of the current effective template revision. See [operation contracts](../../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** automation. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L3134), pinned Git blob 07871b171a670c7d22d0ba754c5c417470094f92. [Reconciled master](../AUTOMATION-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Compute occurrence identity from schedule revision, trusted time convention and approved misfire policy

## Authority and qualified outcomes

Automation owns run, policy-conditioned admission and step orchestration. Effect owners retain authoritative outcomes; no new external or protected action authority. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Automation A1: one synthetic run, original attempt identity, isolated target owner and durable outcome witness. Across an ambiguous local time only declared occurrence policy determines eligible runs Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.
