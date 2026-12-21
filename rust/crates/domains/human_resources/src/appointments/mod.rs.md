# Ownership

This file owns the appointments module surface contract for Human Resources `appointments`. Planned target `src/appointments/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 993. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Expose these declared child interfaces: `appointment_authorisation.rs`, `appointment_confirmation.rs`, `appointment_offer.rs`, `appointment_request.rs`, `appointment_withdrawal.rs`, `conditional_appointment.rs`, `employment_creation_receipt.rs`, `offer_acceptance.rs`, `offer_decline.rs`, `offer_revision.rs`, `offer_terms.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Expose requests, offers, acceptance and confirmed appointment records independently; no employment creation from an offered appointment.

# Integration

```text
qualified identity and approved workforce records
   ↓
appointments module surface
   ↓
scoped HR and department consumers
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible appointments module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): An offer for W1 begins July 1 but lacks confirmation; facade shows offered, with zero confirmed appointments.

Apply [A](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#a) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
