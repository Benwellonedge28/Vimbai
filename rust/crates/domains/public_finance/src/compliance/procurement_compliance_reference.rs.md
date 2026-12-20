<!-- Procurement Compliance Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the procurement compliance reference contract for Public Finance `compliance`. Planned target `src/compliance/procurement_compliance_reference.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 3699. No Rust crate exists here at this pin. The pinned owner design declares `src/compliance/procurement_compliance_reference.rs` at line 3699.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Inspection references and controls do not prove independent assurance; signed approval, economic occurrence, current authorization and ledger commitment require separate evidence. No legal determination implied by conformance reporting. Use the versioned qualified procurement compliance reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
authorized oversight and source evidence
   ↓
Procurement Compliance Reference
   ↓
independent audit and scrutiny review
~~~

# Scalability

No semantic limit is imposed on eligible procurement compliance reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CoverageUnproved`, `ReceiptMismatch`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `MandateRef`, `Scope`, `SourceRevision`, `ControlRef`, `ApprovalReceipt`, `PostingReceipt`, `CoverageStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An appropriation approval is recorded but no durable spending receipt exists. Oversight records approved authority and unverified posting separately; a valid source attachment does not prove a complete trail. File-specific assertion: Inspection references and controls do not prove independent assurance; signed approval, economic occurrence, current authorization and ledger commitment require separate evidence. Use synthetic typed records only; verify no owner mutation is inferred from this result.
