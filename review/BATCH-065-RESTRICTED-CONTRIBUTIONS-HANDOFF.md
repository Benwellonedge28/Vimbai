# Community Book restricted contributions

Synthetic design and implementation handoff. Acceptance NotRun. No real transfers, donor communications, legal characterization, reporting filings or tax conclusions. [Operation contracts](BATCH-065-OPERATION-INDEX.md) · [Source trace](BATCH-065-SOURCE-TRACE.md) · [Reconciliations](BATCH-065-RECONCILIATION.md) · [Acceptance](BATCH-065-ACCEPTANCE-METHOD.md).

## Pinned capabilities and boundaries

The pinned NPO donation route stores a Book-scoped NPO_DONATION with normalized exact amount and refuses zero, without independently matching a bank receipt there. The legacy NPO fund module starts with initial balance and updates its own balance/classified totals; permanently restricted and endowment kinds restrict ordinary transactions in that code. The separate Accounting fund service retains its initial balance while deriving income/expenses and net assets from transactions. Preserve these distinct legacy read behaviors and fund types. Neither mechanism by itself certifies a donor-assigned receipt, current purpose eligibility, or durable Ledger effect. Do not mirror one event into both stores as two economic movements. Document fund IDs require explicit mappings if a new Community projection references old NPO or Accounting records. The reporting facade's generated response is not a produced or issued acknowledgment. Legacy dashboards and route outputs remain distinguishable from independently qualified new evidence.

## Proposed authority and storage

Use Community Book only as an eligible configurable consumer; the NPO contribution domain owns pledge and attribution lifecycle independently of Book label. Scope includes tenant, Book, FundId, currency and eligible project/purpose. Source-owned stable identities: DonorAlias (or explicit anonymous basis), PledgeId, BankCreditId, AttributionId, RestrictionRevisionId, UseId and optional AcknowledgmentArtifactId. Bank and payments each supply observational facts; Book controls access, Budgeting independent budget authority, Accounting owns recognition and fiscal choice, Ledger Services owns durable commitment and Reporting/Documents own issued artifacts. A contribution nor a restricted balance commands a transfer or determines legal or tax treatment.

Pledge and term revisions retain raw evidence, supported exact Money, effective and observed times, purpose rules and semantic digests. Represent no match, unresolved purpose, independently received, attributed, reserved and used separately. Each allocation binds qualified receipt and pledge revisions, and cannot exceed either receipt or pledge capacity. For contributor funds without pledge, separate explicit classification decides eligibility; never create a fake pledge. Purpose grants and release authority require independently scoped approvals, checking the current restriction revision at execution. Restriction expiry routes to review, not automatic release, even if unobligated funds remain. Contractor/supplier, recipient or purpose identity cannot be inferred from amount or description.

An operation has scoped identity, semantic digest, expected owner revisions and evidence refs. Atomically persist versioned grant, receipt allocation or use decision plus owner receipt and outbox in the owning store boundary; if the invariant needs multiple keys, require atomic fencing across them. Native Safe Rust concurrency, never wall-clock last-write-wins. A correction links original event and new signed evidence. Lost replies resolve original operation and current authorized read access, never create a new allocation by resubmission. A bank reversal is an independently observed event and does not reclassify or refund by itself.

## Synthetic exact fixture and variants

| Cut | Observed/admitted result | Pledge total | Matched receipt | Pledge unmet | Qualified restricted use | Restriction balance | Holds | Eligible available |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| C0 | USD100 pledge, no receipt | 100 | 0 | 100 | 0 | 0 | 0 | 0 |
| C1 | Independent USD70 credit qualified and attributed to F1 | 100 | 70 | 30 | 0 | 70 | 0 | 70 |
| C2 | Qualified USD25 reservation for eligible purpose, use not yet admitted | 100 | 70 | 30 | 0 | 70 | 25 | 45 |
| C3 | Separately qualified eligible USD25 use consumes the hold | 100 | 70 | 30 | 25 | 45 | 0 | 45 |

Values are USD, exact; in this fixture restriction balance = admitted contributions less qualified use (no other approved amendments), eligibility headroom = that balance minus eligible holds. C2 and C3 available are equal but used and remaining are not equal. USD30 unmet is not part of any cash-backed fund availability; recognized pledge or contribution classifications are not assumed. USD45 is an analytical restriction balance, not evidence of a bank account balance, control of cash, or unrestricted resources. For an original matched USD70 later independently reversed by USD60 after USD25 qualified use, independently corrected receipt support is USD10 and shortfall USD15: show deficit, pause new restricted use, retain original cut and do not automatically recover money, cancel earlier uses or draw from general funds.

A scoped acknowledged receipt may say USD70 received and, if warranted, separately USD100 pledged. Neither a draft nor approved artifact proves it was sent or tax-deductible. Reports show certified or pending cuts explicitly, preserve privacy for donor aliases and anonymous identities, and include immutable predecessor records upon correction.

## Ticket sequence and gates

1. Snapshot legacy NPO, fund-accounting, Budgeting and Documents behavior. Confirm separate balances, status and ownership, and design a scoped migration map that never promotes labels to evidence.
2. Implement exact restricted ledger-independent projection and typed scope/permissions. Test compatible/unpermitted purposes, concurrent holds and conversions and reversal shortfall. New Rust files need individual Markdown companions.
3. Bind bank evidence and NPO pledge/receipt attribution without creating automatic journals, transfers, or cross-Book joins. Define separate Accounting classification and posting interfaces and verify eligibility and fiscal fences. Run C0–C3 with independent owner receipts and explicit no-mutation assertions.
4. Implement data-minimized acknowledgment and donation reporting, offline drafts and original-id replay. Avoid private donor metadata in logs. Verify archived actual bytes, cut vectors, raw restrictions and issued artifacts in isolation with outbound integrations disabled.
5. Qualify on exact revision and target backend. Compatibility, durable concurrency, data isolation, and restore all have separate evidence. Skipped CI is NotRun. Disabling the pilot must preserve authorized historical reads and original outcomes without redirecting writes through older endpoints.
