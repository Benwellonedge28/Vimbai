# Ownership

This file owns the proposed descriptive interface observability/request_metrics.rs at rust/apps/sync-server/src/observability/request_metrics.rs. Exact master rust/apps/sync-server/SYNC-SERVER-DESIGN.md line 1583, byte-verified pinned f92f21c. RequestMetricDescription {request_kind_ref, observation_scope, count_or_duration_kind, owner_reported_state}

# Does not own

This Sync Server contract describes inert owner-attributed references only. It does not own actual administration, permissions, authentication, protected telemetry, credentials, configuration, network listeners, storage/financial effects, migration, event transport, fault recovery mechanisms or live operations. Each authoritative owner retains actual effects.

# Invariants

- Request count/duration and performed operation outcome differ; transport failure cannot imply durable failure.
- Scope, contract edition and owner observation remain explicit; missing observations cannot be converted into Pass.
- Documentary qualification is distinct from runtime behavior and operational authority.

# Integration

```text
fictional owner-attributed observability observation description
    ↓
request_metrics proposed Sync Server interface
    ↓
scope/evidence review consumer
```

This is a descriptor-only boundary, with no actual host, network, provider, data or policy operation.

# Scalability

No semantic limit is imposed on the number of independent scoped observability observation descriptions. Runtime and relevant authoritative owners govern actual resource budgets and scheduling; no business capacity claim is made.

# Determinism

Identical synthetic descriptor edition, owner scope and reported state produce identical documentary meaning. Unknown, NotRun and reported outcomes remain separate; different scopes cannot be merged merely by matching labels.

# Resource safety

Use only invented metadata labels, no actual logs, telemetry, network endpoints, financial payloads, user records, credentials, configuration values, admin operations or external communication.

# Errors

Missing owner observation, edition mismatch, scope mismatch or unavailable result remains distinct unresolved/NotRun/owner-reported failure. Never infer actual permissions, request success, durable failure or complete readiness from this interface.

# Serialization

Illustrative reference/state fields in Ownership retain edition, scope, owner attribution and explicit missing/Unknown status. No actual wire schema, credential material, payload, logging format or config values defined.

# Testing

Proposed synthetic case SYNC145-1583 — NotRun: Mock 10 request labels, 2 response failures, durable result Unknown for both. No inferred failures. This qualifies the abstract scoped-interface distinction only; no actual execution, telemetry collection, authority or operations.
