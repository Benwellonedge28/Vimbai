# Resource-aware scalability

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Normative contract
No arbitrary fixed business ceilings for tenants, Books, transactions, currencies or hierarchy depth. Use streaming, cursor pagination, checked arithmetic, configurable budgets and fair scheduling. Distinguish physical exhaustion from invalid business data. Admit work only when durable resources suffice; expose typed retryable exhaustion.

## Acceptance scenarios
Exercise large datasets with bounded memory; verify tenant fairness; exhaust disk without partial commit; change budgets without schema changes.

## Integration and freeze
All dependent component contracts must cite this mandate and specify concrete interfaces, failure behavior and evidence. Freeze requires reviewed dependency mapping and executed conformance scenarios; none executed here.
