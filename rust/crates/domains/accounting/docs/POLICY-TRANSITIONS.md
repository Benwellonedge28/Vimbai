# Policy Transitions

## Authority and scope
Accounting owns Effective-dated framework and policy changes. It must not implement competing capabilities owned by standards, regulatory requirements and workflow. These dependency names describe required capabilities, not verified crate paths or new mandatory interfaces. Reuse existing contracts; record missing capabilities as upstream gaps.

## Processing contract
Inputs: authorized scope, versioned accounting facts and evidence references, applicable policy, effective and knowledge times, and a pinned ledger snapshot where relevant. Use common authoritative identifiers and monetary types.

Classify retrospective or prospective application under applicable rules; retain prior policy and generate adjustment intents.

Outputs: typed accounting decision or query result, rationale, source versions, evidence references, exceptions and posting intent only where applicable. Ledger Core validates financial effects; the established execution path submits them for atomic durable commitment by the database adapter. Ledger Services supports authoritative retrieval and receipt verification. Accounting does not independently commit.

## Failure and recovery
Reject invalid scope or incompatible versions; distinguish missing evidence, unavailable dependency, policy conflict and retryable failure. Never substitute fabricated values. Reuse runtime recovery and ledger idempotency; retain decision identity and reconcile uncertain commitment before retry. No consumer-specific branching or fixed consumer registry.

## Acceptance
- Historical reports reproducible before and after transition.
- Identical pinned inputs reproduce the same semantic result.
- Unknown authorized consumers use the same contract; denied consumers cannot bypass authorization.
- Dependency failure produces an explicit outcome without partial authoritative effects.

## Implementation reconciliation
Map this capability to existing accounting modules before creating source files. Preserve existing features and APIs through compatible migration. Verify upstream ownership and add contract, failure, replay and boundary tests before claiming implementation readiness.

## Controlling reconciliation — batch 104

Bind transition to authoritative framework rule, original and replacement policy versions, effective date and correction lineage.

Acceptance fixture (not executed): Historical as-known report remains reproducible after retrospective restatement.

The consolidated master and authoritative dependency contracts control conflicting earlier wording. Missing upstream interfaces remain explicit gaps.
