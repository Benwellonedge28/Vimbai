<!-- Src Telemetry interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `measurement_quality.rs`, `missing_observations.rs`, `observation_reference.rs`, `observation_window.rs`. The pinned owner design declares `src/telemetry/mod.rs` at line 801.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `acoustic`, `anomaly_reference.rs`, `electrical`, `environmental`, `lubrication`, `measurement_mapping.rs`, `measurement_quality.rs`, `missing_observations.rs`, `observation_reference.rs`, `observation_window.rs`, `pressure`, `sensor_reference.rs`, `temperature`, `validation.rs`, `vibration`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Verify the declared composition of these previously qualified child contracts: `measurement_quality.rs`, `missing_observations.rs`, `observation_reference.rs`, `observation_window.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved read-only civilian equipment evidence source
   ↓
Src Telemetry interface composition
   ↓
condition-evidence review
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by observation window, source sequence and stable ID rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying sensor installation ID, signal ID, observed/received time, unit, sequence and quality. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Evidence does not confirm a fault. Replay a duplicated indication and a late correction for an ordinary equipment observation; preserve one accepted observation identity, both revisions, and pending findings when calibration epoch differs. A plausible match, anomaly or missing sample cannot confirm a fault or release equipment; accept a later separately scoped qualified finding without overwriting original evidence. For this module, compare closure over `measurement_quality.rs`, `missing_observations.rs`, `observation_reference.rs`, `observation_window.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
