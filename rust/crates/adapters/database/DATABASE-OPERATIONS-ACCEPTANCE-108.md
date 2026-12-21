# Ownership

This file owns Rev108 acceptance scenarios for operational database readiness and qualified provider behavior.

# Does not own

This file does not own actual production provider behavior, rollout approval or financial correctness.

# Invariants

Pin the approved provider epoch and Book isolation scope. Use accurate outcome stages and record independent effects. A provider that offers a similarly named feature is not deemed qualified until its required tests run.

# Integration

```text
Approved configuration and synthetic workload
   ↓
Database operations acceptance harness
   ↓
Independent scoped outcome and readiness report
```

# Scalability

No semantic limit is imposed on workload history. Test aggregate admission, individual lease caps, fair draining and a controlled checkpoint.

# Determinism

Use synthetic pass/fail fixtures with pinned configuration and deterministic clocks. Repeat with forced ordering change where concurrency is relevant.

# Resource safety

Use isolated stores, sanitized synthetic inputs and bounded execution. Do not connect production data or imply authorization from available credentials.

# Errors

Record Pass, Failed, Blocked and NotRun independently. Treat missing provider fixtures and missing verification as NotRun, even if the harness reports success.

# Serialization

Persist provider profile, exact scoped stage and observed durable effect reference. Do not archive secret values or raw private records.

# Testing

## Handoff qualification

Exercise configured capabilities and resource budgets separately from effect evidence. Record provider and configuration epoch, withheld lease, and before-admission versus after-submit outcomes; a healthy connection alone cannot qualify storage. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

Baseline `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`: 102 existing test bodies passed (32 Ledger Core, 20 Ledger Services, 50 Database). The harness also counted one PostgreSQL recovery integration body that returned early without a database; its result is NotRun. These new cases are not executed.

## DB108-01

**Capabilities | NotRun.** One provider declares transactions but has no atomic receipt test. Treat its generic declaration as insufficient and reject a protected posting requiring a verified atomic receipt before any write.

## DB108-02

**Configuration | NotRun.** The hosted process has no PostgreSQL setting but an old Neo4j setting. Refuse hosted startup rather than write to Neo4j. Setting the PostgreSQL name alone does not pass the readiness check.

## DB108-03

**Connections | NotRun.** Admit two leases under quota 2; a third waits or is denied as configured before opening a new active lease. Cancellation releases its slot once; a failed query connection is not reused. Rotate epoch; previously idle clients cannot serve new work.

## DB108-04

**Diagnostics | NotRun.** Inject a synthetic sentinel in a provider error and a nested connection URL. Confirm safe reports keep the error classification and operation reference but never disclose the sentinel or URL.

## DB108-05

**Errors | NotRun.** Force two timeouts: one before admission and one after simulated durable effect but before reply. The latter requires original-key lookup, not retry under a new key. Validate legacy NotFound route response for a foreign Book.

## DB108-06

**Maintenance | NotRun.** Interrupt compaction after staging files while a reader still pins the old generation. Retain the old files, recover using the original job identity, and block promotion until readback proves equal scoped logical records.

## DB108-07

**Observability | NotRun.** The configured provider name is shown while its connection check fails. Connectivity cannot report green, and a subsequent reachable wrong-schema database cannot report Ready. Neither status exposes connection secrets.

## DB108-08

**Registry | NotRun.** Stage two overlapping active entries for the same kind and capability. Reject activation regardless of load order; existing operations keep their verified registry revision.

## DB108-09

**Resources | NotRun.** An atomic write needs nine units but only eight are available. Refuse the whole write. A paged read at quota yields a tied continuation and incomplete status; neither result masquerades as completed.
