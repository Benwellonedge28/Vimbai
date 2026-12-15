# Accounting Interoperability

## Authority and scope
Accounting owns Consumer-neutral versioned accounting contracts and capability negotiation. It must not implement competing capabilities owned by integrations, bindings, transport and offline sync. These dependency names describe required capabilities, not verified crate paths or new mandatory interfaces. Reuse existing contracts; record missing capabilities as upstream gaps.

## Processing contract
Inputs: authorized scope, versioned accounting facts and evidence references, applicable policy, effective and knowledge times, and a pinned ledger snapshot where relevant. Use common authoritative identifiers and monetary types.

Define facts, commands, queries, results and errors independent of transport; support embedded, remote, batch, stream and offline adapters outside accounting.

Outputs: typed accounting decision or query result, rationale, source versions, evidence references, exceptions and posting intent only where applicable. Ledger Core validates financial effects; the established execution path submits them for atomic durable commitment by the database adapter. Ledger Services supports authoritative retrieval and receipt verification. Accounting does not independently commit.

## Failure and recovery
Reject invalid scope or incompatible versions; distinguish missing evidence, unavailable dependency, policy conflict and retryable failure. Never substitute fabricated values. Reuse runtime recovery and ledger idempotency; retain decision identity and reconcile uncertain commitment before retry. No consumer-specific branching or fixed consumer registry.

## Acceptance
- Previously unknown authorized consumer works without accounting source changes.
- Identical pinned inputs reproduce the same semantic result.
- Unknown authorized consumers use the same contract; denied consumers cannot bypass authorization.
- Dependency failure produces an explicit outcome without partial authoritative effects.

## Implementation reconciliation
Map this capability to existing accounting modules before creating source files. Preserve existing features and APIs through compatible migration. Verify upstream ownership and add contract, failure, replay and boundary tests before claiming implementation readiness.

## Batch 105 controlling operational refinement

Negotiate schema and required capabilities independent of caller identity. Reject unsupported mandatory fields and preserve compatible optional semantics. Transport, bindings and replication remain outside Accounting.

Proposed allocation: `api/commands.rs; api/queries.rs; api/capabilities.rs`. Reuse declared upstream contracts; unresolved interfaces are blockers, not permission to duplicate.

Acceptance: Previously unknown authorised consumer submits same fact and gets same semantic decision. Unsupported mandatory schema revision fails before financial side effects.
