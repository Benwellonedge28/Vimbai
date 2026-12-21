# Ownership

This file owns the sustainability module surface contract for Human Resources `sustainability`. Planned target `src/sustainability/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2685. No Rust crate exists here at this pin.

Exact planned location: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) line 2685; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Store only necessary operational labels and qualified references; medical diagnosis and treatment are out of scope. A reported injury is not a determination of eligibility, fault, claim approval or payment. Do not expose individual health details through rostering or analytics. Expose these declared child interfaces: `decent_work_requirement_reference.rs`, `employment_stability_reference.rs`, `occupational_safety_reference.rs`, `sustainability_reporting_reference.rs`, `verification.rs`, `workforce_accessibility_reference.rs`, `workforce_development_reference.rs`, `workforce_social_measure_reference.rs`, `workforce_sustainability_context.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: Sustainability facade combines aggregate workforce administrative record descriptors and supplied observations without individual employee decisions. Exact direct child contracts: `decent_work_requirement_reference.rs`, `employment_stability_reference.rs`, `occupational_safety_reference.rs`, `sustainability_reporting_reference.rs`, `verification.rs`, `workforce_accessibility_reference.rs`, `workforce_development_reference.rs`, `workforce_social_measure_reference.rs`, `workforce_sustainability_context.rs`.

# Integration

```text
authorized safety and fitness references
   ↓
sustainability module surface
   ↓
scoped operational eligibility and aggregated review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible sustainability module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `RestrictedEvidence`, `ReviewPending`, `AccessDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerRef`, `IncidentId`, `QualificationRef`, `Purpose`, `LimitedDecision`, `Expiry`, `AccessRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic aggregate reports share period but have different revision IDs and reported totals; preserve both revisions and no claim of compliance.

Apply [L](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#l) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
