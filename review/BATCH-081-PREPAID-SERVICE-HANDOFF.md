# Batch 081: prepaid-service release and cancellation

Design only, NotRun. Single paying Book, ordinary non-tax fixture, same-currency USD. This slice does not handle stock advances, service delivered on credit, customer deposits, or initiating payments. It follows Batch 080 without altering its accrued-liability design.

## Worked fixture

USD100 left the business through a separate outside transaction. Its verified original journal F1 has Dr Prepaid Service Asset100 / Cr Cash100 and qualifying cash evidence. Onboarding this schedule links F1 and must not credit cash again. For P1/P2/P3 allocate exactly 10,000 cents using equal weights. Each gets 3,333, with the extra cent assigned to the earliest period: USD33.34, USD33.33 and USD33.33. Posted releases P1 and P2 each debit Service Expense and credit Prepaid Service Asset for their own exact amounts. At the same qualified cut, cumulative expense66.67, remaining asset33.33, no release cash legs.

- **Continuation:** eligible P3 release posts33.33. Expense totals100, prepaid asset0, cash unchanged by release.
- **Cancellation before P3:** stop the future proposal only, preserve USD33.33 posted carrying value under disposition review. A notice alone is not loss, receivable or cash.
- **Refund right:** if independently approved and durably posted, Dr Refund Receivable33.33 / Cr Prepaid33.33. External bank credit observation does not clear receivable. Qualified posted application Dr Cash / Cr Refund Receivable may occur only if cash was not already posted; otherwise use the matching scoped clearing counterpart. If a qualified direct receivable clearing already exists, bind it without another entry. No initiations or transfers.
- **No recoverable right:** only independent evidence showing no probable service or approved recovery basis, Accounting policy, and a qualified disposition receipt allow Dr Loss/Expense / Cr Prepaid. Do not automatically write off at cancellation. Do not run refund and write-off for the same remaining slice.

## Authority and readiness

Accounting owns schedule interpretation, open-period policy and journal intent. Calculations owns exact allocation, not posting. Ledger Services owns durable journal mutation and receipts, Ledger Core validates exact legs, and the bank or payment observation is a separate evidence source. Payables may reference a vendor document but cannot release or settle the prepaid asset. Automation proposes eligible work; authorization and service qualification still gate commits. Claim and posting identities are stable in the Book and finance policy scope. Use native atomic concurrency and Safe Rust only; require a contract companion for every changed Rust file.

The opted-in release uses a shared resource key (Book, prepaid asset, slice) to serialize release and cancellation, with current period check and verified receipts under the durability owner. Unknown never authorizes a new ID or reversal. Read models separate scheduled/unreleased, currently eligible, durably released, and carry value. Rollback changes routing, not historic financial effects.

## Observed pinned source

Accounting prepayment allocates equal Money weights at scale two, with comments specifying the earliest-month remainder. It uses last day of covered period for release dating. The atomic branch checks existing journal evidence before considering new posting; an interrupted legacy release may lack a receipt or marker. The fallback consults released periods and updates metadata separately after journal work. Preserve legacy path and archived amounts. The new verified profile does not inherit an assumption that a legacy marker or matching total proves the source journal. Cancellation, disposition and independently qualified refund branches described here are proposals, not assertions of current support.
