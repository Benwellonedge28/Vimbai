<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `errors.rs`, `identifiers.rs`, `insurance_context.rs`, `insurance_reference.rs`, `insurance_role.rs`, `insurance_scope.rs`, `insurance_state.rs`, `invariants.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 253.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Product terms and party roles are versioned separately; an identity match does not prove policyholder or beneficiary authority. Expose only mapped local interfaces: `errors.rs`, `identifiers.rs`, `insurance_context.rs`, `insurance_reference.rs`, `insurance_role.rs`, `insurance_scope.rs`, `insurance_state.rs`, `invariants.rs`. Importing the module does not advance a business state. Keep the previously verified interfaces `errors.rs`, `identifiers.rs`, `insurance_context.rs`, `insurance_reference.rs`, `insurance_role.rs`, `insurance_scope.rs`, `insurance_state.rs`, `invariants.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved product catalogue and scoped party references
   ↓
Src Foundation composition boundary
   ↓
policy admission
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownProductEdition`, `PartyScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `product_edition`, `party_role`, `policy_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An agent for Book A references the same party in Book B; admission refuses the role without creating a policy or disclosing Book B. Exercise the composition with the verified neighboring interfaces `errors.rs`, `identifiers.rs`, `insurance_context.rs`, `insurance_reference.rs`, `insurance_role.rs`, `insurance_scope.rs`, `insurance_state.rs`, `invariants.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
