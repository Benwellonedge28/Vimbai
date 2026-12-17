# Fiscal close, late adjustments and immutable report editions

Design only, synthetic and NotRun. [Operations](BATCH-061-OPERATION-INDEX.md) · [Source trace](BATCH-061-SOURCE-TRACE.md) · [Reconciliations](BATCH-061-RECONCILIATION.md) · [Acceptance](BATCH-061-ACCEPTANCE-METHOD.md).

## Repository compatibility

At the pinned commit, Accounting period helpers validate month/date, Book scope, reason and chronology and preserve prior close history on reopen. The legacy listing's open_from is derived from the newest active closed month; it is not proof that all earlier months are closed. The Security period authorizer binds the canonical command, action and resource to Book policy evidence; its guard is not close or posting proof. The protected-period adapter models canonical guarded transitions and validates stored result hash, operation, Book and period on replay. Reuse those authorities and inspect each supported backend's journal/fence transaction before allowing a new release. A helper check or signed policy decision alone does not prove that a concurrent journal cannot race the close. Invoicing's report facade can return generated or active without producing an artifact or schedule; neither label proves issue. Preserve all old read shapes and historical dates. Do not route around a closed period through unprotected or retired paths.

## Owner model and contracts

A PeriodKey consists of tenant, Book, ledger, calendar version and PeriodId with half-open business dates and explicit calendar mapping. Accounting's close coordinator owns checklist and exceptions, not Ledger integrity. Ledger Services owns posted entries and operation results, backed by the authoritative journal write fence. Security owns policy decision. Each subledger certifies its own inclusion cut and Financial Reporting owns issue references. A proposed CloseIntent includes scope, ExpectedPeriodEpoch, scoped operation identity and digest, policy revision, frozen ChecklistDigest, required/control owner receipts, PostingHead, and close decision. Structural state is Open, SoftFrozen (optional policy), Closed or ReopenedRestricted with next monotonic epoch. Soft freeze pauses routine intake but cannot be called hard close. A protected command is scoped with separately fresh Security evidence; version mismatch, stale read, missing owner evidence and still-unknown in-flight operations do not silently pass.

Freeze ledger head and sufficient monotonically identified owner cuts with closed inclusion bounds and compatible application watermarks. Verify debits and credits per ledger/currency basis, opening continuity, stable account mapping, and exact control differences for Bank, AR, AP, inventory, assets, payroll, accrual and clearing as required by profile. A missing owner response differs from signed no-activity. Accept only explicitly eligible exceptions with amount, owner, rationale, authority and disclosure, never a missing mandatory invariant. Keep every reviewed vector and predecessor. No implied payment, stock adjustment or financial completion from numeric equality.

## Concurrent close and outcome recovery

Store period epoch, scoped journal head, close receipt, and outcome identity in an atomically ordered store boundary compatible with journal append. Either a competing append committed before the new fence and is represented in the qualified cut, or it is refused/requalified under the new epoch; it may not commit unseen. If the head changes during qualification, require a fresh checklist or verified equivalent immutable cut. Supported protections must apply to every active mutating route, bulk import, device replay and recovery; no fallback bypass. Durable compare-and-set or transactional backend lock per period is required; process-only mutex or queue arrival does not span nodes. Native Safe Rust at new interfaces; every implementation source receives a companion contract. Preserve result before delivery; timeout first resolves the original scope, key and digest, and later re-reads current access for disclosure. Unknown cannot be treated as abort for close or retry.

## Exact late-fact and report fixture

| Cut | Operation | Expected |
|---|---|---|
| C1 | Review certificates, close P1 and independently issue approved R1 | Immutable P1 head and R1 bytes/issued digest |
| C2 | Receive independently qualified USD12 expense fact, economic date P1, noted in P2 | Candidate only; no posting or cash effect |
| C3A | Adopt routine eligible P2 adjustment under configured policy | Debit expense USD12 and credit accrued payable USD12 only after Ledger admission; P1 and R1 unchanged |
| C3B | Instead, separately permit bounded P1 amendment in a new epoch, then reclose | Only named entries admitted; issue R2 against new cut if approved; retain R1 bytes and link |
| C4 | Attempt both A and B for same expense | Block duplicate economic effect; if change of accounting route is approved, require independent compensating proof before replacement |

C3A and C3B are synthetic alternative branches, not simultaneous actions. Classify by source identity and correction family across periods; a period change does not mint another expense. Distinguish economic, recorded, posting and issue dates. A disclosure alongside R1 about later events does not change R1. If issued R1 is withdrawn, preserve artifact and separate withdrawal record. R2 does not imply external distribution. Scope immutable artifacts by Book, report series, edition, cut hash, render template revision, artifact byte digest and separate issue decision. Re-rendering can be diagnostic, but the published edition's exact bytes are authoritative for its issue record.

## Implementation work packages

1. Preserve date validation, active-period listing, response distinctions, protected guards, and historical close evidence. Inventory bypass candidates as compatibility risks only; verify backend transactions and all permitted ingestion routes.
2. Implement authoritative close owner manifest and versioned state; prove controlled bank and subledger cuts, explicit nil activity, owner lag and mandatory blockers.
3. Wire atomic serialization of close and commit; gate concurrent append, stale retries, interrupted response, reclose and immutable historical epochs. Fence restored or stale writers by a new generation.
4. Add correction workflow and report issuance. Check exact monetary arithmetic, effective/posting separation, exclusive correction routing, scoped R1 and R2 retrieval, compare/diff, and old clients that only expose legacy fields. No money movement, exports to outsiders, or silent downstream writes.
5. Qualify isolated restore from actual archive bytes, owner vectors and applied result identities; keep archive evidence independent from live mutation. CI acceptance is per source/artifact/backend. Pausing the feature preserves locks, prior editions and authorized read or unknown-outcome lookup; fail closed if transaction support cannot be established.
