# Payroll corrections: implementation handoff

Synthetic product design, acceptance NotRun. No real employee data, legal rates, filing, remittance, bank instructions or external delivery. [Contracts](BATCH-058-OPERATION-INDEX.md) · [Source trace](BATCH-058-SOURCE-TRACE.md) · [Reconciliation](BATCH-058-RECONCILIATION.md) · [Acceptance method](BATCH-058-ACCEPTANCE-METHOD.md).

## What the pinned code establishes

At the verified repository commit, the Payroll crate root declares the benefits module. That module handles Book-scoped plans, enrollment and leave; it restricts plan and leave types, rejects duplicate enrollment, computes carried leave balances with exact quantities, and uses JSON numbers in legacy answers for selected fields. Neither obtaining an enrollment nor seeing a leave balance establishes a payroll earning or a deduction. Do not extend those existing routes to silently perform payroll runs. The new run and correction paths are proposed, not verified features of that crate. Preserve legacy DTOs and keep a separate pilot capability. Accounting periods, Ledger Services state, payment observations, documents and backup metadata are individually source-traced; none alone establishes payroll completion.

## Design ABI and state

A PayrollScope consists of tenant, Book, employer, pay group, employee and employment version where relevant. RunKey includes scope, PayPeriodId and kind. A unique, stable RunId identifies a regular run; corrections have separate CorrectionIds linked to the original and prior valid correction chain. A sealed snapshot includes effective dates, roster version, approved source evidence, exact signed component lines, configured synthetic formula revision, currency/rounding policy, totals, explicit missing states and digest. Distinguish Payroll effective date, approval recorded date, payout observation date and Accounting posting date.

A new typed command supplies scope, version/capability, OperationId, normalized semantic digest, expected revision, proof references and policy epoch. Approval binds to a frozen revision and exact amount, with authorized maker/checker separation where configured. State transitions: Draft to Frozen, Frozen to Approved with scoped decision, or Draft/Frozen to cancelled before approval with retained evidence. Approved immutable. A correction is another Draft/Frozen/Approved chain. Payslip artifact, Accounting plan, Ledger posted, bank observation, qualified payout allocation and hypothetical deduction remittance each have separate durable status. An approval action cannot set any of those statuses through a local boolean. Authentication and current authorization precede even original-result lookup.

Persistent keys: sealed payroll run per scope/key, immutable revisions and component line IDs, correction source identity and sequence, outcome by scoped operation/digest, event/outbox by stable event ID, restricted evidence vault by scoped reference. On approval compare version, authorization epoch, scope and evidence digests, then atomically write sealed transition, result and durable outbox. Use native Safe Rust concurrency and backend-supported version fences; no process-only lock as proof across executors. No duplicate approval if two workers race at the same version; a later corrective action links the winning revision instead of overwriting it.

## Exact fixture and independent settlement

| Snapshot | Gross USD | Configured deduction USD | Net USD | Evidence |
|---|---:|---:|---:|---|
| Approved original | 1000 | 150 | 850 | Sealed payroll approval only |
| Approved additive correction | +100 | +20 | +80 | Linked successor, independent approval |
| Corrected aggregate view | 1100 | 170 | 930 | Derived reporting cut, not a second run or payout |

Synthetic account mapping only: if the separately authorized Accounting plan recognizes the original, debit expense USD1000, credit configured deduction liability USD150 and credit net pay liability USD850. The approved additive correction can support a new plan for USD100, USD20 and USD80 respectively in an eligible period. Do not post USD1100 again over the original. Ledger Services owns durable outcomes. Accounting can reduce net pay liabilities only via a separately qualified settlement plan and its owner evidence; corresponding external bank lines must be independently observed, not created here. USD850 and USD80 observed debits can allocate independently to matching liabilities. A USD930 aggregate needs a qualified roster and capped allocation edges, not just numeric equality. A missing USD80 observation leaves the correction unconfirmed, even when the revised statement is available and original USD850 is already allocated. No employee payment proves deduction remittance. Negative delta, fees, returns and payout recalls have separate review/oracles and never trigger automatic recovery.

## Employee privacy and older history

Employee-only artifact views are scoped to one authorized identity; current employer-scope access, reviewer and restricted export rights are separate grants. Use minimal opaque references in outbox and logs, and authorize each signed delivery link at read time or issue short-lived scoped proofs with revocation enforcement. Keep the original payslip bytes and amendment relationship protected; publication is not an external send. Return only a safe denial without salary or employment existence details across scopes. Deploy verified synthetic fixtures, never personnel rows copied from production. Imported history is preserved with stable aliases and classified as historical/unqualified until evidence review; a legacy paid label, exact totals or unsigned PDF cannot acquire stronger status by migration.

## Implementation ticket sequence

1. Inspect and snapshot benefit routes and API consumers; preserve enrollment and leave tests, DTO shapes and legacy IDs. Add separate capability and Safe Rust per-file Markdown companions; never count unimplemented routes as covered.
2. Implement scoped sealed run, correction and exact invariants. Verify original and delta replay, parallel approval, duplicate corrected input, unknown result and hidden precision cases.
3. Link authoritatively scoped Accounting plan, fiscal fence and Ledger result. Stop if existing data cannot map exact carrying identity; do not reopen a period. Verify balanced proposals and distinct committed IDs.
4. Link independent bank observation, pay-item matching, restricted payslip and role-minimized reporting. Gate ambiguous matching, out-of-scope employee, effective-period vs payment dates and pre-debit states.
5. Verify offline recovery and release. Offline drafts stay provisional; authorization is renewed on reconnect. Restore archive bytes plus cut vector and owner outcomes in isolation, keep no outbound hooks, and verify no duplicate correction, effect or expired grant. CI qualifications refer to exact inputs and state; skipped jobs remain unverified. Feature disable freezes new writes but retains protected queries and original identity resolution.
