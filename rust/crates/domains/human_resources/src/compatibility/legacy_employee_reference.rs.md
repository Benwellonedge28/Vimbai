<!-- Compatibility / legacy employee reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy employee reference contract for Human Resources `compatibility`. Planned target `src/compatibility/legacy_employee_reference.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3566. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Preserve exact original values, employee/plan IDs, time basis, historical coverage and all authoritative receipts. Reject ambiguous duration units, mismatched owner links and unknown IDs even with equal totals; leave old readers/writers qualified until controlled cutover. Legacy employee reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
pinned legacy payroll and HR evidence
   ↓
Compatibility / legacy employee reference
   ↓
approved migration gate
~~~

# Scalability

No semantic limit is imposed on eligible legacy employee reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `MigrationBlocked`, `UnknownUnit`, `IdentityUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `LegacyId`, `Scope`, `SourceEdition`, `ExactOriginalValue`, `UnitBasis`, `MappingEdition`, `Cutoff`, `VerificationState`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: Legacy employee reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Denied or repeated input cannot create a second owner receipt.
