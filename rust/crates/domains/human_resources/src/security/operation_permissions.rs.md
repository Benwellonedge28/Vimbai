# Ownership

This file owns the operation permissions contract for Human Resources `security`. Planned target `src/security/operation_permissions.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3420. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:3420](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L3420).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Detached record references and artifacts remain protected. Render minimum data, exclude secrets and sensitive existence signals, respect current qualified approval and retention. A former role or cached decision cannot provide access. Carry operation permissions as an explicit scoped element of the security contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

**File-specific invariant:** An ordinary HR administrative review-document reference binds exact staff-report edition without granting authority, evaluating eligibility or changing employment.

# Integration

```text
protected source records and current authorization
   ↓
operation permissions
   ↓
minimum-necessary personnel sharing
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible operation permissions inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AccessRevoked`, `PurposeMismatch`, `RetentionRestricted`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `PolicyEdition`, `RetentionStatus`, `DisclosureEvidence`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [N](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#n) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Fictional office training report R@1 reviewed, R@2 changed. Reader returns R@2 pending and no access or employment action.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
