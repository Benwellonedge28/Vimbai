# Receivables aging, partial write-off, and independent recovery

Synthetic design-only, not accounting, collections or legal advice. No outreach, postings or movement. Acceptance NotRun. [Contracts](BATCH-073-OPERATION-INDEX.md) · [Source trace](BATCH-073-SOURCE-TRACE.md) · [Reconciliations](BATCH-073-RECONCILIATION.md) · [Acceptance](BATCH-073-ACCEPTANCE-METHOD.md).

## Current source and compatibility

Pinned Accounting aged receivables has named-document then oldest eligible receipt allocation, overdue date fallback to invoice date with expressed evidence, and a dated view excluding void/cancelled invoices. The pilot requires explicitly qualified dates for aged buckets (Unaged when absent) without changing the legacy fallback. Receivables doubtful debtor/rates preserve fixed grades and rate defaults and only escalation during calculation; those are observed program behavior, not authoritative current risk models or rates. Accounting doubtful-debt journal takes stated allowance target, posts delta only, and rejects no-change. Legacy Accounting direct bad-debt write-off debits Bad Debts and credits AR; debtor/day reference and fiscal protection are retained as existing behavior. The pilot never calls that direct path on top of an allowance-adjusted write-off. Legacy Receivables recovery stores debt and its own recovery journal-shaped record and tests completion against total written-off amount; not independent cash proof or a Ledger Services receipt. Preserve historical shapes and results as compatibility, including preserving existing records whose eligibility cannot be reconstructed.

## Typed authority and candidates

Source AR item identity: tenant, Book, customer, invoice and open item/pool ID, explicit CurrencyId, due date evidence, immutable invoice face, currently qualified gross carrying amount and owner revision. Aging buckets are disjoint under named policy and same compatible owner/ledger cut, preserving unsettled and disputed facts without changing carrying values. An allowance estimate has model/policy revision, period cut, source judgments, intended amount and approval, with posted allowance proven separately. An invoice-linked permitted allocation share is distinct from unassigned pooled capacity. No implicit transfer of allowance between receivables. Write-off decision holds scoped amount, objective internal policy evidence, immutable source cut and authorized journal candidate. Gross AR never changes merely from estimation or approval; require qualifying Accounting, durable Ledger and owner application evidence before certifying combined result. Keep local outcomes distinct if asynchronously applied. A write-off is not a declaration of legal forgiveness or outreach approval.

Record exact Common Money and explicit sign. Each command holds scoped OperationId, semantic digest, expected OpenItem/Allowance revisions, current policy/period fence and evidence references. Subledger admission must fence relevant exact capacities, allocate scoped economic evidence once and persist outcome with event/outbox in durable transaction. New candidate and admitted evidence do not share identity unless exact replay. Concurrent cash application and write-off cannot both consume the same prior capacity. Resolve unknown with original key, digest and current access; never recreate work or use other owner path. Native Safe Rust and per-source Markdown companion required on implementation. Reversal carries protected proof and eligible-period authorization, never deletes past operations.

## Exact synthetic fixtures

| Cut | Action with qualifying evidence | Gross AR USD | Posted allowance USD | Net carrying USD | Recovery observation |
|---|---|---:|---:|---:|---|
| C0 | Independently recognized invoice | 100 | 0 | 100 | None |
| C1 | Independently approved and posted allowance | 100 | 20 | 80 | None |
| C2 | Authorized, posted and applied partial write-off USD30 | 70 | 0 | 70 | None |
| C3 | Independently observed and attributed recovery USD5 against written-off slice | 70 | 0 | 70 | Qualified cash observation USD5; prior written-off amount 30, non-recovered slice 25 |

Synthetic journal proposals only: C1 Dr loss expense USD20 / Cr allowance USD20. C2 Dr eligible allocated allowance USD20, Dr additional loss USD10 / Cr AR USD30, with both postings and proof of remaining allowance reconciled. This policy-specific example cannot consume allowance already allocated elsewhere or assume a new direct charge USD30 on top of previously recognized reserve without corresponding treatment. C3 may qualify Dr Bank USD5 / Cr an approved recovery account after independent Accounting classification and eligible period; no default account, not an automatic journal, and does not reopen the live invoice. If instead cash belongs to live open AR, require separate scoped allocation and mark remaining prior write-off un-recovered; never consume the bank credit both ways. Use as-if and qualified actual views separately; showing the synthetic recovery is not assurance of collection or deductibility.

## Implementation ticket order

1. Snapshot aging fallback, legacy grades/provision inputs, direct write-off and recovery behaviors. Preserve old route outcomes and source references; new capability is distinct and never dual-writes.
2. Build exact scoped estimate, approved and posted allowance types, and protected write-off policy checks. Verify missing due date, disputed invoice, reserve capacity and zero movement branches.
3. Add explicit AR/Accounting/Ledger correlation and separate period fences. Simulate same-item cash and write-off races, reserve reuse, posted-then-unknown response and partial owner lag. Do not promote report admission on missing proof.
4. Attach independent Banking recovery and eligible written-off slice allocation. Verify ambiguous same-value credit, over-recovery, independently reversed credit and stale actor scope. No automatic collections, cash movement or journal.
5. Produce frame-by-frame reporting with issued cuts immutable, qualified owner proofs and private exports. Qualify restore from actual bytes and explicit source relationships, with external send and execution disabled. Release only based on exact backend, build, fixture and observed receipts; skipped stages are NotRun. Safe pause stops new writes while preserving authorized prior history and outcome lookup.
