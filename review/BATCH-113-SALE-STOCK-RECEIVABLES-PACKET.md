# Batch 113: sales, stock and receivables implementation handoff

Design only at [pinned Vimbai source](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d). Review in conjunction with the [per-file acceptance cases](BATCH-113-EXPLICIT-FIXTURES.md). None ran. This packet deepens existing contracts; cumulative unique file coverage remains 1,767.

## Separate each owner effect

| Effect | Owner and required evidence |
|---|---|
| Sale observation | POS/approved capture: original Book, terminal/device and operation identity, source event kind and exact amount. |
| Invoice obligation | Invoicing/Receivables: issued document revision, exact due, counterparty, original scope and age basis. |
| Stock movement | Inventory: product/lot, location, quantity/unit, prior revision and admitted movement receipt. Sale metadata is not a stock movement. |
| Cost allocation | Costing: named method, original layer or qualified rate, quantity/accounting basis and immutable allocation evidence. Cash taken does not measure COGS. |
| Payment/refund observation | Payments: recorded external transaction/reference and direction only; platform does not initiate or hold money. |
| Journal effect | Accounting interprets, Ledger Core validates and Ledger Services commits once at supported period fence. Matching obligations or stock labels are not proof of posting. |
| Reports | Reporting/Accounting: scope and cut plus matching independent owner effects; displayed labels never grant new authority. |

## Required ordering and uncertainty

An offline draft changes none of these owner states. At independently authorized admission, freeze tender and sale evidence and choose cash or credit profile explicitly. If required stock and journal effects cannot commit together on the supported profile, expose separate states and withheld dependent claims until independent receipts qualify. Never compensate by deleting the original record. Product alias, displayed name and mutable current price must not reassign a historical line or recalculate its original sale/cost basis. When a transport response vanishes, query the same owner operation and exact original scoped digest; bounded retries do not invent new sales, movements, payments, or posts.

A return has its own admitted identity and stable original sale line linkage. Validate unreturned cumulative quantity, exact value and remaining eligibility. Hold/no restock and sellable stock are separate observed disposition decisions. A credit memo, actual external refund observation, application and stock restoration are separate events and may occur in different periods. Maintain immutable prior liability/receivable, compensation and presentation history.

### Synthetic end-to-end oracle

Sale USD12.34 of two eligible units from original FIFO layers USD2.50 and USD3.25: only independent revenue and cost receipts justify COGS USD5.75 and gross margin USD6.59. A qualified partial USD6.17 return, independently permitted to recover the USD3.25 layer, leaves net revenue USD6.17, retained cost USD2.50 and gross margin USD3.67. Before that independent stock/cost decision, the system may show a credited return or pending inspection separately, but cannot restore the quota, cash, cost or margin automatically. For an independent credit sale USD40, observing external USD15 does not change the obligation; qualified applied USD15 leaves USD25.

Preserve current POS status/zero-discrepancy compatibility without treating it as tested reconciliation. Synthetic fixture tests should assert exact cents and currency, Book scope, operation identity, effect count and each owner receipt. No real data, money movement, runtime execution, repository edit, or PR.

**Repository scope finding.** At the pinned cut, the Catalogue and Inventory domain directories contain design documents but no Rust source directory. Their amendments are proposed interface and ownership rules, not an inventory or catalogue engine implementation. The present Costing and POS files are not substitutes for a generally implemented Inventory/Catalogue engine. No synthetic source paths were added to the coverage count.
