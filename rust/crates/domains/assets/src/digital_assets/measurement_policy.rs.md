<!-- Assets measurement policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the measurement policy contract for Assets `digital_assets`. The planned target `src/digital_assets/measurement_policy.rs` appears in the pinned master at source line 584.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Class, physical custody, economic ownership and recording scope are distinct. Use stable IDs and sourced classification; a reference or possession alone does not establish title. For measurement policy, pin method, inputs, exact units, cutoff and provenance. Keep observed facts, assumptions and calculations distinct, and reject missing or incompatible inputs.

# Integration

~~~text
authorized asset purchase or ownership evidence
   ↓
Assets measurement policy contract
   ↓
asset register and measurement intake
~~~

# Scalability

No semantic limit is imposed on eligible measurement policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipUnverified`, `ClassUnsupported`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `component_id`, `ownership_ref`, `class_edition`, `use_start`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A leased asset and an owned asset share serial display text. Keep separate ownership and use records; no acquisition or asset transfer is inferred. Separate synthetic fixture: Compare an explicit exact zero measurement policy from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
