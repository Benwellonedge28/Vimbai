# Source reconciliation — batch 006

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 2,000 characters of each listed source, including module documentation. Findings are preliminary; full bodies, tests and upstream contracts remain to be inspected.

| Source | Preservation and correction requirement | Acceptance |
|---|---|---|
| `ledger_book.rs` | Inspect actual writes and kernel contracts; retain legacy verification via authoritative ledger migration, not a second ledger. | Legacy and exact entries verify; only committed entries contribute. |
| `bookkeeping.rs` | Resolve accounts by policy; preserve vouchers and working papers; correct capital treatment with explicit migration. | Unknown category fails explicitly; capital movements remain included. |
| `subsidiary_journals.rs` | Use semantic mappings; review tax recognition against applicable policy; preserve atomic document/posting linkage. | Custom chart works; collected agency tax not revenue; retry produces one posting. |
| `depreciation.rs` | Preserve reuse; verify calculation authority upstream; accept versioned charge evidence. | Repeated charge cannot post twice. |
| `accruals.rs` | Reuse allocation capability where available; retain recognition timing and reversals. | Parts conserve total; reversal linked to original. |
| `revenue_recognition.rs` | Require supported allocation policy and conserved total; retain historical results with versioned correction. | Mixed prices reject or resolve explicitly; allocation sums exactly. |
| `facts.rs` | Keep legacy adapter; introduce extensible fact schema and treatment resolution. | Unknown consumer with registered fact succeeds; unsupported fact fails explicitly. |
| `chart.rs` | Keep templates as data; allow new templates without engine edits. | Custom template seeds idempotently. |
| `payroll.rs` | Consume payroll facts and policy mappings; preserve deduction breakdown. | Posting reconciles to run; no rate recomputation. |
| `company_accounting.rs` | Verify ownership and tax contracts; retain accounting equity treatment; use authoritative rates and precision. | Different authorized rates work; no duplicate shareholder record. |
| `departments.rs` | Consume costing and workforce facts; no invented inputs; preserve accounting allocation result. | Actual headcount weights and inclusion rules respected. |
| `standards.rs` | Verify common/regulatory catalogue authority; unknown evidence indeterminate; preserve versioned history. | Missing evidence never passes; old assessment reproducible. |
| `ifrs_reports.rs` | Extensible statement semantics and provenance; reporting owns rendering. | New statement definition works; unsupported evidence flagged. |
| `periods.rs` | Use common calendar and authoritative posting guard; support arbitrary configured periods. | Statements available without closing; protected period rejects posting. |
| `year_end_close.rs` | Preserve optional close policy; verify snapshot and ledger idempotency; no close prerequisite for reporting. | Repeat close has one effect; reports work before close. |
| `exchange.rs` | Use semantic account roles; preserve realized/unrealized distinction. | Renamed account retains correct treatment. |
| `fx_revaluation.rs` | Reuse shared FX capability; verify rate provenance and policy timing. | Missing rate fails; exact difference reproducible. |
| `fx_settlement.rs` | Retain common reuse; explicit typed side and legacy compatibility. | Unknown side rejected in new contract; payable and receivable reconcile. |

## Batch 007 — remaining 25 modules

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 1,100 characters of each named source, not full bodies. Proposed corrections require upstream contract and test verification. No code changed. Preserve historical outputs using versioned migration; never duplicate common, calculations, ledger or domain authority.

| Source | Requirement | Acceptance |
|---|---|---|
| `aged_payables.rs` | Preserve as-of settlement, credits and unreadable dates; consume authoritative payable facts. | Explicit settlement and residual reconcile to ledger. |
| `aged_receivables.rs` | Preserve due-date ageing, credits and receipt matching; consume receivable facts. | Partial receipt and overpayment remain visible. |
| `ageing.rs` | Replace fixed bands with versioned policy; reuse common dates. | Custom bands cover every overdue day exactly once. |
| `bad_debts.rs` | Preserve write-off and reversal; use obligation identity rather than debtor/day alone. | Two distinct debts on same day remain distinct; retry is idempotent. |
| `doubtful_debts.rs` | Preserve allowance delta separate from write-off; consume authoritative impairment estimates. | Increase and decrease reconcile without extinguishing debt. |
| `balance_sheet.rs` | Remove denominator floor in new contract; retain legacy results; verify ratio owner. | Zero denominator explicitly undefined. |
| `bank_reconciliation.rs` | Preserve posted-only matching and unmatched proof; consume banking evidence. | Unmatched items explain difference exactly. |
| `cash_flow.rs` | Preserve immutable statements; avoid float conversion at exact money boundary. | Large decimal round trip exact. |
| `cash_flow_schedule.rs` | Include initial investment under versioned corrected policy; delegate reusable computation. | Initial outflow counted once; legacy output reproducible. |
| `cashbook.rs` | Replace USD special case with functional currency policy; reconcile status and balance semantics. | Non-USD book and pending entry tested. |
| `trading_account.rs` | Preserve trading statement semantics; verify reusable margin calculation owner. | Zero sales and cost components explicit. |
| `fund_accounting.rs` | Distinguish opening balance, current cash and net assets; avoid second fund register. | Receipts and expenses reconcile to ledger. |
| `intercompany.rs` | Require reciprocal parties, currency or authorized conversion, transaction identity and unique match. | Same-direction and cross-currency equal numbers cannot auto-match. |
| `measures.rs` | Preserve data-driven measures; delegate generic calculation and query execution. | New measure without consumer code; provenance retained. |
| `progress.rs` | Preserve arbitrary day windows and provisional disclosure; extend to supported instants. | Reports before close; comparable windows and pending counts. |
| `find.rs` | Replace fixed fifty-hit cap with resource policy and cursor; preserve book scope. | All authorized hits reachable without leakage. |
| `document_currency.rs` | Preserve original currency and rate evidence; reuse common currency and authoritative rates. | Missing rate rejected; original and functional values traceable. |
| `fx_balances.rs` | Preserve unmatched settlements and disclosed proportional allocation; verify shared allocation. | Unmatched receipt never silently applied. |
| `expenses.rs` | Preserve tax-inclusive treatment and atomic cash/ledger linkage; consume tax facts. | Tax split and cash effect reconcile. |
| `opening_balances.rs` | Preserve balanced once-only opening and reversal; delegate posting integrity. | Retry one effect; imbalance rejected. |
| `stock_adjustments.rs` | Consume inventory count and valuation facts; accounting owns recognition only. | Shortage and surplus traceable to count. |
| `suspense.rs` | Reject unknown correction types in new contract; preserve legacy historical interpretation. | Unsupported type no posting. |
| `tax.rs` | Preserve ledger-derived totals; use semantic tax roles rather than name heuristics. | Renaming account does not change treatment. |
| `tax_ledger.rs` | Preserve running movements and payment posting; no independent ledger. | Opening plus movements equals closing. |
| `taxes.rs` | Preserve dated rates and dependency order; verify taxation/regulatory authority; reject cycles. | Historical rate reproducible; cyclic order rejected. |
