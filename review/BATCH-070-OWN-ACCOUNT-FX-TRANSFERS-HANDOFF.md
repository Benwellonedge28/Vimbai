# Own-account cross-currency transfer reconciliation

Design-only, synthetic, acceptance NotRun. No exchange, payment, bank action, external message or posting performed. [Contracts](BATCH-070-OPERATION-INDEX.md) · [Source trace](BATCH-070-SOURCE-TRACE.md) · [Reconciled designs](BATCH-070-RECONCILIATION.md) · [Acceptance](BATCH-070-ACCEPTANCE-METHOD.md).

## Existing source behavior to preserve

Treasury's pinned cash-management transfer reads two Book-visible stored accounts, validates source minimum, applies the same amount to stored debit and credit balances via separate update calls, and records completed with a currency field defaulting to USD. It does not validate and apply two different native currency legs as an outward exchange instruction. A caller-visible completed row is not actual bank execution or a matched account pair; do not invoke this path in the observational pilot. Keep its compatibility output and historical meanings. The pinned Treasury foreign-exchange route has fixed USD-base table values, decimal text and unknown-currency rejection, not authenticated historical or executed-rate evidence. Accounting's period-end FX restatement owns a distinct purpose and must not be used as transfer reconciliation. Banking and Accounting reconciliation have separate existing matching lanes; compatible lines and separate scope checks are required before admitting new pair conclusions.

## Evidence shape and scope

This pilot is one Book with two distinct owned accounts whose ownership at both independent cuts is explicitly qualified. Native account and currency roles remain in view. State with fields: source observed (debit, native line/currency/amount, version, value and recorded times), destination observed (credit same schema), external provider fact if any, qualified pair, approved applied/measurement-rate proof, explicitly itemized fee, correction evidence, and separate Accounting proposal and Ledger posting receipt. Quote, request, provider success and Bank proof are not interchangeable. Use stable source owners, native statement IDs, economic transfer reference, and approved pairing edges; matching amount, party label or timestamps alone is insufficient. Explicitly cap each leg's attributed capacity; splits require conserved native components and separately scoped authority. Expiry of expected arrival is an unresolved attention state, not a default loss, failed payment, statutory treatment, or retry.

Approved rate carries base and quote units, exact numerator/denominator, book scope, effective and recorded cuts, owner approval and measurement purpose. Retain raw statement data and rates; using observed principal and destination amounts to derive a diagnostic implied rate does not qualify it for accounting. Use exact Common Money, rational rate handling and named rounding boundaries where relevant. Keep distinct originated and functional values. No direct operations against a payment system are defined or allowed by this handoff.

## Synthetic fixture and Accounting boundary

| Cut | Independent source | Independent destination | Qualified conclusion |
|---|---|---|---|
| C0 | Quote USD120 principal and expected fee2 | Expected EUR100 | Estimate only |
| C1 | Actual USD122 debit, scoped principal USD120 and independently itemized fee USD2 | Missing | Observed debit; destination pending |
| C2 | Same original USD122 native debit | Actual EUR100 credit, approved basis 6/5 USD per EUR | USD120 functional credit; zero matched principal difference in fixture; net observed functional cash change −USD2 |

In C1, one native debit contains two itemized components. Never create a second USD2 debit. A provider fee on a separate bank line needs its own independent source proof, not both an embedded and independent use. If component evidence absent in C2, USD2 remains unexplained (not a presumed expense, spread, FX gain/loss, or liability). If destination observed EUR99, retain real partial receipt and unresolved remainder. No earnings, sale, invoice settlement or withdrawal classification merely because a credit is present. Separately classify FX effects only after Accounting has qualified the actual carrying basis and measurement policy.

Synthetic provisional Accounting plan under an explicitly approved basis: confirmed source stage Dr transfer clearing USD120, Dr qualified fees USD2, Cr USD bank USD122; confirmed destination stage Dr EUR bank EUR100 with functional USD120, Cr clearing USD120. These candidates are valid only if mapped accounts, Book carrying basis, evidence, permissions and fiscal cut qualify. If using a single combined planned entry instead, enforce exclusivity with staged entries and deduplicate economic components; no separate combining entry on top of posted stages. Matching does not certify posting. Ledger Services owns durable receipts; outcomes that timed out may be Unknown. A source return, destination debit reversal and fee reimbursement are independent linked observations and must not generate other cash movements or rewrite previous statements.

## Implementation order and gates

1. Characterize legacy Treasury and Banking routes/DTOs; no behavior or price table replacement. Add observational capability with explicitly separate typed native amounts.
2. Implement versioned ingest and correlation with stable account and Book evidence, native IDs, scope-specific canonical digests, atomic allocation caps and same-key outcome replay. Native Safe Rust, durable version fencing rather than mutex-only or queue timing; one Markdown contract per new Rust source.
3. Wire qualified valuation and component evidence to private reports and independent Accounting proposals, not to Treasury transfer commands. Test gross/fee split, asymmetric timing, partial credits, opposite polarity and foreign ownership.
4. Qualify staged vs combined journal exclusivity under explicit fiscal scope. Simulate unknown outcomes, later independently observed reversals, and restoration of actual archive bytes with both owner cuts, scope and stable results. No re-execution in restore.
5. Record evidence per CI backend/run and exact fixture revision. Skipped remains NotRun. Safe pause closes new pairing while preserving histories and original lookup; never fall back to arithmetic-only execution.
