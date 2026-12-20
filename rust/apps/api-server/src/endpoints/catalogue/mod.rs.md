<!-- Src Endpoints Catalogue composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src endpoints catalogue module surface and declared child composition, including `classifications.rs`, `price_lists.rs`, `revisions.rs`, `search.rs`, `units.rs`. The pinned owner design declares `src/endpoints/catalogue/mod.rs` at line 1908.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `classifications.rs`, `export.rs`, `import.rs`, `items.rs`, `price_lists.rs`, `prices.rs`, `products.rs`, `revisions.rs`, `routes.rs`, `search.rs`, `services.rs`, `units.rs`, `variants.rs`. Imports perform no work and confer no authority. Keep the previously verified interfaces `classifications.rs`, `price_lists.rs`, `revisions.rs`, `search.rs`, `units.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
registered versioned API request and domain-owned evidence
   ↓
Src Endpoints Catalogue composition boundary
   ↓
authorized owning service and typed client response
~~~

# Scalability

No semantic limit is imposed on eligible endpoints / catalogue module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An endpoint saves a draft successfully while posting remains pending. Represent both facts and refuse to synthesize a commitment or silently change amounts. Exercise the composition with the verified neighboring interfaces `classifications.rs`, `price_lists.rs`, `revisions.rs`, `search.rs`, `units.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
