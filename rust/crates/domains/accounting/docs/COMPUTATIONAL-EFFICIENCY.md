# Computational Efficiency

## Authority and scope
Accounting owns Accounting workload decomposition and semantic reuse. It must not implement competing capabilities owned by runtime scheduling, cache, streaming and calculation engines. These dependency names describe required capabilities, not verified crate paths or new mandatory interfaces. Reuse existing contracts; record missing capabilities as upstream gaps.

## Processing contract
Inputs: authorized scope, versioned accounting facts and evidence references, applicable policy, effective and knowledge times, and a pinned ledger snapshot where relevant. Use common authoritative identifiers and monetary types.

Declare independent partitions and resource needs; permit lazy and parallel evaluation only with consistent snapshots; expose explicit resource exhaustion.

Outputs: typed accounting decision or query result, rationale, source versions, evidence references, exceptions and posting intent only where applicable. Ledger Core validates financial effects; the established execution path submits them for atomic durable commitment by the database adapter. Ledger Services supports authoritative retrieval and receipt verification. Accounting does not independently commit.

## Failure and recovery
Reject invalid scope or incompatible versions; distinguish missing evidence, unavailable dependency, policy conflict and retryable failure. Never substitute fabricated values. Reuse runtime recovery and ledger idempotency; retain decision identity and reconcile uncertain commitment before retry. No consumer-specific branching or fixed consumer registry.

## Acceptance
- Parallel and serial results identical; no silent truncation.
- Identical pinned inputs reproduce the same semantic result.
- Unknown authorized consumers use the same contract; denied consumers cannot bypass authorization.
- Dependency failure produces an explicit outcome without partial authoritative effects.

## Implementation reconciliation
Map this capability to existing accounting modules before creating source files. Preserve existing features and APIs through compatible migration. Verify upstream ownership and add contract, failure, replay and boundary tests before claiming implementation readiness.

## Controlling reconciliation — revision 106

Proposed allocation: `engine/measurement_policy.rs; execution/ports.rs` (existing proposed modules; no new infrastructure engine).

Partition only independent semantic work; preserve exact arithmetic and explicit rounding at policy-defined boundaries. Use stable reduction order where required; delegate arithmetic to Common and only admitted unique compositions to Calculations. Cancellation cannot imply rollback of committed work.

Acceptance: Serial and parallel allocation conserve exact total; cancellation after commit resolves original receipt.
