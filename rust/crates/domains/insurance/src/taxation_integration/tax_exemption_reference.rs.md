<!-- Tax Exemption Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax exemption reference contract for Insurance `taxation_integration`. The pinned owner design declares `src/taxation_integration/tax_exemption_reference.rs` at line 1019.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Independently qualify disclosure, recognition, posting and delivery; prohibit inferred authorization or fabricated compliance status. For tax exemption reference, pin the taxation integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
authorized business facts and signed-off policy references
   ↓
Tax Exemption Reference evidence boundary
   ↓
scoped reporting and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible tax exemption reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `UnverifiedEffect`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_edition`, `disclosure_scope`, `approval_ref`, `recognition_candidate_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A report is assembled but approval is withheld: it cannot be published or transmitted; a report totals snapshot cannot prove a Ledger Services receipt. At the tax exemption reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Linked reference or upstream status does not advance a downstream state without its owner evidence. Compare source result, not an inferred write.
