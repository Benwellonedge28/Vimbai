# Ownership

This file owns reliability public boundary in the Maintenance `reliability` namespace. It is the implementation contract for planned `src/reliability/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:942](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L942).

# Does not own

This file does not own statistical engine, operating permission or release authority. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `failure_interval.rs`, `failure_population.rs`, `failure_rate_reference.rs`, `hazard_rate_reference.rs`, `operating_exposure.rs`, `reliability_context.rs`, `reliability_estimate.rs`, `reliability_growth.rs`, `reliability_history.rs`, `reliability_target.rs`, `survival_evidence.rs`, `verification.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

**File-specific invariant:** Compose ordinary office asset reliability-report administrative metadata and externally issued review references without analyzing equipment, predicting failures or deriving interventions. Direct owner-local child contracts: `failure_interval.rs.md`, `failure_population.rs.md`, `failure_rate_reference.rs.md`, `hazard_rate_reference.rs.md`, `operating_exposure.rs.md`, `reliability_context.rs.md`, `reliability_estimate.rs.md`, `reliability_growth.rs.md`, `reliability_history.rs.md`, `reliability_target.rs.md`, `survival_evidence.rs.md`, `verification.rs.md`.

# Integration

```text
reviewed failure and operating episodes
   ↓
reliability public boundary
   ↓
reliability estimate reader
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by cohort, episode ID and dated source sequence rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying equipment/configuration ID, episode ID, exposure unit, evidence cutoff, estimate state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

See [M122-A](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-a) (NotRun). Exercise public imports without a backend, then run the sibling acceptance cases using an explicit fake owner port.

**File-specific proposed acceptance (NotRun):** Synthetic office furniture report references reviewed aggregate document and missing independent outcome evidence. Reader displays distinct statuses, no diagnosis or recommendation.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-a`. This is design qualification only; execution and owner acceptance remain NotRun.
