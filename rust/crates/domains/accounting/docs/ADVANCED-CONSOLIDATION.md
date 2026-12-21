# Advanced Consolidation

## Authority and scope
Accounting owns Group accounting, control, equity method and eliminations. It must not implement competing capabilities owned by ownership facts, currency, calculations and ledger services. These dependency names describe required capabilities, not verified crate paths or new mandatory interfaces. Reuse existing contracts; record missing capabilities as upstream gaps.

## Processing contract
Inputs: authorized scope, versioned accounting facts and evidence references, applicable policy, effective and knowledge times, and a pinned ledger snapshot where relevant. Use common authoritative identifiers and monetary types.

Pin group perimeter and dates; align policies and currencies; account for acquisitions, disposals, NCI, structured entities, unrealized profits and loss of control; reconcile adjustments.

Outputs: typed accounting decision or query result, rationale, source versions, evidence references, exceptions and posting intent only where applicable. Ledger Core validates financial effects; the established execution path submits them for atomic durable commitment by the database adapter. Ledger Services supports authoritative retrieval and receipt verification. Accounting does not independently commit.

## Failure and recovery
Reject invalid scope or incompatible versions; distinguish missing evidence, unavailable dependency, policy conflict and retryable failure. Never substitute fabricated values. Reuse runtime recovery and ledger idempotency; retain decision identity and reconcile uncertain commitment before retry. No consumer-specific branching or fixed consumer registry.

## Acceptance
- Internal balances eliminated once; ownership changes reproduce historically.
- Identical pinned inputs reproduce the same semantic result.
- Unknown authorized consumers use the same contract; denied consumers cannot bypass authorization.
- Dependency failure produces an explicit outcome without partial authoritative effects.

## Implementation reconciliation
Map this capability to existing accounting modules before creating source files. Preserve existing features and APIs through compatible migration. Verify upstream ownership and add contract, failure, replay and boundary tests before claiming implementation readiness.

## Controlling reconciliation — batch 104

Pin control perimeter, effective dates, currency and snapshot; eliminate reciprocal effects once in group scope, not source Books.

Acceptance fixture (not executed): Reciprocal 100-unit internal balance eliminates once; independent Books unchanged.

The consolidated master and authoritative dependency contracts control conflicting earlier wording. Missing upstream interfaces remain explicit gaps.


## Implementation upgrade

Consolidation adjustments must carry exact member evidence and policy editions; matched arithmetic does not qualify a different underlying scope.

## Proposed acceptance (NotRun)

Two entities each have USD100 matching totals but one underlying member record was replaced by another account identity. Reject consolidated parity, preserve existing edition and both member ledgers.
