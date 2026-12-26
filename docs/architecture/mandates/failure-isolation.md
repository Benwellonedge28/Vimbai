# Failure isolation

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Normative contract
Assign deployment, tenant, Book, service and workload failure domains. Shared hosts require fair scheduling, isolated queues, storage namespaces and authorization checks. Bound retries by configurable budgets; circuit breakers transition closed/open/half-open with controlled probes. Never retry ambiguous mutations without durable operation identity. Independent deployments must not depend on shared control planes.

## Acceptance scenarios
Inject tenant overload, service crash, network partition and central outage; verify unrelated tenants remain within configured service objectives; verify no duplicate journal entries; demonstrate recovery and report shared-host residual risks.

## Integration and freeze
All dependent component contracts must cite this mandate and specify concrete interfaces, failure behavior and evidence. Freeze requires reviewed dependency mapping and executed conformance scenarios; none executed here.
