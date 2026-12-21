# Ownership

This file owns the proposed `templates::mod` Contracts boundary. Implement it at `src/templates/mod.rs` after the corresponding qualified gates are available.


Exact planned placement: [pinned master](../../CONTRACTS-DESIGN.md) at source line 788; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Access Control grants, legal judgments, procurement authority, payment settlement, Accounting recognition or Ledger Core posting. Resolve those facts through their responsible owners.

# Invariants

Expose approved template lookup and instantiation, not publishing or execution. Template applicability and document approval stay distinct.

Reconciliation rule: Versioned templates retain immutable reference edition and required field metadata when a resulting draft is created. Explicit child contracts: `applicability.rs`, `approval_reference.rs`, `clause_selection.rs`, `deprecation.rs`, `instantiation.rs`, `jurisdiction_binding.rs`, `optional_fields.rs`, `required_fields.rs`, `template_reference.rs`, `template_registry.rs`, `template_version.rs`, `variable_binding.rs`, `verification.rs`.

# Integration

```text
approved template library and typed bindings
   ↓
templates::mod
   ↓
Contracts draft creation
```

Resolve the verified scope, operative reference and relevant revision before advancing state.

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish MissingRequiredField / TemplateIneligible. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `template_id, edition, eligibility_basis, binding_revision`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

File-specific acceptance (NotRun): Instantiate D from template v1 where field F is required, then register v2 with F optional; D still reports v1 and F required.

See [C04](../../CONTRACTS-FOUNDATION-AND-OBLIGATIONS-ACCEPTANCE-117.md#c04). Status: **NotRun**. Assert the file’s invariant under qualified evidence, then remove or mismatch that evidence and verify no unauthorized effect. Replay the original identity and confirm at most one authoritative effect.
