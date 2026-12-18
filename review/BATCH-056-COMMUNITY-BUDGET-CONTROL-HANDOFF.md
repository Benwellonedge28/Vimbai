# Community Book project budget control: implementation handoff

Status: design candidate, acceptance NotRun. Scope: one Community Book, one scoped project, one funded envelope, one fiat currency, explicit procurement approval. No real transfers, posting, tax determination, procurement dispatch or inventory effect is authorized by this handoff. Downstream owner responsibilities must remain reusable across Book profiles. See [portfolio](BATCH-056-OPERATION-INDEX.md), [source trace](BATCH-056-SOURCE-TRACE.md), [acceptance procedure](BATCH-056-ACCEPTANCE-METHOD.md), and [master reconciliations](BATCH-056-RECONCILIATION.md).

## Compatibility decision

Pinned Budgeting appropriation control uses exact Money internally but accepts legacy JSON numerics through an f64 shortest representation and maps absent or null amounts to zero. Spend can drive committed negative, available at or below zero sets sticky exhausted state, and unrecognized transaction types get NotFound. The transaction record is created and projection updated through separate record calls; that observation alone does not prove an atomic boundary. Its check is advisory. Preserve these legacy observations for existing routes and consumers. The new pilot path accepts exact decimal strings plus currency, rejects missing, null or malformed amounts, and never uses a read-only capacity check as authority to mutate. Preserve raw import history rather than silently restating a legacy imbalance. Budget register account-number variance is separate from project capacity. A reporting DTO or scheduled label proves neither a report artifact nor a scheduled job. An archive metadata record proves neither archive bytes nor a restorable cut.

## 1. Scope, values and operation ABI

The proposed BudgetKey tuple is tenant, Book, project, fund, line, period, currency. Each stable identifier is minted by its owning scope. ExactAmount is Common Money with explicit currency and a lossless string at transport boundaries. A type or scope mapping error precedes arithmetic. Proposed command envelope: protocol revision, operation id, canonical user-intent digest, expected key revision, policy epoch and scope. Exclude telemetry and transport retry count from semantic digest; include canonical command kind, scoped identifiers, normalized exact values, evidence references and revision per negotiated version. Authenticate before looking up operation outcomes; disclosure needs current read scope. Authority snapshot: authority, open holds, qualified actuals, available, revision, close fence. Available = authority minus open holds minus qualified actuals. Hold state: Open, PartlyConsumed, Consumed, Released; immutable event sequence stores consumed and released components, even when terminal state is Released. Output statuses: Applied with revision and receipt; NotAdmitted with stable reason; UnknownOutcome when durability cannot be established; Conflict for changed immutable identity; Unavailable for required owner not reachable. Retrying responses must not rewrite the operation's original outcome.

## 2. Durable mutations

Logical storage indexes: envelope by BudgetKey, commitment by scoped HoldId, operation outcome by scope and OperationId, receipt consumption edge by owner fact and allocation id, journal by envelope revision, outbox by owner event id. Use transaction compare-and-set on the per-envelope version and close/policy fences, or transactional optimistic write fences covering every affected key for multi-line commands. Acquire locks in canonical key order only if provider uses locks. Check previous applied identity/digest, policy and prerequisites, and exact residual/headroom in the same transaction that persists event, projection, operation receipt and outbox. No publish before commit; repeated delivery carries the original event ID. Conflicting keys result in re-read and explicit retry decision, not a second semantic intent. Budget actual is a qualified budget event derived here from accepted procurement basis at the frozen order price, not an accounting or payment status. Assertion checked per hold: initial admitted plus approved incremental holds = remaining plus consumed plus released. Never alter accepted evidence on budget refusal.

## 3. Working fixture and split authority

| Cut | Observation | Authority USD | Held USD | Actual USD | Available USD |
|---|---|---:|---:|---:|---:|
| C0 | Publish authorized project line | 100 | 0 | 0 | 100 |
| C1 | Admit approved PO hold | 100 | 60 | 0 | 40 |
| C2 | Consume qualified partial acceptance | 100 | 25 | 35 | 40 |
| C3 | Cancel and release unfulfilled portion | 100 | 0 | 35 | 65 |

At C1 a second USD60 hold cannot fit. Physical arrival, draft bill and approval each leave C1 unchanged. Two independent records must show supplier/receipt acceptance and committed budget application before the UI labels budget actual; no ledger journal, liability, settlement or movement is inferred. A failed grant recheck, rejected amendment or duplicate receipt cannot alter either amount. Receipt versus cancellation is ordered by durable revision: if cancellation really committed first, later independently accepted evidence survives as a pending exception, not automatic budget overrun. Budget holds are reservations of spending capacity, not earmarked cash or proof that funds are held externally.

## 4. Fiscal cuts and reversibility

Project freeze checks its own revision and never locks Accounting periods. Carry demonstration branches at C2, not after C3. If approved explicitly and the next period already has USD50 authority, one paired transition releases source residual25 and reserves target25; source becomes held0/actual35/free65; target held25/actual0/free25. If destination has USD24, neither mutation commits. Freeze original C2 report and give any subsequent cut or restatement its own IDs. Unsupported cross-store atomic provider cannot offer automatic carry; expose blocked, not half-done. Corrected actual requires typed owner correction with effective and observed dates and policy for available period; cancellation does not restore recognized actual, and negative adjustments do not re-create a hold.

## 5. Offline behavior and staged rollout

Offline can draft and show the last confirmed cut, including freshness. It cannot provision shared authoritative headroom or show a confirmed hold. Preserve operation scope and digest through restart, recheck access and revisions on reconnect, and perform original-id lookup for ambiguous commit. Isolated restore must compare actual archive digest, schema and event cuts, replay ledger-independent budget outcomes and fence stale writers/outbox; preserve committed acknowledgements and original identities. Legacy and pilot writes for the same scoped resource must not run in parallel. Feature disable stops new writes but keeps old reads, event application and status lookups recoverable.

## 6. Ticket order and release evidence

1. **Preserve existing behavior:** record appropriation contract snapshots for type, legacy decoding, sticky exhaust, negative committed and account variance. Add side-by-side model and versioned routing without modifying legacy calculations. No historical import writes at this stage.
2. **Implement authority storage:** define Safe Rust interfaces, typed keys and events, transactional capacity, deduplication and outbox. Put a Markdown companion beside each implementation source. First gate two simultaneous USD60 claims, a lost reply and a crash before commit.
3. **Connect existing owners:** qualify workflow authorization, procurement line/receipt lineage, exact price basis and independently sourced eligibility. Gate C0–C3 plus receipt/cancel order and amendment races; assert no unexpected Accounting, Payables, Ledger, Banking or Inventory write.
4. **Implement read models and user surfaces:** exact amount transport, stale and pending wording, source-cut provenance, explicit correction, scoped member visibility, accessible offline recovery. Gate old client shapes and unchanged legacy reports.
5. **Implement close and carry:** verify both branch outcomes and preserve old snapshots; use capability discovery before enabling atomic cross-envelope version changes.
6. **Qualify CI and restore:** document separate compatibility, durable race/replay, owner boundary and isolated restore artifacts pinned to source, package, fixture data and owner versions. A skipped job, expected output, or prior run on other inputs remains NotRun, not Pass. Require independent parity and restore evidence before a PR or release decision.
