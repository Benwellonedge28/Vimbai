<!-- Src Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named profiles module interfaces, including `applicability.rs`, `compatibility.rs`, `definition.rs`, `extensions.rs`, `registry.rs`, `resolution.rs`. The pinned owner design declares `src/profiles/mod.rs` at line 529.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Expose the mapped child interfaces: `applicability.rs`, `compatibility.rs`, `definition.rs`, `distribution/`, `extensions.rs`, `freight/`, `industrial/`, `outsourced/`, `registry.rs`, `resolution.rs`, `specialised/`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `applicability.rs`, `compatibility.rs`, `definition.rs`, `extensions.rs`, `registry.rs`, `resolution.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified request, carrier and location references
   ↓
Src Profiles module boundary
   ↓
shipment coordination and scoped service plan
~~~

# Scalability

No semantic limit is imposed on eligible profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An accepted Logistics consignment stores one scoped service request. Without Transport carrier confirmation, there is no verified trip or pickup state. In a synthetic composition fixture, import each previously qualified child (`applicability.rs`, `compatibility.rs`, `definition.rs`, `extensions.rs`, `registry.rs`, `resolution.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
