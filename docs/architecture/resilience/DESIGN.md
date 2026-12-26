# Resilience and recovery

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Failure model
Assume crash, omission, delay, partition, corruption, resource exhaustion, dependency failure and operator error. Identify shared failure domains and document residual risk. Use independent deployment control planes, bounded queues, bulkheads and backpressure. Availability targets and RPO/RTO are deployment policy, not universal constants.
## Recovery protocol
Detect and classify failure; stop unsafe writes; isolate affected scope; recover from verified checkpoint or durable log; reconcile receipts and financial invariants; authorize resumption. Automatic restart is allowed only when it cannot bypass policy or duplicate posting. Under partition, preserve ledger consistency and allow only explicitly safe offline work. Backup keys and copies must not share all failure domains with primary storage.
## Operational contracts
Health states distinguish healthy, degraded, unavailable, quarantined and recovering. Expose scoped diagnostics without secrets. Retry budgets, timeouts, replication and failover policies are configurable. Restore tests must validate actual data and ledger consistency, not merely successful process startup.
## Acceptance
Inject crashes before and after durable commit, partition replicas, exhaust storage, corrupt backup, fail upgrade and disable central infrastructure. Measure recovery against declared objectives; verify unrelated organisations and financial invariants. No tests executed.
