<!-- Src Endpoints Inventory Traceability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named traceability module interfaces, including `batches.rs`, `custody.rs`, `expiry.rs`, `genealogy.rs`, `serials.rs`. The pinned owner design declares `src/endpoints/inventory/traceability/mod.rs` at line 1996.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `batches.rs`, `custody.rs`, `expiry.rs`, `genealogy.rs`, `serials.rs`. Imports perform no work and confer no authority. Expose each previously verified child interface only in its declared role: `batches.rs`, `custody.rs`, `expiry.rs`, `genealogy.rs`, `serials.rs`. Importing the group dispatches no work.

# Integration

~~~text
registered versioned API request and domain-owned evidence
   ↓
Src Endpoints Inventory Traceability module boundary
   ↓
authorized owning service and typed client response
~~~

# Scalability

No semantic limit is imposed on eligible endpoints / inventory / traceability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An endpoint saves a draft successfully while posting remains pending. Represent both facts and refuse to synthesize a commitment or silently change amounts. In a synthetic composition fixture, import each previously qualified child (`batches.rs`, `custody.rs`, `expiry.rs`, `genealogy.rs`, `serials.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
