<!-- Src Integration Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src integration contracts module surface and declared child composition, including `performance_evidence.rs`, `service_agreement_reference.rs`, `warranty_reference.rs`. The pinned owner design declares `src/integration/contracts/mod.rs` at line 2530.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `performance_evidence.rs`, `service_agreement_reference.rs`, `warranty_reference.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Keep the previously verified interfaces `performance_evidence.rs`, `service_agreement_reference.rs`, `warranty_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified Contracts evidence or scoped Maintenance request
   ↓
Src Integration Contracts composition boundary
   ↓
Contracts public port or authorized Maintenance reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by operation ID plus confirmed source revision rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying port and schema version, tenant/Book, operation ID, evidence kind, source revision and qualified outcome, Contracts record ID and effective edition where supplied. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Lost downstream reply and wrong evidence. Dispatch one permitted operation with a frozen scope and simulate a lost reply following independently durable receipt. Recover through lookup using original operation ID, with no second business effect. Reject cross-Book or changed-payload receipts and distinguish accepted intake, owner outcome and posted financial evidence. Run the same envelope tests against every integration namespace without implying a backend passed. Exercise the composition with the verified neighboring interfaces `performance_evidence.rs`, `service_agreement_reference.rs`, `warranty_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
