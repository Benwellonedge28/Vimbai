# Batch 079 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Independent liability posting | Expense eligibility and durable payable evidence remain independent of settlement. |
| [rust/crates/domains/audit/AUDIT-DESIGN.md](../rust/crates/domains/audit/AUDIT-DESIGN.md) | Evidence and privacy | Audit evidence records decisions with minimal authorized sensitive detail. |
| [rust/crates/domains/banking/BANKING-DESIGN.md](../rust/crates/domains/banking/BANKING-DESIGN.md) | External observation and posted application | External movement observations never directly reduce a payable. |
| [rust/crates/domains/payables/PAYABLES-DESIGN.md](../rust/crates/domains/payables/PAYABLES-DESIGN.md) | Claim capture and adjudication | Version the partial approval lifecycle separately from legacy status updates and summaries. |
| [rust/crates/domains/payments/PAYMENTS-DESIGN.md](../rust/crates/domains/payments/PAYMENTS-DESIGN.md) | External observation and posted application | Reimbursement is non-custodial and cannot invoke outbound payment execution. |
| [rust/crates/domains/payroll/PAYROLL-DESIGN.md](../rust/crates/domains/payroll/PAYROLL-DESIGN.md) | Compatibility and migration | Employee status is not authority to route reimbursement through payroll. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Compatibility and migration | A paged expense summary is not a completeness or settlement assertion. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Independent liability posting | Only durable posting or original-operation resolution qualifies a balance. |
| [rust/crates/platform/books/BOOKS-DESIGN.md](../rust/crates/platform/books/BOOKS-DESIGN.md) | Claim capture and adjudication | Scope employee reimbursement to the paying Book and qualified owner. |
| [rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md](../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) | Evidence and privacy | Bind immutable proof; derive and authorize a redacted rendition separately. |
