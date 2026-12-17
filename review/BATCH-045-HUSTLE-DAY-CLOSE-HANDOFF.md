# Hustle Book: first day-close and correction implementation handoff

**Proposed / NotRun.** Build on the [first offline sale handoff](BATCH-044-HUSTLE-FIRST-HANDOFF.md), not on a claim that feature already ships. This packet specifies a daily operating close; it is not a mandatory fiscal-period lock, a tax filing, cash custody, or authorization to refund/transfer money. Scope of this visit is design only.

## One auditable synthetic day

Use already enrolled Book H1, tenant T1, verified device generation 7, day D in a configured Book time zone, stock item P with immutable pack/offer revision, and separate source cuts per owner. All USD amounts below use exact two-place presentation with canonical Money; no binary floating-point carries. The ZWG observation below remains a different basket.

| Admitted owner input | Exact USD or stock witness |
|---|---|
| Opening cash, physical count and prior accepted cut | USD 20.00 opening balance, P opening 10 each |
| Accepted sale S01 | 3 each at USD 4.00, tender USD 12.00 observed and qualified |
| Linked return R01 | 1 saleable each accepted by stock owner; independently observed cash out USD 4.00, recognized sales return authority checked separately |
| Expense E01 | Verified eligible expense USD 2.50, separately observed cash paid within D; no settlement or ledger implication from digitized receipt alone |
| Spoilage SP01 | Qualified exact quantity adjustment -1 each, reason and witness; separate costing/Accounting outcomes |
| Closing drawer observation | USD 25.00 physically counted; status can be disagreed or pending independently from accepted sales |
| Independent currency bucket | ZWG 6.00 opening plus ZWG 5.00 accepted cash sale; ZWG 11.00 expected. No consolidated USD value absent qualified conversion and approved report policy. |

Derived controls at the agreed cut: expected USD cash **25.50** (20.00 + 12.00 − 4.00 − 2.50), observed 25.00, signed cash variance **−0.50** (observed minus expected). Saleable position **7 each** (10 − 3 + 1 − 1). Sales net after separately qualified return **USD 8.00**. If the admitted cost layer provides USD 1.50 per each, sale cost 4.50 less linked return cost 1.50 yields total recognized—or explicitly qualified analytical—cost of sales 3.00; display **USD 5.00 gross margin only** if named sales/cost-recognition semantics and coverage align. Spoilage and drawer shortage remain separate evidence, never deducted from reported gross margin or automatically posted. The packet does not define taxable profit, a journal mapping, automatic writeoff, or permission to label either pending observation as settled.

## Exact build sequence

| Ticket | Narrow change and acceptance |
|---|---|
| H45-01 Day and scope basis | Books supplies stable tenant/Book association and accepted zone/boundary policy. Bind the day as half-open [start, end), separate effective occurrence from recorded date, from accepted cut and from view time. Synthetic sale exactly at end belongs to the next day under this profile, even if recorded while prior day still appears in the UI. |
| H45-02 Read scoped source frontier | Collect independently authorized sale/tender, receipt, stock, costing and optional Accounting frontiers. Mark per source Complete, Partial, Unknown or Excluded-by-profile. Schema-shaped result does not prove source completeness. |
| H45-03 Cash/stock proposal | Compose editable local day review using canonical Money and exact Units. Display counted vs expected separately per currency; an unacknowledged cash or stock change is pending and shows original references. |
| H45-04 Close command admission | Require scope, current operator role, exact preview digest, expected close generation, applicable proof checklist, and explicit handling plan for discrepancies. Same original digest/key resolves once; different digest under prior key conflicts. No financial-period lock or transfer API invocation from close. |
| H45-05 Finalized snapshot | Verify owner-scoped inputs and live generation, then publish one immutable day revision and its independent close receipt—only under a profile with owner-qualified atomicity. Otherwise keep reviewed/blocked and never portray partial snapshots as finalized. |
| H45-06 Distribution and reporting | Generate stored output for the exact closed-day snapshot only under qualified Reporting/Documents custody, then optionally stage a separately owner-approved read/share intent. A request returning generated/status or a delivery ACK does not prove a verified artifact reached anyone. |
| H45-07 Correction and late evidence | Preserve original closed revision. Stage authorized correction after current evidence review, linking prior identity and owner intent. A later effective/recorded item appears in a named later revision or exception, not silently injected into the prior report. Accounting posts only under separate admitted original recognition or correction intent. |
| H45-08 Restore and regression | Simulate crash and restart before commit, after owner commit but before reply, and on reconnect after grant revocation. Verify identical original operation pointers, compare before/after authoritative readbacks, and verify no second close, refund, cash journal or stock mutation. Report raw status and profile/coverage. |

## Reconciled legacy boundaries

- [Pinned Rust Reporting facade](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/reports.rs#L4) explicitly produces report-shaped responses without producing artifacts or scheduling work. Preserve published compatibility where qualified, but do not use it as the archive, delivery schedule, or proof of a report. Proposed reporting activation needs actual committed Document/Reporting witness.
- [Pinned POS ingest](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs#L224) is a source of scoped observation semantics. It does not authorize payout, stock adoption, cash settlement or Ledger effects.
- [Pinned Flutter remote Book creation test](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart#L39) stays compatible. Existing enrolled local data may support a preview; accepted authoritative close and Book creation have independently qualified authorities.
- Existing Accounting period operations, Ledger state, and Workflows release remain separate. A day close is an operational snapshot, not permission to close/reopen an accounting period or record new recognized movements.

Start with [the acceptance register](BATCH-045-OPERATION-INDEX.md); all cases are synthetic and unexecuted.
