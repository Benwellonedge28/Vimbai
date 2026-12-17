# Batch 041 implementation sequence and preservation checks

Design only. All acceptance cases are NotRun. This batch closes the path inventory recorded in Batch 040, and adds architecture sheets for Invoicing, Payments and Cache. Closure here means every named document in that input inventory now has a draft at its exact path. It does not mean the whole repository has qualified designs or implementation. Use [Batch 040 work rules](BATCH-040-IMPLEMENTATION-GATES.md) for baseline characterization, conservative failure, and enablement gates.

## Consumer integration order

1. **API and Gateway.** Qualify exact route method, legacy alias, representation, authorization, refusal class and forwarding by original route profile. Keep protocol adapters free of money/ledger policy. Target-only routes stay disabled. HTTP fixture observation and application-owner receipt remain separate.
2. **Database and Integrations.** Use a provider-agnostic semantic contract but qualify each actual store/provider separately. Do not replay on timeout. Recover original scope, operation, semantic digest and outcome through the owning resolver; no proof means Unknown after possible effect. External observations are facts about an external source, not automatically adopted business state.
3. **Inventory, Invoicing and Payments.** Target Inventory is not yet registered as a standalone implementation. Stock, issued commercial documents, externally observed payment, invoice application and ledger commitment are independent outcomes. Preserve existing record owners until explicit fenced cutover on complete identity/history/currency/receipt equivalence. The design authorizes no payment initiation or custody.
4. **Cache.** Characterize existing expiry, published representation and explicit miss behavior before adding new permitted stale profiles. Cache-only writes must not change any business or authority record. Bind generations and qualify content, freshness and current disclosure separately.

## Concrete preservation scenarios

### Invoice issuance and payment observation

Pin a synthetic Book, a customer present in that Book, currency USD, exact invoice amount 10.00, and a known invoice number. Characterize how the existing invoice endpoints create, read, reject the same number, and apply the explicitly provided update fields. The target immutable-issue design must not silently remove a supported legacy edit; an approved phased migration redirects corrections to a linked record while preserving the original history and lookup.

Issue once under an admitted target profile. After possible owner commit, drop the transport result and resolve the original identity without submitting a new issue or allocating another number. Independently ingest a synthetic POS payment observation of 4.00 under its external reference. Verify no funds are transferred and do not change the invoice merely because the POS operation answered. After separately authorized commercial application and qualified evidence, verify exact outstanding 6.00 under the named cutoff. Replaying the same observation does not reduce the balance twice. An Accounting/ledger receipt is checked independently; in its absence, never assert that the invoice, payment or adjustment has been posted.

### Exact Stock and Cache continuity

Read 10 authorized usable units at cut C. Stage exact issue of 3 with stock scope, expected revision and original identity. Force refusal before owning publication and use independent authorized readback: 10 remains visible, no partial movement, no acknowledgment that stock was issued. Repeat as a qualified other test case, producing 7 once and a single immutable movement. Preserve existing read-only legacy stock-like records through the target planning phase; the migration target may not become another active writer on the same stock.

For the current Cache read contract use a synthetic cache record whose explicit expiry corresponds to time 110 and stable Book scope; read at simulated now 109 and then 110. Existing expired data reads as a miss with remaining TTL 0, and the expired cache record is removed; this is a Cache-only effect, not an underlying business record change. Preserve exact response fields and counters in the existing supported profile; an optional future stale profile must be explicit and labeled, not retrofitted onto a current strong lookup. In a candidate generation-fence fixture block a load at epoch 5, invalidate to epoch 6 and complete the old load; no stale value may be installed as current.

### Release hold

Keep activation blocked for any changed capability if authoritative readback is unavailable, compatible legacy behavior is undocumented, storage cutover cannot be reversed safely, a mandatory check was skipped or an exact tested artifact does not match the candidate. Use scoped synthetic fixtures only. Documents, a receipt-shaped value, an HTTP success and a healthy dashboard do not certify the effect or a release.
