# Ownership

This file owns the `policies/approval_requirements` Accounting contract for the accounting treatment resolver. Planned source: `rust/crates/domains/accounting/src/policies/approval_requirements.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact owning design pin: [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:528](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md#L528).

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Pin which actions and revisions require owner approval and preserve actual verification separately.

Group qualification: Missing or ambiguous approved policy does not default recognition.

**File-specific invariant:** Policy approval requirement retains policy edition and applicability metadata, separate from original submitted approval decision and any downstream effect.

# Integration

```text
authorized effective policy set and explicit scope selection
   ↓
rust/crates/domains/accounting/src/policies/approval_requirements.rs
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

**File-specific proposed acceptance (NotRun):** Two hypothetical requirement descriptors share action name and differ edition IDs; view preserves distinct supplied approval reference coverage without choosing policy or authorizing journal.

Original acceptance trace: `ACC102-06`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `policies/approval_requirements.rs`. Tested by `requirements_are_kept_by_edition`.
