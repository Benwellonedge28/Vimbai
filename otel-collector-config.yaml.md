# Ownership

This file owns the root Compose-specific OpenTelemetry Collector declaration (not the separate infrastructure/monitoring configuration).

Pinned source: [otel-collector-config.yaml](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/otel-collector-config.yaml); SHA-256 `b39673ac879d1c61f95e602798ca188a464b4bbd7bdcbf80909980993fca8bde`. This is a documentary contract, not an executable change.

# Does not own

This file does not own instrumentation of Vimbai binaries, Jaeger deployment, alert evaluation, actual tracing activation or production security policy.

# Invariants

- The Compose observability overlay mounts this exact root path read-only; image is collector-contrib 0.109.0. Root YAML has separate trace and metric pipelines, OTLP gRPC/HTTP receivers, memory limiter, batching, namespace attribute and Jaeger/debug or Prometheus export.
- The declared sampling processor is not in the trace pipeline; its 100% value and 50% comment are not effective sampling evidence.
- Compose explicitly says binaries do not emit spans; a configured receiver/exporter does not prove spans arrive. The root file references jaeger:4317 but the overlay does not declare Jaeger; validate resolved topology rather than assume delivery.
- Insecure OTLP transport and externally published receiver ports are present declarations, not authorized production security decisions. Suppress private trace attributes and validate network trust before deployment. Do not substitute infrastructure/monitoring bytes.

# Integration

```text
selected Compose topology plus observed OTLP producers
   ↓
root collector pipelines
   ↓
metrics exporter or trace destination
```

Existing owner contracts: [infrastructure/compose/compose.observability.yaml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/infrastructure/compose/compose.observability.yaml.md); [infrastructure/monitoring/otel-collector-config.yaml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/infrastructure/monitoring/otel-collector-config.yaml.md).

# Scalability

No semantic limit is imposed on eligible telemetry producers and observations. Bounds depend on the reviewed memory/queue budget; existing 512 MiB and 128 MiB spike settings are configuration, not domain limits.

# Determinism

Pin image digest, exact YAML, effective pipeline order, signal type and topology. Sampling, timing and delivery are observed outcomes, not deterministic byte guarantees.

# Resource safety

Configuration validation is non-operational; use synthetic signals in an isolated topology, avoid debug emission of raw customer data, close listeners on cancellation, and preserve visible dropped/failed export counts.

# Errors

Reject unresolved exporter, unsupported collector component, protocol mismatch or invalid pipeline; distinguish no producer, failed transport, dropped signal and accepted/exported signal.

# Serialization

Keep YAML component IDs, processors, receivers, exporters and pipeline order; evidence contains signal counters and destination status, never secret payload.

# Testing

Proposed acceptance (NotRun): Feed synthetic metrics into isolated OTLP collector with the declared Prometheus exporter and separately simulate missing Jaeger. Require distinct metrics acceptance and trace-export failure; prove no claims of tracing when no spans arrive.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
