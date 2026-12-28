# Offline continuity

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Normative contract
Local durable intent log records operation ID, scope, base revision, payload digest and authorization evidence. States draft, pending, committed, conflict, rejected and unknown outcome remain distinct. Reconcile unknown outcomes by receipt lookup; never infer sync from network connectivity. Offline authority is bounded by locally valid policy; conflicting financial mutations require explicit resolution.

## Acceptance scenarios
Crash after commit before receipt; reconnect and recover one posting; reject expired offline authority; preserve conflict evidence without overwriting ledger.

## Integration and freeze
All dependent component contracts must cite this mandate and specify concrete interfaces, failure behavior and evidence. Freeze requires reviewed dependency mapping and executed conformance scenarios; none executed here.
