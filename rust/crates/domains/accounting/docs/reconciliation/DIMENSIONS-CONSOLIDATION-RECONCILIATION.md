# Dimensions Consolidation Reconciliation

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 1,100 characters of each named source, not full bodies. Proposed corrections require upstream contract and test verification. No code changed. Preserve historical outputs using versioned migration; never duplicate common, calculations, ledger or domain authority.

| Source | Reconciliation requirement | Acceptance test |
|---|---|---|
| `fund_accounting.rs` | Distinguish opening balance, current cash and net assets; avoid second fund register. | Receipts and expenses reconcile to ledger. |
| `intercompany.rs` | Require reciprocal parties, currency or authorized conversion, transaction identity and unique match. | Same-direction and cross-currency equal numbers cannot auto-match. |
| `measures.rs` | Preserve data-driven measures; delegate generic calculation and query execution. | New measure without consumer code; provenance retained. |
| `progress.rs` | Preserve arbitrary day windows and provisional disclosure; extend to supported instants. | Reports before close; comparable windows and pending counts. |
| `find.rs` | Replace fixed fifty-hit cap with resource policy and cursor; preserve book scope. | All authorized hits reachable without leakage. |
