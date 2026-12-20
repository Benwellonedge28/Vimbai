<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `lifecycle.rs`, `provenance.rs`, `quantities.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 458.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Expose the mapped child interfaces: `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `lifecycle.rs`, `provenance.rs`, `quantities.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Keep the previously verified interfaces `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `lifecycle.rs`, `provenance.rs`, `quantities.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified request, carrier and location references
   ↓
Src Foundation composition boundary
   ↓
shipment coordination and scoped service plan
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An accepted Logistics consignment stores one scoped service request. Without Transport carrier confirmation, there is no verified trip or pickup state. Exercise the composition with the verified neighboring interfaces `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `lifecycle.rs`, `provenance.rs`, `quantities.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
