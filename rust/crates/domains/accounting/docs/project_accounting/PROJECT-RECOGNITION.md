# Project Recognition

## Scope and authority
Recognize project assets, liabilities, revenue and expenses under effective policies. This is a perspective or treatment of the single accounting authority, not a separate engine or ledger. Reuse the existing accounting policy, recognition, measurement, classification, statement and decision-trace contracts.

## Dependency boundary
Consume authoritative contract and project evidence. Resolve actual workspace contracts during reconciliation; do not introduce replacement primitives, algorithms, operational registries, transport or persistence. Missing capabilities are explicit upstream gaps. No consumer-specific imports or allowlists.

## Processing contract
Accept authorized economic facts with stable identity, scope, effective and knowledge time, evidence references, configurable dimensions and pinned policy version. Validate applicability and completeness; select treatment, request authoritative computations when necessary, and return a decision with rationale, source versions, accounting effects and unresolved exceptions. Submit posting intents through the established execution path; Ledger Core validates financial effects, the adapter commits atomically, and Ledger Services supports authoritative retrieval and receipt verification. Require authoritative commitment evidence before reporting committed effects. Queries use authorized, versioned snapshots. Simulations are isolated and cannot post.

## Failure and recovery
Reject incompatible scopes and policies; defer missing evidence rather than invent values. Retries reconcile existing intents and receipts. Corrections use authorized adjustment or reversal semantics, preserving prior decisions. Partial results disclose missing scope and freshness. Authorization and resource controls are delegated to their authoritative services.

## Acceptance
- Unapproved milestone alone cannot establish revenue.
- An unknown authorized consumer can use the same contract.
- Historical replay with pinned inputs reproduces treatment; no duplicate effects on retry.
- Cross-perspective totals reconcile within the same reporting scope; non-additive dimensions are explicit.

## Implementation reconciliation
Map this capability to existing accounting modules before adding source files. Verify dependency direction, feature preservation, upstream contract availability and tests. This document specifies required behavior, not verified implementation.

## Controlling reconciliation — revision 103

Recognition uses economic occurrence, not project membership. Accounting owns financial semantics only. Common owns reusable numerical primitives; Calculations is admissible only for evidenced unique pure compositions. Missing contracts block implementation rather than justify duplication. No new ledger or consumer-specific dispatch.


## Implementation upgrade

A later accepted increment uses original obligation lineage and exact previously recognized cumulative amount, not latest quote or invoice display.

## Proposed acceptance (NotRun)

Already recognized USD40 under obligation O. Verified cumulative USD55 yields only USD15 candidate, while duplicate evidence yields zero new candidate and no second journal.
