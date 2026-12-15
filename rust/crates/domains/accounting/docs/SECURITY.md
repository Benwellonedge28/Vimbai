# Security

## Normative responsibility

Enforce scope, evidence access and accounting approval requirements.

## Integration and behavior

Delegate identity, authorization and cryptography to authoritative services; fail closed on missing authorization.

## Acceptance criteria

Test cross-book access, revoked permissions and unauthorized posting.

## Implementation status

Proposed design; repository-wide interface verification and implementation remain pending.

## Controlling reconciliation — revision 106

Proposed allocation: `execution/ports.rs; policy/resolution.rs` (existing proposed modules; no new infrastructure engine).

Bind trusted scope, actor, action, decision digest, policy revision and approval evidence. Recheck authority at submission and at protected read; cached decisions confer no permission. Redact inaccessible evidence and counts. Accounting specifies business controls; security and access-control enforce them.

Acceptance: Revoked approval before submission blocks posting; cross-book evidence reference fails without disclosing existence.
