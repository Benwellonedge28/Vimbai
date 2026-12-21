<!-- Contact Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the contact reference contract for Human Resources `personnel/personal_information`. Planned target `src/personnel/personal_information/contact_reference.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 626. No Rust crate exists here at this pin. The pinned owner design declares `src/personnel/personal_information/contact_reference.rs` at line 626.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Detached record references and artifacts remain protected. Render minimum data, exclude secrets and sensitive existence signals, respect current qualified approval and retention. A former role or cached decision cannot provide access. For contact reference, disclose only authorized fields for declared purpose with current access status; never expose a protected record through diagnostics or cache presence.

# Integration

~~~text
protected source records and current authorization
   ↓
Contact Reference
   ↓
minimum-necessary personnel sharing
~~~

# Scalability

No semantic limit is imposed on eligible contact reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AccessRevoked`, `PurposeMismatch`, `RetentionRestricted`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `PolicyEdition`, `RetentionStatus`, `DisclosureEvidence`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Previously authorized reviewer loses access after an export is staged. Retry at delivery is denied and reveals no protected record names, counts or private document links. In the contact reference projection verify: Detached record references and artifacts remain protected. No owner state changes when inspecting the result.
