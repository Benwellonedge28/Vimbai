# Opening balances and migration cutover

Design-only and synthetic. Acceptance NotRun. [Contracts](BATCH-063-OPERATION-INDEX.md) · [Source trace](BATCH-063-SOURCE-TRACE.md) · [Reconciliation](BATCH-063-RECONCILIATION.md) · [Acceptance](BATCH-063-ACCEPTANCE-METHOD.md).

## Pinned baseline

Accounting's existing opening route validates first-day date, one positive side per line, supported precision, unique chart account, asset/liability/equity class and exact equality. It uses one OPENING reference and reports a difference rather than inventing an adjustment. Supported graph stores use the atomic opening-receipt path through ledger_book with a canonical fingerprint (date, notes and sorted lines) and durable replay; the fallback writes the journal then remembers opening metadata, with no same proof of atomic pairing. Preserve existing routes, error semantics, and account rules, and do not label fallback atomic. Gate the new migration profile on transactional opening receipt capability and independent control evidence. Verify the outer financial authorization and protected period fence separately. The database dump preserves records and explicit edges, not newly inferred relationships; a faithful backend copy is not semantic accounting migration eligibility.

## Source and mapping protocol

Source snapshot is immutable byte digest or source version/cursor manifest, exact scope, extraction dialect/schema, explicit first/last included positions, completeness proof, source owner and confirmation cut. Save every unmodified source artifact under restricted access. Source row identity uses owner scope, native collection and immutable row revision. EconomicFactId joins only authorized alias relationships, never name, date and amount alone. Define OpeningPlan revision from source cut, target chart/currency map, rounding policy, forward boundary, opening rows and optional open-item datasets. Keep currencies and sides explicit using Common Money; blanks and ambiguous rows enter review rather than conversion to zero. Need exact approved face/functional mapping for foreign amounts or block this pilot. Mapping must not introduce revenue/expense accounts or silently allocate residuals. Deduplicate staged import by original identity, expected version and digest; any changed inputs require a different reviewed revision, not an overwrite.

## Synthetic opening and forward activity

| Item | Opening debit USD | Opening credit USD | Required independent evidence |
|---|---:|---:|---|
| Bank control | 100 | 0 | Existing account and same-cut historical opening proof |
| AR control | 25 | 0 | Unique pre-cut open items USD20 and USD5, joined to AR scope |
| AP control | 0 | 40 | Unique pre-cut obligations USD30 and USD10, joined to AP scope |
| Equity | 0 | 85 | Explicit source equity row and approved map; never inferred |
| Total | 125 | 125 | Exact arithmetic **and** complete authoritative lineage |

Removing verified equity leaves USD85 unresolved; do not add equity, suspense, income or expense to make it pass. An independently observed forward USD5 collection, valid AR settlement and posted Accounting evidence produces illustrative Bank USD105/AR USD20. A subsequent independently observed and allocated USD10 supplier payment can then yield Bank USD95/AP USD30. Neither outcome is caused by importing opening. No transaction reissue, invented invoice, synthetic statement line, or retroactive cash activity. Subledger opens are identity-linked analytical controls and cannot post a second opening journal. Nonzero differences and unmatched source rows are explicit unqualified exceptions, not adjustments. A partial or unknown outcome for any required owner blocks active promotion.

## Cutover, replay and backout

Track Staged, Frozen, Validated, ApprovalReady, OpeningAdmitted, Reconciled, Promoted or Halted with exact owner results, cut vector and versioned approvals. Source C0 is inclusive; post-C0 events and destination forward data have explicit assignments that cannot overlap, with stream positions as authoritative rather than timestamp comparison alone. Classify already represented events, genuinely new events and unresolved overlap separately. Disable original source writer for moved scope and read its final fence; publish one target writer generation only after all owner receipts, cursor/sequence coverage and known in-flight operations reconcile. If backend cannot establish exclusive writer and native durable fences, do not activate. Recheck actor, target period fence and candidate digest at durable admission. An admitted journal, projection and activation pointer are distinct facts. If journal committed but subledger failed, leave prior source safe (read-only or fenced as appropriate), destination intake closed, resolve exact original receipts and safely resume qualifying the missing owner. Do not delete committed history or post a fresh opening. Only a separately authorized reversible correction plan in an eligible period can change the effect; preserve old source and target evidence.

## Build sequence and release

1. Characterize opening API and both storage capability branches. Freeze source artifact readers, exact canonical schema and account maps preserving identifiers and historical read views.
2. Implement typed staged reconciliation and source exclusivity proofs. Add native Safe Rust interfaces and Markdown companion per Rust file. Verify malformed amounts, missing equity, duplicate row aliases, independent subledgers and unavailable owner.
3. Connect native Accounting opening and Ledger receipt proof. Exercise close fence, retry after possible commit, confirmed opening with failed subledger, duplicate economic facts across C0 and C1, and true later receipts.
4. Add controlled cutover, private provenance queries and isolated restore. Check actual archive bytes, original relationships/edges, manifest/digest, scope, open items and counters. Rebuild state without calling live sources or sending events to outside services. Verify prior reports separately.
5. Pin CI receipts to exact backend, artifact, fixture and configuration. Check rollback without restoring old writer authority blindly; promotion failure may need paused repair. Keep approved read access and original-id outcomes, no forced cutover or fallback to unqualified paths.
