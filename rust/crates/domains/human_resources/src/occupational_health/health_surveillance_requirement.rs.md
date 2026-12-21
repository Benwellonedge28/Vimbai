# Ownership

This file owns the health surveillance requirement contract for Human Resources `occupational_health`. Planned target `src/occupational_health/health_surveillance_requirement.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2136. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2136](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2136).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Store only necessary operational labels and qualified references; medical diagnosis and treatment are out of scope. A reported injury is not a determination of eligibility, fault, claim approval or payment. Do not expose individual health details through rostering or analytics. For health surveillance requirement, disclose only authorized fields for declared purpose with current access status; never expose a protected record through diagnostics or cache presence.

**File-specific invariant:** Record only supplied administrative requirement catalogue metadata; no sensing, employee monitoring, diagnosis or person-level records.

# Integration

```text
authorized safety and fitness references
   ↓
health surveillance requirement
   ↓
scoped operational eligibility and aggregated review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible health surveillance requirement inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `RestrictedEvidence`, `ReviewPending`, `AccessDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerRef`, `IncidentId`, `QualificationRef`, `Purpose`, `LimitedDecision`, `Expiry`, `AccessRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [L](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#l) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy requirement H1 has version 2 but no applicability reference; display requirement as pending review, no observations created.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
