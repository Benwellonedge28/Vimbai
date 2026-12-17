# Batch 113 explicitly specified readiness cases

46 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, scoped sale, stock and financial effect identities, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B113-01-A | [Preserve till observation without inventing stock or posting](../rust/crates/domains/payments/src/pos.rs.md) | Exact takings replay for same terminal yields one observation; stock and ledger remain unchanged. |
| B113-01-B | [Preserve till observation without inventing stock or posting](../rust/crates/domains/payments/src/pos.rs.md) | Legacy inventory reconciliation result zero does not prove a stock scan; protected view shows NotEvaluated. |
| B113-02-A | [Keep payment records non-custodial](../rust/crates/domains/payments/src/lib.rs.md) | A payment observation may be recorded without reducing receivable pending separate approved matched application. |
| B113-02-B | [Keep payment records non-custodial](../rust/crates/domains/payments/src/lib.rs.md) | A requested refund event alone cannot be shown as money sent. |
| B113-03-A | [Verify reported takings separately from receipts](../rust/apps/api-server/tests/pos_http.rs.md) | Observed sale enters takings count under its original terminal once. |
| B113-03-B | [Verify reported takings separately from receipts](../rust/apps/api-server/tests/pos_http.rs.md) | Same observation without independent ledger receipt fails protected posted-sale row. |
| B113-04-A | [Keep queue ingestion and durable posting separate](../rust/apps/api-server/tests/pos_integration_http.rs.md) | Repeat identical batch retains each original observation without duplicate. |
| B113-04-B | [Keep queue ingestion and durable posting separate](../rust/apps/api-server/tests/pos_integration_http.rs.md) | Manual compatibility sync can mark the row but creates no independent evidence of inventory or journal. |
| B113-05-A | [Verify invoice settlement model without claiming movement](../rust/apps/api-server/tests/invoicing_http.rs.md) | Credit fixture USD40 and qualified application USD15 leaves USD25 outstanding. |
| B113-05-B | [Verify invoice settlement model without claiming movement](../rust/apps/api-server/tests/invoicing_http.rs.md) | Observation USD15 without completed qualified application leaves USD40 pending. |
| B113-06-A | [Test read cut and exact coverage, not just response](../rust/apps/api-server/tests/aged_receivables_http.rs.md) | Receipt recorded after selected cut does not reduce earlier due amount. |
| B113-06-B | [Test read cut and exact coverage, not just response](../rust/apps/api-server/tests/aged_receivables_http.rs.md) | Malformed as-of input gives typed no-result, not blank customer balances. |
| B113-07-A | [Show legacy allocation and authoritative application basis distinctly](../rust/crates/domains/accounting/src/aged_receivables.rs.md) | No due date uses invoice date only under pinned compatibility and is labeled. |
| B113-07-B | [Show legacy allocation and authoritative application basis distinctly](../rust/crates/domains/accounting/src/aged_receivables.rs.md) | Unapplied same-customer receipt stays its own credit until accepted application, with no consumption from other customer. |
| B113-08-A | [Distinguish sales variance convention and source proof](../rust/crates/calculations/variance/src/sales.rs.md) | Actual price 6 budget 5 and eligible exact quantity2 gives revenue price variance 2. |
| B113-08-B | [Distinguish sales variance convention and source proof](../rust/crates/calculations/variance/src/sales.rs.md) | Budget contribution basis missing leaves contribution variant NotEvaluated even when price variant is valid. |
| B113-09-A | [Separate issued document and applied payment proofs](../rust/crates/domains/invoicing/src/invoices.rs.md) | Issued USD100 with qualified application USD30 leaves USD70. |
| B113-09-B | [Separate issued document and applied payment proofs](../rust/crates/domains/invoicing/src/invoices.rs.md) | Payment record USD30 without required posting/application evidence leaves qualified AR USD100. |
| B113-10-A | [Preserve original discount rule revision](../rust/crates/domains/invoicing/src/discounts.rs.md) | USD100 less USD10 quote leaves no invoice or AR until issuance. |
| B113-10-B | [Preserve original discount rule revision](../rust/crates/domains/invoicing/src/discounts.rs.md) | Rule expiration later does not change already issued USD90. |
| B113-11-A | [Keep subscription advisory distinct from trade obligation](../rust/crates/domains/invoicing/src/billing.rs.md) | Preview returns amount without changing any issued trade document. |
| B113-11-B | [Keep subscription advisory distinct from trade obligation](../rust/crates/domains/invoicing/src/billing.rs.md) | Equal plan or customer label in another Book does not join boundaries. |
| B113-12-A | [Distinguish AR credit from refund of unapplied funds](../rust/crates/domains/receivables/src/sales_ledger.rs.md) | Credit USD20 on AR100 leaves 80 without a cash receipt. |
| B113-12-B | [Distinguish AR credit from refund of unapplied funds](../rust/crates/domains/receivables/src/sales_ledger.rs.md) | External refund USD10 from unused deposit has no AR effect. |
| B113-13-A | [Track write-off recovery against remaining historic capacity](../rust/crates/domains/receivables/src/bad_debts.rs.md) | Historic write-off30 and eligible recovery10 leaves recovery capacity20 with live AR unchanged. |
| B113-13-B | [Track write-off recovery against remaining historic capacity](../rust/crates/domains/receivables/src/bad_debts.rs.md) | Duplicate external evidence under different operation cannot decrement again. |
| B113-14-A | [Separate reviewed collection risk from booked allowance](../rust/crates/domains/receivables/src/doubtful.rs.md) | Doubtful flag and balance100 with no posting leaves both untouched. |
| B113-14-B | [Separate reviewed collection risk from booked allowance](../rust/crates/domains/receivables/src/doubtful.rs.md) | Subsequent credit20 affects a new review basis80 without rewriting prior published review. |
| B113-15-A | [Prove allowance basis before qualification](../rust/crates/domains/receivables/src/provision.rs.md) | Eligible custom-policy candidate20 with matching qualified journal certifies allowance20. |
| B113-15-B | [Prove allowance basis before qualification](../rust/crates/domains/receivables/src/provision.rs.md) | Default legacy amount20 remains unqualified for custom rule without exact basis receipt. |
| B113-16-A | [Treat default rates as explicit non-authoritative input](../rust/crates/domains/receivables/src/rates.rs.md) | 25 percent of USD80 yields USD20 proposal with no mutation. |
| B113-16-B | [Treat default rates as explicit non-authoritative input](../rust/crates/domains/receivables/src/rates.rs.md) | Legacy fallback not accepted as effective protected policy without binding evidence. |
| B113-17-A | [Bind derived valuation to stock cut](../rust/crates/domains/costing/src/absorption.rs.md) | Three eligible units at USD2.50 gives derived USD7.50. |
| B113-17-B | [Bind derived valuation to stock cut](../rust/crates/domains/costing/src/absorption.rs.md) | Wrong cut for same product remains unqualified without implicit rate substitution. |
| B113-18-A | [Conserve apportioned cost to declared scale](../rust/crates/domains/costing/src/basis_apportionment.rs.md) | Equal basis among three retests conserved exact total and deterministic order. |
| B113-18-B | [Conserve apportioned cost to declared scale](../rust/crates/domains/costing/src/basis_apportionment.rs.md) | All-zero basis returns original cost unallocated, never synthetic centre. |
| B113-19-A | [Reconcile historical components with recorded totals](../rust/crates/domains/costing/src/cost_calculations.rs.md) | Admitted exact components preserve smallest decimal digit. |
| B113-19-B | [Reconcile historical components with recorded totals](../rust/crates/domains/costing/src/cost_calculations.rs.md) | Mismatched historic total stays visible separately and blocks qualified calculation. |
| B113-20-A | [Bind cost line and aggregate to one durable operation](../rust/crates/domains/costing/src/job_costing.rs.md) | Exact retry contributes one cost line and one aggregate effect. |
| B113-20-B | [Bind cost line and aggregate to one durable operation](../rust/crates/domains/costing/src/job_costing.rs.md) | Lost reply resolves matching original receipt or remains Unknown without new charge. |
| B113-21-A | [Keep undefined cost basis distinct from zero](../rust/crates/domains/costing/src/overhead_absorption.rs.md) | USD65 per 8 approved hours yields exact USD8.125/hour. |
| B113-21-B | [Keep undefined cost basis distinct from zero](../rust/crates/domains/costing/src/overhead_absorption.rs.md) | Zero hours returns NoBasis on qualified path and compatibility output preserved. |
| B113-22-A | [Keep margin recommendations advisory](../rust/crates/domains/costing/src/price_reduction.rs.md) | Fractional input stays exact on qualified basis. |
| B113-22-B | [Keep margin recommendations advisory](../rust/crates/domains/costing/src/price_reduction.rs.md) | Nonpositive contribution is impossible break-even, not zero necessary sales. |
| B113-23-A | [Publish cost statement on immutable qualified source cuts](../rust/crates/domains/costing/src/statement.rs.md) | Eligible stocks and purchases reproduce exact gross profit with independent receipts. |
| B113-23-B | [Publish cost statement on immutable qualified source cuts](../rust/crates/domains/costing/src/statement.rs.md) | Identical figure derived from unavailable closing count cannot qualify publication. |
