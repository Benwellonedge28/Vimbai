# Ownership

This file owns the volunteers module surface contract for Human Resources `volunteers`. Planned target `src/volunteers/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2265. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Expose these declared child interfaces: `verification.rs`, `volunteer_agreement_reference.rs`, `volunteer_assignment.rs`, `volunteer_availability.rs`, `volunteer_engagement.rs`, `volunteer_expense_reference.rs`, `volunteer_hours.rs`, `volunteer_record.rs`, `volunteer_service_history.rs`, `volunteer_training.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Maintain volunteer engagement and confirmation references separately from employment and compensation records.

# Integration

```text
authorized contract, profile and governing terms references
   ↓
volunteers module surface
   ↓
employment and qualified payroll intake
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible volunteers module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnavailable`, `ContractConflict`, `JurisdictionUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Volunteer assignment V is confirmed, with no employment or pay record; facade reports V only.

Apply [C](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#c) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
