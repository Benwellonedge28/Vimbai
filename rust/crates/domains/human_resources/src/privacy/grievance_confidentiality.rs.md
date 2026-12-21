<!-- Privacy / grievance confidentiality; planned design only, no implementation claimed. -->

# Ownership

This file owns the grievance confidentiality contract for Human Resources `privacy`. Planned target `src/privacy/grievance_confidentiality.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3468. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Detached record references and artifacts remain protected. Render minimum data, exclude secrets and sensitive existence signals, respect current qualified approval and retention. A former role or cached decision cannot provide access. For grievance confidentiality, disclose only authorized fields for declared purpose with current access status; never expose a protected record through diagnostics or cache presence. References to workers or eligibility are opaque synthetic IDs in fixtures; do not copy private source fields. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
protected source records and current authorization
   ↓
Privacy / grievance confidentiality
   ↓
minimum-necessary personnel sharing
~~~

# Scalability

No semantic limit is imposed on eligible grievance confidentiality inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AccessRevoked`, `PurposeMismatch`, `RetentionRestricted`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `PolicyEdition`, `RetentionStatus`, `DisclosureEvidence`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: For grievance confidentiality, disclose only authorized fields for declared purpose with current access status; never expose a protected record through diagnostics or cache presence. Denied or repeated input cannot create a second owner receipt.
