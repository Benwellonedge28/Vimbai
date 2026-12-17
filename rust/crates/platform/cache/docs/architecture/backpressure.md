# backpressure

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 98. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/CACHE-DESIGN.md#L3203) · Git blob 6464672ac725def6958818cde291a77cab7040d3. [Reconciled master](../../CACHE-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Reject or defer new loads using per-scope work budget and safe retry semantics; retain qualified unrelated reads.

## Existing behavior and boundary

The pinned Cache read path marks hits as touched, removes expired entries and reports expired/missing as a miss. Preserve those existing response and Cache-only effects in the legacy profile; labeled stale reads are an independent target capability, not a fallback. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/src/cache.rs#L92).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

One slow source fills its allowed queue, not the entire worker budget; no duplicated owner writes.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
