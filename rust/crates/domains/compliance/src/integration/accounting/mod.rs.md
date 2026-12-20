<!-- Src Integration Accounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_assessment_reference.rs`, `accounting_compliance_evidence.rs`, `accounting_compliance_request.rs`, `accounting_framework_reference.rs`, `disclosure_evidence.rs`, `financial_statement_reference.rs`. The pinned owner design declares `src/integration/accounting/mod.rs` at line 2324.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Source owners retain mutations and decisions. An acknowledgement, signal, attachment, checksum, formula or amount agreement cannot independently qualify another owner's facts, coverage or effects. Current audience approval gates each read. Expose mapped local interfaces: `accounting_assessment_reference.rs`, `accounting_compliance_evidence.rs`, `accounting_compliance_request.rs`, `accounting_framework_reference.rs`, `disclosure_evidence.rs`, `financial_statement_reference.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `accounting_assessment_reference.rs`, `accounting_compliance_evidence.rs`, `accounting_compliance_request.rs`, `accounting_framework_reference.rs`, `disclosure_evidence.rs`, `financial_statement_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified owner evidence and approved source scope
   ↓
Src Integration Accounting interface composition
   ↓
scoped independent control assessment
~~~

# Scalability

No semantic limit is imposed on eligible integration / accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `ReceiptMismatch`, `AssuranceUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `Scope`, `SubjectRef`, `Edition`, `OwnerReceipt`, `EvidenceCoverage`, `PolicyRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valid event indicates an Accounting request but no committed receipt. An assessment displays pending evidence, not a posted transaction or passed control. For this module, compare closure over `accounting_assessment_reference.rs`, `accounting_compliance_evidence.rs`, `accounting_compliance_request.rs`, `accounting_framework_reference.rs`, `disclosure_evidence.rs`, `financial_statement_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
