# Ownership

This file owns the `policies/mod` Accounting contract for the accounting treatment resolver. Planned source: `rust/crates/domains/accounting/src/policies/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact owning design pin: [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:519](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md#L519).

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose selection and versioning of Accounting policy; no legal or permission authority creation.

Group qualification: Missing or ambiguous approved policy does not default recognition.

**File-specific invariant:** Policies catalogue retains named policy editions, requirement descriptors and supplied result metadata as separate references without selecting applicable law or authorizing change. Exact local direct children: registry.rs, book_policy.rs, organisation_policy.rs, inheritance.rs, resolution.rs, validation.rs, versioning.rs, effective_dates.rs, approval_requirements.rs, exceptions.rs, changes.rs, estimates.rs, retrospective_application.rs, prospective_application.rs, defaults.rs. Direct owner-local child contracts: `approval_requirements.rs.md`, `book_policy.rs.md`, `changes.rs.md`, `defaults.rs.md`, `effective_dates.rs.md`, `estimates.rs.md`, `exceptions.rs.md`, `inheritance.rs.md`, `organisation_policy.rs.md`, `prospective_application.rs.md`, `registry.rs.md`, `resolution.rs.md`, `retrospective_application.rs.md`, `validation.rs.md`, `versioning.rs.md`.

# Integration

```text
authorized effective policy set and explicit scope selection
   ↓
rust/crates/domains/accounting/src/policies/mod.rs
   ↓
accounting treatment resolver
```

Logical roles: PolicyEdition, ApplicabilityWindow, Scope, Decision. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `policies` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry PolicyEdition, ApplicabilityWindow, Scope, Decision with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

[ACC102-06 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

**File-specific proposed acceptance (NotRun):** Two mock policies share name but different edition and requirement pointers; lookup returns distinct records and no policy is adopted or effect recorded.

Original acceptance trace: `ACC102-06`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `policies.rs`. Tested by `an_edition_covers_a_half_open_interval`.
