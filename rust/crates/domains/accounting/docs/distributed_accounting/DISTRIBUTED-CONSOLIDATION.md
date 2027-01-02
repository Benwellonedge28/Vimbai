# Distributed Consolidation

## Scope and authority
Combine authorized entity snapshots with elimination and currency policies. This is a perspective or treatment of the single accounting authority, not a separate engine or ledger. Reuse the existing accounting policy, recognition, measurement, classification, statement and decision-trace contracts.

## Dependency boundary
Consume authoritative ownership, calculations and ledger. Resolve actual workspace contracts during reconciliation; do not introduce replacement primitives, algorithms, operational registries, transport or persistence. Missing capabilities are explicit upstream gaps. No consumer-specific imports or allowlists.

## Processing contract
Accept authorized economic facts with stable identity, scope, effective and knowledge time, evidence references, configurable dimensions and pinned policy version. Validate applicability and completeness; select treatment, request authoritative computations when necessary, and return a decision with rationale, source versions, accounting effects and unresolved exceptions. Submit posting intents through the established execution path; Ledger Core validates financial effects, the adapter commits atomically, and Ledger Services supports authoritative retrieval and receipt verification. Require authoritative commitment evidence before reporting committed effects. Queries use authorized, versioned snapshots. Simulations are isolated and cannot post.

## Failure and recovery
Reject incompatible scopes and policies; defer missing evidence rather than invent values. Retries reconcile existing intents and receipts. Corrections use authorized adjustment or reversal semantics, preserving prior decisions. Partial results disclose missing scope and freshness. Authorization and resource controls are delegated to their authoritative services.

## Acceptance
- Missing entity snapshot marks group result incomplete.
- An unknown authorized consumer can use the same contract.
- Historical replay with pinned inputs reproduces treatment; no duplicate effects on retry.
- Cross-perspective totals reconcile within the same reporting scope; non-additive dimensions are explicit.

## Implementation reconciliation
Map this capability to existing accounting modules before adding source files. Verify dependency direction, feature preservation, upstream contract availability and tests. This document specifies required behavior, not verified implementation.

## Controlling reconciliation — revision 103

Align entity snapshots and eliminate within declared perimeter only. Accounting owns financial semantics only. Common owns reusable numerical primitives; Calculations is admissible only for evidenced unique pure compositions. Missing contracts block implementation rather than justify duplication. No new ledger or consumer-specific dispatch.


## Implementation upgrade

Each group cut must preserve source member sequence and coverage; stale replication acknowledgments do not qualify missing member snapshots.

## Proposed acceptance (NotRun)

A returns snapshot S2 and B acknowledges delivery from S1 without accepted S2 coverage. Preserve both markers, group remains incomplete, and retry S2 does not consume B's old acknowledgment.

## As built, 2027-01-02

Built in `src/distributed/consolidation.rs`, with its tests.
