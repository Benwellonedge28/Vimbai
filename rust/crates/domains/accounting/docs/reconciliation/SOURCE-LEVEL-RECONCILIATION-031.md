# Source reconciliation 031
Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575. First 5000 characters per file; not full-body or caller verification.

## Receivables and payables
- aged_receivables.rs (481609d9dd466a7333b7026d89965cd94612cc61): invoice and receipt reads each capped at 5000; default date newest readable document; unreadable invoice increments count and is excluded from aged rows. Preserve disclosed fallback date, separate credits, explicit allocation and historical views. Require complete snapshot or explicit incomplete outcome. Do not infer posted status merely from nonvoid status.
- aged_payables.rs (3fef8e2e869429c3f90879d161bd04042d398a0d): same retrieval cap; open_bills shared with fact engine; unreadable dates skipped in this helper; explicit reference matching permits absent vendor. Require unique scoped obligation identity, currency and authoritative settlement evidence. FIFO only under approved allocation policy; unmatched amounts remain unapplied. Preserve shared reader semantics without rebuilding operational obligation registers.

## Bank reconciliation
- bank_reconciliation.rs (eb83d71b98381be1e63e58aeea4a8fe6acb7a002): date helper checks syntax only; positive amounts and explicit sides validated. Documented one-to-one matching prefers reference then date. Preserve unexplained residuals and matching evidence; delegate calendar validity to Common and matching mechanics to Ledger Services. Ambiguous candidates require resolution, not arbitrary selection. Accounting owns treatment of fees, interest, timing differences and corrections. No automatic posting from match alone.

## Bookkeeping
- bookkeeping.rs (983a9285e96cae8dc042f0d7b786034143fca058): listing cap 2000 before filters. Opening comments document fixed petty cash accounts 1001/6600, unchanged imprest balance, omitted reconciliation adjustments, capital movements ignored absent profit/loss, control balances before entry, missing cash-bank contra effects. Preserve working papers, statements of affairs, single-entry conversion and shared profit estimation. Resolve chart purposes without numeric defaults; derive cash balances from committed effects; distinguish pre/post entry balance; include contributions and withdrawals independently of profit; require evidence for conversion, never invent missing balances. Historical results remain versioned, corrections explicit.

## Integration gates
Receivables/Payables own operational obligations; Accounting owns recognition and financial presentation; Ledger Services owns reconciliation and snapshot queries; Ledger Core owns financial integrity; adapter owns atomic persistence. Common and Calculations design contracts only; no upstream source inspection or changes. No new consumer-specific dependency. All proposed changes require caller inventory, full source review and regression execution.
