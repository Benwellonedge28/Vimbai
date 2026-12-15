# Accounting Governance

## Authority and scope
Accounting owns Accounting policy, judgment, exception and adjustment approval semantics. It must not implement competing capabilities owned by identity, security, access control and workflow. These dependency names describe required capabilities, not verified crate paths or new mandatory interfaces. Reuse existing contracts; record missing capabilities as upstream gaps.

## Processing contract
Inputs: authorized scope, versioned accounting facts and evidence references, applicable policy, effective and knowledge times, and a pinned ledger snapshot where relevant. Use common authoritative identifiers and monetary types.

Declare required approval roles as policy references, segregation constraints and evidence; delegate enforcement; retain historical approval references.

Outputs: typed accounting decision or query result, rationale, source versions, evidence references, exceptions and posting intent only where applicable. Ledger Core validates financial effects; the established execution path submits them for atomic durable commitment by the database adapter. Ledger Services supports authoritative retrieval and receipt verification. Accounting does not independently commit.

## Failure and recovery
Reject invalid scope or incompatible versions; distinguish missing evidence, unavailable dependency, policy conflict and retryable failure. Never substitute fabricated values. Reuse runtime recovery and ledger idempotency; retain decision identity and reconcile uncertain commitment before retry. No consumer-specific branching or fixed consumer registry.

## Acceptance
- Unauthorized or conflicting approval rejected.
- Identical pinned inputs reproduce the same semantic result.
- Unknown authorized consumers use the same contract; denied consumers cannot bypass authorization.
- Dependency failure produces an explicit outcome without partial authoritative effects.

## Implementation reconciliation
Map this capability to existing accounting modules before creating source files. Preserve existing features and APIs through compatible migration. Verify upstream ownership and add contract, failure, replay and boundary tests before claiming implementation readiness.

## Batch 105 controlling operational refinement

Bind approval evidence to exact decision digest, scope, policy revision and required segregation constraints. Security and Workflow enforce authority; Accounting defines business requirements. Changed intent requires reevaluation and approval.

Proposed allocation: `policy/judgments.rs; policy/versions.rs`. Reuse declared upstream contracts; unresolved interfaces are blockers, not permission to duplicate.

Acceptance: Changing amount after approval invalidates approval binding. Concurrent policy revision cannot silently replace pinned policy in approved decision.
