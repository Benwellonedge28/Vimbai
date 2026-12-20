<!-- Src Evidence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_evidence.rs`, `assessment_evidence.rs`, `assessment_reproduction.rs`, `authority_evidence.rs`, `authority_receipt_verification.rs`, `calculation_evidence.rs`, `determination_reproduction.rs`, `evidence_integrity_binding.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `filing_evidence.rs`, `ledger_reference_verification.rs`, `legislative_evidence.rs`, `rate_evidence.rs`, `relief_evidence.rs`, `return_reproduction.rs`, `rule_version_verification.rs`, `settlement_evidence.rs`, `source_fact_verification.rs`, `tax_evidence.rs`, `taxable_event_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2973.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Expose mapped local interfaces: `adjustment_evidence.rs`, `assessment_evidence.rs`, `assessment_reproduction.rs`, `authority_evidence.rs`, `authority_receipt_verification.rs`, `calculation_evidence.rs`, `determination_reproduction.rs`, `evidence_integrity_binding.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `filing_evidence.rs`, `ledger_reference_verification.rs`, `legislative_evidence.rs`, `rate_evidence.rs`, `relief_evidence.rs`, `return_reproduction.rs`, `rule_version_verification.rs`, `settlement_evidence.rs`, `source_fact_verification.rs`, `tax_evidence.rs`, `taxable_event_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `adjustment_evidence.rs`, `assessment_evidence.rs`, `assessment_reproduction.rs`, `authority_evidence.rs`, `authority_receipt_verification.rs`, `calculation_evidence.rs`, `determination_reproduction.rs`, `evidence_integrity_binding.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `filing_evidence.rs`, `ledger_reference_verification.rs`, `legislative_evidence.rs`, `rate_evidence.rs`, `relief_evidence.rs`, `return_reproduction.rs`, `rule_version_verification.rs`, `settlement_evidence.rs`, `source_fact_verification.rs`, `tax_evidence.rs`, `taxable_event_evidence.rs`, `verification_context.rs`, `verification_receipt.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current scoped approved policy and original evidence
   ↓
Src Evidence interface composition
   ↓
authorized tax controls and review
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An organization has no loaded obligation snapshot. Do not report complete compliance from missing data. A revoked employee cannot retrieve names, taxpayer refs or stored amounts. For this module, compare closure over `adjustment_evidence.rs`, `assessment_evidence.rs`, `assessment_reproduction.rs`, `authority_evidence.rs`, `authority_receipt_verification.rs`, `calculation_evidence.rs`, `determination_reproduction.rs`, `evidence_integrity_binding.rs`, `evidence_manifest.rs`, `evidence_reference.rs`, `filing_evidence.rs`, `ledger_reference_verification.rs`, `legislative_evidence.rs`, `rate_evidence.rs`, `relief_evidence.rs`, `return_reproduction.rs`, `rule_version_verification.rs`, `settlement_evidence.rs`, `source_fact_verification.rs`, `tax_evidence.rs`, `taxable_event_evidence.rs`, `verification_context.rs`, `verification_receipt.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
