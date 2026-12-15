# Incremental Accounting

## Authority and scope
Accounting owns Semantic invalidation and incremental evaluation. It must not implement competing capabilities owned by runtime, cache, ledger snapshots and calculations. These dependency names describe required capabilities, not verified crate paths or new mandatory interfaces. Reuse existing contracts; record missing capabilities as upstream gaps.

## Processing contract
Inputs: authorized scope, versioned accounting facts and evidence references, applicable policy, effective and knowledge times, and a pinned ledger snapshot where relevant. Use common authoritative identifiers and monetary types.

Reuse valid results only when fact, policy, calculation and snapshot versions match; recompute affected closure; reconcile with full evaluation.

Outputs: typed accounting decision or query result, rationale, source versions, evidence references, exceptions and posting intent only where applicable. Ledger Core validates financial effects; the established execution path submits them for atomic durable commitment by the database adapter. Ledger Services supports authoritative retrieval and receipt verification. Accounting does not independently commit.

## Failure and recovery
Reject invalid scope or incompatible versions; distinguish missing evidence, unavailable dependency, policy conflict and retryable failure. Never substitute fabricated values. Reuse runtime recovery and ledger idempotency; retain decision identity and reconcile uncertain commitment before retry. No consumer-specific branching or fixed consumer registry.

## Acceptance
- Incremental and full evaluation agree for same inputs.
- Identical pinned inputs reproduce the same semantic result.
- Unknown authorized consumers use the same contract; denied consumers cannot bypass authorization.
- Dependency failure produces an explicit outcome without partial authoritative effects.

## Implementation reconciliation
Map this capability to existing accounting modules before creating source files. Preserve existing features and APIs through compatible migration. Verify upstream ownership and add contract, failure, replay and boundary tests before claiming implementation readiness.

## Controlling reconciliation — revision 106

Proposed allocation: `temporal/continuous.rs; statements/definitions.rs` (existing proposed modules; no new infrastructure engine).

Track semantic dependency versions including fact, policy, evidence, rate, calculation contract and ledger snapshot. Invalidate transitive dependants; publish only coherent revision. Cache infrastructure remains external.

Acceptance: Late correction invalidates dependent statement; incremental result equals full replay for same snapshot.
