<!-- Src Integration Accounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capitalisation_assessment_request.rs`, `component_derecognition_reference.rs`, `financial_commitment_receipt.rs`, `maintenance_expense_evidence.rs`, `provision_reference.rs`, `reconciliation.rs`. The pinned owner design declares `src/integration/accounting/mod.rs` at line 2495.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `capitalisation_assessment_request.rs`, `component_derecognition_reference.rs`, `financial_commitment_receipt.rs`, `maintenance_expense_evidence.rs`, `provision_reference.rs`, `reconciliation.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Verify the declared composition of these previously qualified child contracts: `capitalisation_assessment_request.rs`, `component_derecognition_reference.rs`, `financial_commitment_receipt.rs`, `maintenance_expense_evidence.rs`, `provision_reference.rs`, `reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Accounting evidence or scoped Maintenance request
   ↓
Src Integration Accounting interface composition
   ↓
Accounting public port or authorized Maintenance reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by operation ID plus confirmed source revision rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying port and schema version, tenant/Book, operation ID, evidence kind, source revision and qualified outcome, Accounting record ID and effective edition where supplied. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Lost downstream reply and wrong evidence. Dispatch one permitted operation with a frozen scope and simulate a lost reply following independently durable receipt. Recover through lookup using original operation ID, with no second business effect. Reject cross-Book or changed-payload receipts and distinguish accepted intake, owner outcome and posted financial evidence. Run the same envelope tests against every integration namespace without implying a backend passed. For this module, compare closure over `capitalisation_assessment_request.rs`, `component_derecognition_reference.rs`, `financial_commitment_receipt.rs`, `maintenance_expense_evidence.rs`, `provision_reference.rs`, `reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
