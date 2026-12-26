Status: proposed local specification (D2 candidate); repository integration and review pending. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: `docs/design/DESIGN.md` and global mandates. No runtime implementation is asserted.

# Typed dependency graph and sequencing

## Data and interfaces
Proposed records: `Node { id: ComponentId, path: RepoPath, revision: Digest, kind: ComponentKind }`; `Edge { consumer: ComponentId, provider: ComponentId, kind: EdgeKind, evidence: EvidenceId, required: bool }`. Edge kinds: compile, build, test, runtime, deployment, trust, data, documentation. Evidence records commit, path, observed declaration and extraction method. Unknown relationships are explicit unresolved findings, never invented edges. Optional and conditional dependencies retain their feature predicates and target conditions.

Proposed interfaces: `validate_graph(graph: &Graph, budget: &Budget) -> Result<ValidationReport, GraphError>`; `plan(graph: &Graph, profile: &Profile, budget: &Budget) -> Result<Plan, GraphError>`. A plan includes ordered groups, unresolved dependencies, cycles, snapshot digest and profile identity. The graph is an engineering artefact, not a runtime scheduler.

## Algorithm
Normalize IDs and deduplicate exact edges while retaining all evidence. Reject dangling endpoints. Select edges applicable to the requested profile; unknown predicates block readiness. Build adjacency with consumer-to-provider direction. Use iterative strongly connected component discovery to avoid recursion depth failure. Condense SCCs into a DAG. For compile/build/design prerequisite edges, emit providers before consumers using a stable ordered ready set. Runtime and trust cycles receive separate failure and security review; do not automatically treat them as compile cycles. A cyclic prerequisite group requires interface extraction or explicit jointly approved contract; no member is independently frozen while unresolved. Complexity O(V+E) for graph traversal plus ordering overhead; storage O(V+E). Budget exhaustion yields an incomplete report, never a successful partial plan.

## Evidence collection
Read workspace manifests, feature declarations, lockfile, source imports, interface schemas, service catalogue, deployment configuration and tests. Distinguish observed declarations from inferred or proposed relationships. Pin all evidence to one commit; invalidate dependent plans when a provider contract digest changes. Do not assume every Cargo manifest is a workspace member.

## Security and recovery
Reject malicious paths and malformed graph inputs; use checked arithmetic and fallible allocation where supported. No execution of repository scripts is needed to parse declarations. Publish validated graph snapshots atomically; checkpoint discovery by commit and cursor. Offline operation is supported; no central service required. Store only engineering metadata. Access controls follow authority registry; failed graph analysis must not affect accounting runtime or other deployments.

## Acceptance
DEP-01 A consumes B emits B first; DEP-02 A/B prerequisite cycle blocks independent freeze; DEP-03 runtime cycle is reported separately; DEP-04 missing provider blocks readiness; DEP-05 conditional edge evaluated per profile; DEP-06 shuffled input produces same plan; DEP-07 budget exhaustion returns incomplete; DEP-08 provider digest change invalidates transitive consumers; DEP-09 interrupted discovery resumes without duplicate edges. Freeze requires actual manifests, source and consumer reconciliation.


## Batch 386 verified declarations and integration dependencies

The [repository graph](batch-386-repository-graph.json) records declared Cargo dependencies by path; the [lock evidence](batch-386-lock-evidence.json) verifies resolved package references. They do not imply target-feature activation. Bind API and local runtime to one verified tenancy and identity context. RBAC and ABAC provide policy evidence above storage. The store accepts only scoped mutation and read contracts approved at the application boundary and may not independently reinterpret membership or posting policy. Keep wire schema consumers and storage receipt projection directional to prevent a policy/back-end dependency cycle. Actual reverse dependencies of the focal lock records are recorded alongside declaration evidence.


## Batch 387 tenancy and runtime dependency order

The source-pinned platform dependency currently points from tenancy to offline sync for its Book and membership view. Both platform packages use the store. Isolate the owner of qualified Book/member reads behind a provider-neutral view before moving either consumer. The protected runtime call order remains verified ingress, qualified tenancy, scoped role and attribute decisions, domain validation and fenced storage. Sync's planner and receipt are separate from ledger posting, with application context connecting them.


## Batch 388 sync ordering and membership transition

Confirm tenant scope using one read view before returning Book data. Deploy a compatible receipt and snapshot protocol before the Flutter client relies on per-entry sequences and durable local application. Bind client recovery to the provider's restored receipt and never use advertised high-water as applied watermark. The detach decision supersedes the unresolved policy annotation at the Batch 387 checkpoint. Provider CI gates require executed real-engine evidence.


## Batch 389 dependency boundary

Sequence encoding is independent. Activation requires shared scope resolution, authenticated envelope/key policy, an indexed receipt transaction and verified Rust/Dart compatibility. Storage-neutral membership evidence must sit below offline sync and tenancy. Deploy a client-compatible receipt and snapshot contract before relying on it for local watermark recovery.


## Batch 390 dependency direction

Place the storage snapshot projection below both tenancy and offline sync. Keep membership selection and authorization out of the storage port. Apply verified legacy intake and schema staging before v2 activation. Finalize replay outcome evidence before registering provider migrations.


## Batch 391 dependency direction

The provider preserves immutable replay effects under the verified Book generation. Scope authorization precedes both receipt and cursor lookup. Route-specific v2 cursor dispatch bypasses legacy pagination only for the qualified operation. Restore continuity checks precede activation.


## Batch 392 admission dependencies

Resolve trusted route scope and action before replay or cursor lookup. Read Book, selected membership and device evidence from one provider-neutral view. Re-evaluate inside the write fence using the established lock order. Restore continuity precedes a new authority generation. The stamp is pure and introduces no dependency cycle.


## Batch 393 authority and progress

Complete the qualified authority writer audit before provider activation. New protected writes share the policy and scope fences with all authority-changing mutations. Use the pure checked revision plan for current validated state. Book feed high-water and device acknowledgement advance independently of authority revisions.


## Batch 394 authority writer prerequisites

Qualified identity and scoped command construction precede provider calls. Actual policy publication and session revocation must meet a defined consistency contract before profile activation. Isolated restore and legacy mutation exclusion precede protected live writes.


## Batch 395 credential prerequisites

Verify the credential profile and durable issuer/session binding before protected replay, cursor and sync writes. Session and policy publishers need the same authoritative transaction domain or a separately approved equivalent. Recovery preserves confirmed revocations and unchanged receipts.


## Batch 396 protected credential dependencies

The identity JOSE profile supplies verified duplicate-free input with preserved numeric token form. The protected engine consumes mapped evidence and the canonical route identity. The qualified gateway forwards the original bearer to that engine. Current provider eligibility remains a prerequisite for canonical receipt access.


## Batch 397 signed credential dependencies

Compile only qualified deployment profile and verification keys. Establish durable session and authentication completion before signing. Protected sync admission depends on live verification-key, session and tenancy evidence. Define live key-fence schema and provider semantics before runtime conformance.


## Batch 398 live authority dependencies

Protected read and write depend on active deployment policy, live verification key, session and scoped tenancy in one definitively ordered operation. Recovery depends on acknowledged revocation and receipt continuity. PostgreSQL release requires an executed real-primary contention and failover suite. SQLite release requires the real adapter and qualified file durability.


## Batch 399 readiness dependencies

The API readiness bundle depends on a scoped qualified writer, signed credential profile, route and restore ancestry from an independently verified acknowledged frontier. Provider replacement requires prior-writer exclusion and immutable receipt continuity. The standalone sync JSON compatibility path remains ineligible.


## Batch 400 publication and cutover dependencies

A signed recovery checkpoint builds on scoped immutable catalog receipts and exact Book replay history. Approval of continuity persistence and per-Book proof encoding precedes writer promotion. Route qualification depends on the currently authoritative writer.


## Batch 401 proof dependencies

Cutover requires complete capture of each Book's retained receipts at the independently authenticated view, plus separately verified authority, entry/outcome, financial continuity and old-writer exclusion. Definitive absence relies on qualified restored writer identity and current authorization.
