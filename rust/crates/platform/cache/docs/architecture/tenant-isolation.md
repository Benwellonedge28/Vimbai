# tenant isolation

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 98. Documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/CACHE-DESIGN.md#L3195) · Git blob 6464672ac725def6958818cde291a77cab7040d3. [Reconciled master](../../CACHE-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Separate key, storage namespace, authorization, eviction budget and measurement dimensions by tenant and Book as appropriate.

## Existing behavior and boundary

The pinned Cache read path marks hits as touched, removes expired entries and reports expired/missing as a miss. Preserve those existing response and Cache-only effects in the legacy profile; labeled stale reads are an independent target capability, not a fallback. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/cache/src/cache.rs#L92).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

A saturated tenant A cannot see or evict tenant B's protected entry except via separately governed shared resource policy.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/cache/src/cache.rs:94](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/src/cache.rs#L94).

Observed source: Pinned Cache read entry point has an explicit BookScope argument; the owner doc names a separate proposed tenancy boundary.

Required boundary: Keep ordinary cache observations scoped to the original Book reference; a cache report is not independent proof of source record existence or qualification in any other Book. Redacted telemetry does not report sibling protected values.

**File-specific proposed acceptance (NotRun):** Synthetic, isolated cache report records key label K in Book A and separate K in Book B. The Book A report retains only its own scoped identity, and missing evidence for A remains a miss or unknown, not a borrowed Book B value.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns cache tenancy boundary.

## Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

## Invariants

Revision 42 source observation at 2187ba166dcc (blob 65e983665c42fe535d959e2202e82ea9da4d1fa3): A tenant-isolation architecture document coexists with Book-scoped cache source.
Proposed protected behavior: Prevent cross-scope hit/miss timing from leaking other keys through exposed telemetry and prohibit sibling Book fallback.

## Integration

```text
authorized source evidence and policy cut
   ↓
cache tenancy boundary
   ↓
authorized scoped readers and projections
```

## Scalability

No semantic limit is imposed on eligible datasets, rows or editions. Apply explicit work and privacy budgets.

## Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

## Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

## Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

## Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

## Testing

Proposed acceptance IDs AR04, AR10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
