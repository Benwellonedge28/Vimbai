# Batch 090 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Independent accounting corrections | Keep revenue credit, cost recovery and external refund application independently qualified and independently posted. |
| [rust/crates/domains/audit/AUDIT-DESIGN.md](../rust/crates/domains/audit/AUDIT-DESIGN.md) | Comparable snapshots and legacy preservation | Retain signed lineage across original sale, issue, custody, credit, cost recovery and refund application. |
| [rust/crates/domains/catalogue/CATALOGUE-DESIGN.md](../rust/crates/domains/catalogue/CATALOGUE-DESIGN.md) | Refund and cost basis | Preserve original unit allocation and prohibit replacing original credited consideration with current price. |
| [rust/crates/domains/costing/COSTING-DESIGN.md](../rust/crates/domains/costing/COSTING-DESIGN.md) | Refund and cost basis | Use verified original allocation for eligible recovery; do not assume all returned units are saleable. |
| [rust/crates/domains/inventory/INVENTORY-DESIGN.md](../rust/crates/domains/inventory/INVENTORY-DESIGN.md) | Physical receipt and disposition | Distinguish physical returned custody, quarantine, saleable stock restoration and original issue correction. |
| [rust/crates/domains/payments/PAYMENTS-DESIGN.md](../rust/crates/domains/payments/PAYMENTS-DESIGN.md) | Outside refund and approved application | Prohibit payout initiation and duplicate cash effects; external observation alone cannot settle refund payable. |
| [rust/crates/domains/receivables/RECEIVABLES-DESIGN.md](../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) | Outside refund and approved application | Do not repurpose the legacy debtor refund movement to settle a cash-sale refund payable. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Comparable snapshots and legacy preservation | Publish USD3.67 successor margin only on comparable qualified corrections; preserve original USD6.59. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Independent accounting corrections | Replay each independently authorized journal under its original operation and period fence. |
| [rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md](../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) | Physical receipt and disposition | Keep partial return separately authorized and outside the first offline local capture and admission profile. |
