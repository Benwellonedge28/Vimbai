# Batch 104: immutable reports and the period-close boundary

**Design candidate.** Reference [pinned Vimbai source](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d). No new routes, migrations, filings, distribution, runtime verification, or code changes. The [explicit fixture register](BATCH-104-EXPLICIT-FIXTURES.md) is a test handoff, not a results log.

## States and responsibility

| Machine | Owning component | Durable evidence required |
|---|---|---|
| Open(generation) → Closed(generation + 1) | Period authority with ledger/database commit adapter | Scope and period, prior generation, closed watermark, rule revision and scoped operation receipt. |
| Closed → Open(new generation) | Period authority in a new authorized reopen operation | Prior close receipt, reason, authorization, new generation; no deletion of the old close. |
| Requested → Staged → Materialized → Approved → Published | Reporting, with independent Accounting approval when applicable and Documents byte custody | Immutable source cut, definition and method revisions, artifact and approver digest binding, then published revision receipt. |
| Scheduled → Claimed → Terminal | Job authority | Durable registration, occurrence identity with explicit time zone, attempt lease fence, then observed terminal result. |
| Authorized to deliver → Dispatched → Acknowledged | Approved distribution integration, separately authorized | Destination scope, current authorization, exact report revision and independent transport receipt. Internal publication never triggers this transition by itself. |

## Close and render protocol

1. Scope the request to one tenant, Book, fiscal-calendar revision and period identifier; UTC instants, accounting dates and presentation time zones are different fields. Validate current permission plus expected policy and generation. Different procedures for migration and recovery must preserve historical receipts and the same cut semantics.
2. For the first protected profile, close only when the period generation, ledger high-watermark and snapshot evidence are resolved against one transactionally consistent view. The close write and posting admission must use one commit fence: order either a posting before the close and include it in the closed cut, or after the close and reject it. No wall-clock-before test, cached period-positive status or Web request alone substitutes for ordering. Adapters lacking an equivalent fence return UnsupportedBackend on protected scope; they can keep compatibility behavior on explicitly legacy scope.
3. Resolve retries by tenant/Book, operation kind and operation ID. Retain canonical request digest plus decisive receipt. The exact repeat returns the original result with no extra effects; a changed digest yields conflict. After response loss or an uncertain commit, read the same operation, never allocate a substitute identity. Reopen increments generation and preserves prior cut; reporting against it is historical display, not a renewed close.
4. Freeze report manifest: template/method revisions, exact ordered snapshot references, scope, cut, locale, declared rounding, and output profile. A deterministic renderer emits bytes once against that manifest. Save staged artifacts under their final content digest and independently read back actual bytes before exposing an artifact reference. Attempt counters, elapsed time, signer relay and delivery state must not become unsigned substitutes for immutable manifest fields. If a format embeds a generated timestamp, pin it in the manifest beforehand.
5. Bind approval to one scoped manifest digest and exact artifact digest. On publish, recheck active authorization/policy, expected prior pointer, approved digest and readback receipt. Commit immutable published revision, scoped operation result, current pointer and internal publication event once. Publication may succeed after the period was reopened only as a clearly labeled historically closed revision if policy explicitly allows it; the initial production profile instead rejects new publication from stale generation. Already published revisions remain readable subject to current authorization.
6. A correction advances the report revision; original bytes are retained under retention policy and remain distinguishable. Revocation restricts access without silently rewriting history. Consumer-facing report labels are derived from receipts, not legacy status strings. Withholding an artifact on an unresolved decision is not proof that an earlier operation rolled back.

## Failure and rollout rules

Reject stale generations, mismatched digests, cross-scope evidence, unresolved authority and incomplete cuts without new qualified receipts. Treat prepared allocations without an exposed artifact or closed receipt as staging, with reconciler-owned recovery and bounded authorized cleanup. No transport call in the close/publication transaction. Render and publish independently; a successful render does not approve, publish, deliver, file or post. Schedule catch-up/deduplication, if opted in, uses versioned occurrence IDs and must not create a second publication after a lost response. Existing compatibility/API surfaces retain response shapes, including legacy reporting echoes and simulation values; no migration or runtime promotion is inferred.

Implement with safe Rust and per-file contracts. Specified tests should assert durable owner state and exact cut/digest/generation under native concurrency rather than merely comparing responses.

Start with the [six cross-owner acceptance scenarios](BATCH-104-CROSS-OWNER-SCENARIOS.md) when qualifying an adapter. Each uses a different authority/effect boundary or race result and is distinct from the source companion fixtures.

## Pinned boundaries specifically checked

The protected period adapter already uses versioned command encoding, hashes replayed result bytes and makes its evidence family append-only. Preserve those protections. The proposed cut/generation receipt qualifies additional semantics; a V1 result hash alone is neither cut completeness nor an adapter certification. The protected report selection already checks operation/kind and configured budget, with an extra-row probe; preserve those protections as the bounded source-read floor. Reporting domain generation and automation have different behavior: a legacy report request can echo the request with no artifact, while automation persists its own template, schedule and records. A distribution-history label is not independently verified recipient delivery. Legacy IFRS note persistence and index updates are distinct operations at the checked source. Do not invent atomicity for them or remove the existing surfaces.
