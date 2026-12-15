# Continuous Accounting

## Normative responsibility

Provide statements at any supported instant without mandatory close.

## Integration and behavior

Use consistent ledger revision and explicit pending adjustments; formal close is governance, not a calculation prerequisite.

## Acceptance criteria

Verify reports before and after close and during concurrent posting.

## Implementation status

Proposed design; repository-wide interface verification and implementation remain pending.

## Batch 105 controlling operational refinement

Pin one authoritative revision per report; pending schedule adjustments are separately labelled, never committed balances. Runtime schedules work; Accounting determines due treatment. If projection lags, use authoritative snapshot or disclose older revision and completeness.

Proposed allocation: `temporal/continuous.rs`. Reuse declared upstream contracts; unresolved interfaces are blockers, not permission to duplicate.

Acceptance: Concurrent commit between two statement reads must not mix revisions. Open period report and closed period report at identical pinned inputs have identical amounts.
