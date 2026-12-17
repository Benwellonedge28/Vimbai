# Batch 092 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Independent receivable journal | Credit sale recognition does not imply cash, and repayments do not re-recognize revenue. |
| [rust/crates/domains/audit/AUDIT-DESIGN.md](../rust/crates/domains/audit/AUDIT-DESIGN.md) | Scoped same-cut views | Preserve original terms, independent payment evidence, disputed states and correction lineage. |
| [rust/crates/domains/banking/BANKING-DESIGN.md](../rust/crates/domains/banking/BANKING-DESIGN.md) | Outside evidence and applied repayments | External payment observation including cleared status is separate from owner allocation and posting. |
| [rust/crates/domains/invoicing/INVOICING-DESIGN.md](../rust/crates/domains/invoicing/INVOICING-DESIGN.md) | Agreed sale terms | Preserve legacy paid response while distinguishing it from a verified durable receivable application. |
| [rust/crates/domains/payments/PAYMENTS-DESIGN.md](../rust/crates/domains/payments/PAYMENTS-DESIGN.md) | Disputes and corrections | Trade credit recording never initiates funds movement, automated collections or customer contact. |
| [rust/crates/domains/receivables/RECEIVABLES-DESIGN.md](../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) | Independent receivable journal | Model USD40, USD25 and zero on separate durable recognition and application receipts. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Scoped same-cut views | Scope statements and derive actual open amounts from comparable exact journal cuts. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Outside evidence and applied repayments | Guard payment allocation and receipt against duplicate cash and competing capacity. |
| [rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md](../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) | Agreed sale terms | Trade credit terms require scoped consent and independent recognition rather than an offline or payment status. |
| [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md](../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) | Disputes and corrections | Offline terms or payment hints remain provisional and cannot establish debt or apply funds. |
