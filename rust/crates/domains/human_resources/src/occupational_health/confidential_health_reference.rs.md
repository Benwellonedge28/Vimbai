# Ownership

This file owns the confidential health reference contract for Human Resources `occupational_health`. Planned target `src/occupational_health/confidential_health_reference.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2140. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2140](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2140).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Store only necessary operational labels and qualified references; medical diagnosis and treatment are out of scope. A reported injury is not a determination of eligibility, fault, claim approval or payment. Do not expose individual health details through rostering or analytics. For confidential health reference, disclose only authorized fields for declared purpose with current access status; never expose a protected record through diagnostics or cache presence.

**File-specific invariant:** Only opaque independently issued administrative health-document identity and permitted review status are retained, without medical content, diagnoses, inference or employment decision.

# Integration

```text
authorized safety and fitness references
   ↓
confidential health reference
   ↓
scoped operational eligibility and aggregated review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible confidential health reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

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

**File-specific proposed acceptance (NotRun):** Fictional staff record has document pointer H@1, review pending. Reader shows permitted status metadata only, rejects any health-detail payload, no employment effect.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#l`. This is design qualification only; execution and owner acceptance remain NotRun.
