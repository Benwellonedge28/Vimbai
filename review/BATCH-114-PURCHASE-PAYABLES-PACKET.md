# Batch 114: purchasing and supplier liability handoff

Design only at [pinned Vimbai source](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d). See the [per-file acceptance cases](BATCH-114-EXPLICIT-FIXTURES.md); none was run. The 1,767-source-file register is unchanged. At this pin Purchases and Procurement have domain design documents but no Rust implementation in those directories. This packet uses existing adjacent Assets, Payables and Accounting source as the compatibility floor; it does not present those files as a completed procurement engine.

## Required owner decisions

- **Purchase authorization** records approved intent, supplier identity, line revision, currency and requested/priced quantity. It does not establish receipt, invoice or liability. On cancellation preserve evidence and release only separately qualified reservations.
- **Custody and receipt** record physically received quantities and disposition, with explicit mismatch or quarantine. A document, price or stock valuation does not prove physical custody. Commission a capital asset under an independent decision and preserve source acquisition evidence after full depreciation.
- **Vendor bill and accounting** tie a stable bill/line to exact native amount and explicitly qualified Book-currency carrying rate, current chart and period. An unapproved discrepancy stays staged; no guess from same total or shared label. Ledger Services commits durable accounting evidence once.
- **Payment observation and application** are distinct. Vimbai does not transfer money. An eligible external observation may be matched to a cash leg and independently applied to one or more declared obligations within remaining capacities. Retain unapplied supplier credit and never silently net other supplier/Book values. A supplier credit changes the obligation only after its own qualified effect, without implying cash or physical return.
- **Ageing, cut and correction** use asynchronous paths safely: preserve original due date and any explicitly labeled fallback, source snapshots, and already closed or published data. If event outcome is unknown, resolve exact original operation instead of issuing another. Verify immutable postings and original rate basis independently of report arithmetic.

### Two explicit workflows for implementation

1. **Cutoff:** P1 estimate90 has no supplier tax or cash effect. P2 verified reversal90 plus separately admitted bill100 produces P2 incremental before-tax expense10 and supplier liability100 on the declared example basis. Late invoice receipt alone is not an eligible reversal. If period closes first, retain prior history, stop changed effects and surface pending review; no posting into stale period.
2. **Partial payment:** Eligible original USD100 payable. Observing USD30 outside Vimbai leaves USD100 owed in the protected view. Matching independent posted cash and the authorized USD30 bill application leaves USD70. Exact retry yields the same application and no extra USD30 effect. Pending cash, expense approval or bank match alone does not qualify AP reduction.

Current repository shapes, exception behavior and older reports remain compatibility paths. Synthetic fixtures must assert exact units, scoped IDs, original operation identities and independent effects. Do not present modeled, preview or documentary output as a commitment or movement of money. No real data, external sends, or runtime execution.
