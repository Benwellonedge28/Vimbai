# Financial Statements

## Normative responsibility

Own statement semantics, comparative periods, classifications, disclosures and restatements.

## Integration and behavior

Read consistent ledger snapshots; delegate reusable arithmetic and presentation delivery.

## Acceptance criteria

Reconcile statement totals to ledger evidence and identify incomplete data.

## Implementation status

Proposed design; repository-wide interface verification and implementation remain pending.

## Batch 105 controlling operational refinement

Bind reporting perimeter, currency purpose, policy revision, ledger snapshot and completeness to each statement. Distinguish stock at instant from flow over interval. Ledger Services supplies evidence; Accounting classifies and interprets discrepancies.

Proposed allocation: `statements/definitions.rs; statements/reconciliation.rs`. Reuse declared upstream contracts; unresolved interfaces are blockers, not permission to duplicate.

Acceptance: Missing subsidiary snapshot yields incomplete consolidation, not zero subsidiary balances. Cash flow opening plus classified movements reconciles to closing cash at consistent scope.
