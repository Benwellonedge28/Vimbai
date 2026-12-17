# Batch 091 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Separate protected posting branches | Use independent approved payer branch and prevent duplicate cash credits. |
| [rust/crates/domains/banking/BANKING-DESIGN.md](../rust/crates/domains/banking/BANKING-DESIGN.md) | Funding evidence and classification | Payment evidence requires account, direction and scoped matching, not amount equality. |
| [rust/crates/domains/equity/EQUITY-DESIGN.md](../rust/crates/domains/equity/EQUITY-DESIGN.md) | Funding evidence and classification | Owner contribution and owner draw require explicitly qualified entity, owner and policy; no default mapping. |
| [rust/crates/domains/payables/PAYABLES-DESIGN.md](../rust/crates/domains/payables/PAYABLES-DESIGN.md) | Same-cut views and compatibility | Preserve employee claim workflow and keep owner funding and mixed-use receipt classification distinct. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Same-cut views and compatibility | Report business expenses, owner financing classification and cash separately under access policy and same-cut evidence. |
| [rust/crates/domains/taxation/TAXATION-DESIGN.md](../rust/crates/domains/taxation/TAXATION-DESIGN.md) | Original receipt and exact allocation | Retain exact evidence but do not infer tax qualification or jurisdictional treatment from the product profile. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Separate protected posting branches | Post one exact balanced owner journal only after scope and period qualify, and resolve unknown original effects. |
| [rust/crates/platform/books/BOOKS-DESIGN.md](../rust/crates/platform/books/BOOKS-DESIGN.md) | Disclosure and private lines | No automatic movement between Personal and Hustle Book history, data or authority. |
| [rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md](../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) | Original receipt and exact allocation | Mixed merchant purchase conserves exact cents and never treats private spend as business cost by default. |
| [rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md](../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) | Disclosure and private lines | Private components and identifiers stay protected through derivative views and exports. |
