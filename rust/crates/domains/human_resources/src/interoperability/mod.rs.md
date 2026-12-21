# Ownership

This file owns the interoperability module surface contract for Human Resources `interoperability`. Planned target `src/interoperability/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3534. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Detached record references and artifacts remain protected. Render minimum data, exclude secrets and sensitive existence signals, respect current qualified approval and retention. A former role or cached decision cannot provide access. Expose these declared child interfaces: `attendance_mapping.rs`, `benefit_mapping.rs`, `compatibility.rs`, `compensation_mapping.rs`, `employee_mapping.rs`, `employment_mapping.rs`, `export_validation.rs`, `import_validation.rs`, `leave_mapping.rs`, `organisation_mapping.rs`, `payroll_evidence_mapping.rs`, `position_mapping.rs`, `qualification_mapping.rs`, `working_time_mapping.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Interoperability exposes versioned administrative field mappings without conflating an external record identifier with a locally assigned workforce identifier.

# Integration

```text
protected source records and current authorization
   ↓
interoperability module surface
   ↓
minimum-necessary personnel sharing
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible interoperability module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AccessRevoked`, `PurposeMismatch`, `RetentionRestricted`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `PolicyEdition`, `RetentionStatus`, `DisclosureEvidence`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Import synthetic source record X using a mapping edition M1, then stage mapping M2; the historical record retains M1 and does not overwrite a distinct local record whose display label matches.

Apply [N](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#n) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
