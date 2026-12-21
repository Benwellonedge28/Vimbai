<!-- Reliability Block module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns reliability engineering / reliability block public boundary in the Maintenance `reliability_engineering/reliability_block` namespace. It is the implementation contract for planned `src/reliability_engineering/reliability_block/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability. The pinned owner design declares `src/reliability_engineering/reliability_block/mod.rs` at line 2100.

# Does not own

This file does not own generic models, physical instructions or approvals to operate. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `component_relationship.rs`, `model_reference.rs`, `redundancy_reference.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Verify these unchanged named child design contracts: `component_relationship.rs`, `model_reference.rs`, `redundancy_reference.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
reviewed civilian asset evidence and responsible analyst
   ↓
Reliability Block module composition
   ↓
maintenance engineering record reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by analysis revision and stable related-object IDs rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying configuration, analysis type and revision, scoped evidence IDs and review state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Effectiveness after closure. Given two competing causal explanations and a closed action reference with no effectiveness observations, keep causality status and effectiveness unresolved. Attach a later qualified review to one configuration edition only; replay of a different edition must not reuse that conclusion. Exercise `component_relationship.rs`, `model_reference.rs`, `redundancy_reference.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
