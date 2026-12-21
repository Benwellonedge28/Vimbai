# key model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 98. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/CACHE-DESIGN.md#L3167) · Git blob 6464672ac725def6958818cde291a77cab7040d3. [Reconciled master](../../CACHE-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Construct typed key from canonical query/effect role, scope, schema/version, optional semantic dimensions and canonical read cut.

## Existing behavior and boundary

The pinned Cache read path marks hits as touched, removes expired entries and reports expired/missing as a miss. Preserve those existing response and Cache-only effects in the legacy profile; labeled stale reads are an independent target capability, not a fallback. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/src/cache.rs#L92).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Same object ID and query in another Book cannot find first Book's entry; changed version misses.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns cache scope and key design.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 42 source observation at 2187ba166dcc (blob 4f9496aa688ec4f04ed2fda58cb55345372d94da): Dedicated key-model design sits beside the implementation companion.
Proposed protected behavior: Use a framed key with tenant, Book, audience, permissions epoch, source cut, schema and normalized query digest. Do not include raw personal identifiers in metrics.

Observed pinned source `rust/crates/platform/cache/src/cache.rs:101` (`match held.iter().find(`): The current cache lookup compares the stored key to the exact key argument.

Reconciliation rule: Keep original typed dataset identity and edition separate from a display label in proposed key descriptors; equal text does not make editions equivalent.

# Integration

```text
authorized source evidence and policy cut
   ↓
cache scope and key design
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible datasets, rows or editions. Apply explicit work and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Catalogue label Supplies appears in edition 1 and 2; query edition 1 must retain its original row identity, not return 2 solely from equal labels.

Proposed acceptance IDs AR04, AR10, AR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
