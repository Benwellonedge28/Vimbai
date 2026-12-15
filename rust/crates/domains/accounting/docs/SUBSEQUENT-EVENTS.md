# Subsequent Events

## Authority and scope
Accounting owns Adjusting versus non-adjusting event treatment. It must not implement competing capabilities owned by domain facts, calendar and workflow. These dependency names describe required capabilities, not verified crate paths or new mandatory interfaces. Reuse existing contracts; record missing capabilities as upstream gaps.

## Processing contract
Inputs: authorized scope, versioned accounting facts and evidence references, applicable policy, effective and knowledge times, and a pinned ledger snapshot where relevant. Use common authoritative identifiers and monetary types.

Compare reporting date, evidence of existing conditions and authorization date; produce adjustment or disclosure intent.

Outputs: typed accounting decision or query result, rationale, source versions, evidence references, exceptions and posting intent only where applicable. Ledger Core validates financial effects; the established execution path submits them for atomic durable commitment by the database adapter. Ledger Services supports authoritative retrieval and receipt verification. Accounting does not independently commit.

## Failure and recovery
Reject invalid scope or incompatible versions; distinguish missing evidence, unavailable dependency, policy conflict and retryable failure. Never substitute fabricated values. Reuse runtime recovery and ledger idempotency; retain decision identity and reconcile uncertain commitment before retry. No consumer-specific branching or fixed consumer registry.

## Acceptance
- New post-period condition does not silently alter prior balances.
- Identical pinned inputs reproduce the same semantic result.
- Unknown authorized consumers use the same contract; denied consumers cannot bypass authorization.
- Dependency failure produces an explicit outcome without partial authoritative effects.

## Implementation reconciliation
Map this capability to existing accounting modules before creating source files. Preserve existing features and APIs through compatible migration. Verify upstream ownership and add contract, failure, replay and boundary tests before claiming implementation readiness.

## Controlling reconciliation — batch 104

Pin reporting and authorisation dates; distinguish evidence of existing conditions from new conditions.

Acceptance fixture (not executed): New post-period condition yields disclosure assessment rather than automatic prior-period posting.

The consolidated master and authoritative dependency contracts control conflicting earlier wording. Missing upstream interfaces remain explicit gaps.
