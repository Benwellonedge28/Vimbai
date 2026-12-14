# Accounting domain boundary — revision 27

Source: `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Continuation retrieval reached the end; 51,626 returned characters. Evidence extraction focused on mathematical boundaries; exhaustive semantic review and source equivalence remain pending.

The Accounting design explicitly permits deterministic interim schedule adjustments without requiring a physical ledger posting every second. It also requires authorised payroll results and forbids duplicating ledger-core responsibilities.

| Capability | Calculations disposition | Acceptance condition |
|---|---|---|
| Interim accrual schedules | Compose canonical date and financial math functions only where unique | Same inputs produce same result; no implicit clock; distinguish projected from posted values |
| Recognition and derecognition | Exclude | Caller supplies approved recognition inputs; no policy selection |
| Consolidation and elimination | Retain only unique numerical kernels pending equivalence | Explicit ownership proportions and elimination amounts; no autonomous journal creation |
| Financial statement aggregation | Delegate generic aggregation; retain unique formula only with evidence | No account classification, report presentation or authoritative balance reconstruction |
| Payroll accounting | Consume approved numerical inputs only | No employee administration, payroll processing or payment initiation |
| Lease and provision measurement | Delegate canonical valuation and financial math; isolate residual formula if proven | Explicit assumptions, dates, rounding and model version |
| Pension roll-forward | Compare both existing packages against Actuarial and Pensions | No deletion before equivalence and compatibility tests |

## Verification gates

Test arbitrary as-of dates, zero rates, leap dates, negative adjustments, rounding residuals, repeated inputs and missing assumptions. Distinguish schedule projections from committed ledger balances in caller-owned metadata. Do not read the ledger, persist state, interpret standards, select accounting policies or emit postings inside pure kernels. Missing canonical APIs block migration rather than justify duplicate implementations.

OVL-059, 070, 071, 072, 073, 077, 079, 080, 148–154 and 210 remain open. No implementation or deletion is authorised by this checkpoint. Common, Domains and Ledger Core are frozen.
