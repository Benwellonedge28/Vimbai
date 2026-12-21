# Ownership

This file owns the root Compose-specific Prometheus scrape configuration, including the distinction between configured targets and observed reachable metrics.

Pinned source: [prometheus.yml](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/prometheus.yml); SHA-256 `df7c029f3723d1826b8945f1665f998eee2b5fe936d14ee8f226f53d34bbc637`. This is a documentary contract, not an executable change.

# Does not own

This file does not own production alert rules, service ownership, application metrics generation, root collector output or infrastructure/monitoring/prometheus.yml.

# Invariants

- Compose mounts this exact root file; the root config is not byte-equivalent to infrastructure/monitoring/prometheus.yml.
- It declares 15s global scrape/evaluation, static targets for collector, gateway, legacy core service names, Neo4j and Redis, plus file-based production discovery.
- Root target names such as otel_collector and api_gateway must be reconciled against actual Compose DNS/service names and ports; existence of a job does not prove target reachability.
- A missing discovery file and stale legacy Python service entries must produce explicit coverage findings, not invented targets or zero metrics. The Compose overlay alone does not prove these services exist.

# Integration

```text
resolved Compose network and metric exporters
   ↓
root Prometheus scrape profile
   ↓
observed series and monitoring evidence
```

Existing owner contracts: [infrastructure/compose/compose.observability.yaml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/infrastructure/compose/compose.observability.yaml.md); [infrastructure/monitoring/prometheus.yml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/infrastructure/monitoring/prometheus.yml.md).

# Scalability

No semantic limit is imposed on eligible scrape targets or series. Bound scrape concurrency, samples, label cardinality and retention through reviewed deployment capacity, not business limits.

# Determinism

Pin exact YAML, image edition, effective topology, discovery file digest and observation window. Compare normalized target identity; scrape times and samples remain observations.

# Resource safety

Use synthetic isolated endpoints; reject unexpected external targets, avoid confidential label values, and distinguish access control from metrics availability.

# Errors

Invalid YAML, unresolved service DNS, missing discovery file, connection failure, scrape parse failure, no series and stale samples have separate dispositions.

# Serialization

Keep job name, target origin, interval and metric path; serialize per-target observation with explicit status and time. Do not store credentials or private label payload.

# Testing

Proposed acceptance (NotRun): Create synthetic discovery with one resolvable collector and one unresolved legacy hostname. Verify target-specific failure and no fabricated zero; missing discovery file must not produce complete coverage.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
