# Batch 089 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/adapters/database/DATABASE-DESIGN.md](../rust/crates/adapters/database/DATABASE-DESIGN.md) | Atomic Inventory issue | Use native atomic layer and receipt persistence; competitor and unknown outcomes preserve original identities. |
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Independent accounting and reporting | Revenue and COGS need independent approved classification and durable proof, with no repeated fulfilment. |
| [rust/crates/domains/catalogue/CATALOGUE-DESIGN.md](../rust/crates/domains/catalogue/CATALOGUE-DESIGN.md) | Pinned draft, hold and fulfilment | Pin sale offer/item/unit revisions; catalogue amount does not prove layer cost or quantity. |
| [rust/crates/domains/costing/COSTING-DESIGN.md](../rust/crates/domains/costing/COSTING-DESIGN.md) | Exact FIFO cost evidence | Qualify USD5.75 from independent source layer evidence; pricing alone cannot establish cost. |
| [rust/crates/domains/inventory/INVENTORY-DESIGN.md](../rust/crates/domains/inventory/INVENTORY-DESIGN.md) | Atomic Inventory issue | Only one authorized atomic Inventory issue consumes qualified stock after separate fulfilment. |
| [rust/crates/domains/inventory/docs/VALUATION.md](../rust/crates/domains/inventory/docs/VALUATION.md) | Exact FIFO cost evidence | Use pinned exact FIFO allocation and distinguish legacy floating-point calculation from authoritative cost. |
| [rust/crates/domains/payments/PAYMENTS-DESIGN.md](../rust/crates/domains/payments/PAYMENTS-DESIGN.md) | Returns, compatibility and release | Preserve observational POS reconciliation behavior without interpreting it as a qualified inventory comparison. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Returns, compatibility and release | Render gross-margin amount only at comparable qualified posted cuts, never as net profit. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Independent accounting and reporting | Ledger receipt reflects approved exact intent and cannot repeat inventory consumption. |
| [rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md](../rust/crates/platform/books/docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md) | Pinned draft, hold and fulfilment | Inventory-enabled fulfilment is separately opted in, not part of the initial offline draft profile. |
