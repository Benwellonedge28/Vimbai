# Accounting Policies

## Normative responsibility

Version policies with effective intervals, scope, precedence, exceptions, approvals and transition rules.

## Integration and behavior

Resolve conflicts deterministically or return indeterminate; retain historical versions.

## Acceptance criteria

Replay historical decisions using their original policy references.

## Implementation status

Proposed design; repository-wide interface verification and implementation remain pending.

## Controlling reconciliation — batch 104

Resolve scope, effective interval, authority and explicit precedence; retain immutable revisions and approval evidence.

Acceptance fixture (not executed): Overlapping equal-priority policies disagree: reject activation or return conflict.

The consolidated master and authoritative dependency contracts control conflicting earlier wording. Missing upstream interfaces remain explicit gaps.
