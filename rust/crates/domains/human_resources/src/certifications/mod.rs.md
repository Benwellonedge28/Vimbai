# Ownership

This file owns the certifications module surface contract for Human Resources `certifications`. Planned target `src/certifications/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1794. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Distinguish completed learning, independently verified credentials, performance assessments and human approval for assignment. Never auto-rank protected staff attributes, discipline, promote, or change role/pay/access from a signal. Expose these declared child interfaces: `assignment_eligibility.rs`, `certification_evidence.rs`, `certification_expiry.rs`, `certification_identity.rs`, `certification_record.rs`, `certification_requirement.rs`, `certification_validity.rs`, `issuing_authority_reference.rs`, `renewal_requirement.rs`, `revocation_reference.rs`, `suspension_reference.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
approved development plan and assessment evidence
   ↓
certifications module surface
   ↓
human development and eligibility review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible certifications module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `CredentialExpired`, `AssessmentUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssessmentId`, `QualificationRef`, `IssuerRef`, `Expiry`, `ReviewEdition`, `FeedbackScope`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [J](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#j) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1794). This file documents a planned module, not current runtime behavior. Extend [J](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#j) with an isolated synthetic fixture:

Under the module's qualification entry point, completed training and expired credential yield a diagnostic only. No credential is issued and no job or pay record changes.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
