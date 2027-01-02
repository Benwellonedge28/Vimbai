# Ownership

This file owns the `governance/mod` Accounting contract for the scoped approval or reporting workflow. Planned source: `rust/crates/domains/accounting/src/governance/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact owning design pin: [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:1584](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md#L1584).

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose policy and evidence governance without granting permissions or auditing itself.

Group qualification: Authorisation, segregation and effect proof are separate requirements.

**File-specific invariant:** Governance catalogue preserves original governance record edition, supplied approval requirements, recorded decision descriptors and period restriction metadata separately; no grants, authority decision or journal. Exact local direct children: accounting_permissions.rs, approval_requirements.rs, segregation_of_duties.rs, materiality_controls.rs, policy_changes.rs, restricted_periods.rs, exceptional_transactions.rs, evidence_requirements.rs, audit_requirements.rs. Direct owner-local child contracts: `accounting_permissions.rs.md`, `approval_requirements.rs.md`, `audit_requirements.rs.md`, `evidence_requirements.rs.md`, `exceptional_transactions.rs.md`, `materiality_controls.rs.md`, `policy_changes.rs.md`, `restricted_periods.rs.md`, `segregation_of_duties.rs.md`.

# Integration

```text
authoritative role evidence and versioned Accounting policy
   ↓
rust/crates/domains/accounting/src/governance/mod.rs
   ↓
scoped approval or reporting workflow
```

Logical roles: ActorRef, ActionScope, PolicyEdition, EvidenceCoverage. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `governance` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ActorRef, ActionScope, PolicyEdition, EvidenceCoverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

[ACC102-09 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

**File-specific proposed acceptance (NotRun):** Two synthetic governance records share action label but different source editions; one lacks supplied review reference. Reader preserves separate records and makes no accounting changes.

Original acceptance trace: `ACC102-09`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `governance.rs`.
