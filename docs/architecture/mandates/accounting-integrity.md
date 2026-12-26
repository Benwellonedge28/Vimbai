# Accounting integrity

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Normative contract
Canonical ledger owns posting. Exact decimal amounts with currency and rounding policy; balance per applicable accounting unit. Atomic journal, subledger and receipt or explicit durable coordination protocol. Immutable corrections reference originals. Closed periods require authorized reopen or current-period correction. No implicit external money transfers.

## Acceptance scenarios
Reject unbalanced entries; crash at each commit boundary; replay operation ID; verify closed-period protection and historical correction evidence.

## Integration and freeze
All dependent component contracts must cite this mandate and specify concrete interfaces, failure behavior and evidence. Freeze requires reviewed dependency mapping and executed conformance scenarios; none executed here.
