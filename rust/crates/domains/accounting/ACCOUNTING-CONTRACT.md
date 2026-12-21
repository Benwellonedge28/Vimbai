# Accounting contract

Accept any authorized caller, including sibling domains, through versioned commands, queries and events.

Commands carry scoped request and idempotency identifiers, fact revisions, evidence and policy context. Queries carry scope, effective time and snapshot requirements. Outcomes distinguish pending, rejected, committed and indeterminate. Events reference committed receipts and versioned schemas. Transport and consumer identity do not determine accounting treatment. Existing authoritative types and contracts take precedence over new definitions.


## Batch 002 contract extensions
All advanced capabilities use consumer-neutral authorized facts, pinned versions and typed outcomes. Simulations are non-posting. Certification binds to a specific statement snapshot. Missing upstream capabilities are explicit gaps, not permission to duplicate crates. See CAPABILITY-OWNERSHIP-REGISTER.md for acceptance mapping.


## Batch 003 contract extension
Project, product and all additional perspectives use generic scoped dimensions and the same treatment contract. Distributed decisions pin fact, policy and snapshot versions; only authoritative ledger receipts establish commitment. Partial and offline results disclose completeness and finality. No new consumer-specific engines or duplicated upstream services.


## Batch 004 — Universal domain conformance

All authorized existing, external and future producers use the same accounting semantics. The 20 profiles and seven cross-cutting specifications in `docs/universal_domains/` are design supplements: cross-cutting contracts are normative candidates; industry profiles are illustrative conformance examples, not separate engines or consumer allowlists. Unsupported treatments fail explicitly; resource limits are policy-governed. No new crate or upstream duplicate is authorized.


## Batch 019
Regulatory root and hyphenated Access Control location verified. See reconciliation/REGULATORY-ACCESS-AUTHORITY.md and UNIVERSAL-ACCOUNTING-INTERFACE-SPECIFICATION.md for binding boundary proposals and logical interfaces; actual upstream signatures remain unverified. No Common or Calculations source inspection or modification.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns the design for accounting classification, treatment and journal candidate rules.

# Does not own

This file does not own ledger execution, payment settlement, or independent numerical primitives.

# Invariants

Observed pinned source `rust/crates/domains/accounting/src/ledger_book.rs:207` (`pub fn list_accounts<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {`): The Accounting owner exposes a scoped account listing independent of ledger posting operations.

Current scope and qualified owner evidence are required before protected effects. History and independent authorities are not replaced by descriptive statuses.

Reconciliation rule: Require account identity, classification edition and exact source cut in accounting read records; equal balance or name cannot replace reference identity.

# Integration

```text
qualified domain facts and approved basis
   ↓
Accounting treatment
   ↓
Ledger Services and qualified reporting
```

# Scalability

No semantic limit is imposed on the legitimate number of scoped records or operations supported by this design. Bound working-set size, staged bytes and concurrent tasks by explicit policy; unfinished work has an incomplete state.

# Determinism

Bind version, exact inputs and stable operation identity before effects; resolve equivalent retries to the original qualified result.

# Resource safety

Use bounded, restartable work. Clean up temporary state without deleting committed evidence; do not emit sensitive bytes in logs.

# Errors

Separate refusal, conflict, incomplete evidence and unknown outcome. Preserve existing caller compatibility and do not infer commit from timeout.

# Serialization

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): List mock accounts A1 and A2 with same display name and distinct identities; preserve both independently and no implied posting result.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.


---

[Original pinned companion retained verbatim above.]

---

# Financial and reporting evidence: choose the qualified owner before writing

Scope: synthetic designs, not real transactions, advice, charges or service activation. Keep Common exact typed values, pure Calculations, permissible Accounting treatment, Ledger Core validation, Ledger Services orchestration/verification and qualified adapter commit distinct. A legacy status, PDF placeholder, checkout observation, membership, queue acknowledgement or Security decision cannot serve as the final financial proof. Approved current owner contracts always win over a proposed behavior here.

## Same invariant across six Books

1. Capture original immutable scope and operation identity; validate exact currency, amount and units through current Common semantics. Keep null, unknown, unqualified and zero distinct. No hardcoded consumer names in foundational engines.
2. Accounting owns qualified source selection, approved treatment, exact scope and effective period. Protective authority and compatible provider preconditions must be checked at the relevant effect/commit boundary, not from stale capture/evidence. A claim, payable, goods receipt or cash observation does not establish a journal.
3. Use one authorized branch. If posting a movement already booked to verified clearing, apply to clearing rather than changing cash again; if already directly applied, verify and link original receipt. Unknown outcomes stay unresolved; original identity/digest lookup is the recovery route. Same operation never replays a different economic effect.
4. Core validates and yields canonical effect semantics. Qualified execution/persistence commits journal, uniqueness and applicable evidence with the same owner transaction. Services verifies exact receipt and lineage; UI/reporting only projects independently admitted effects. Revocation may subsequently deny disclosure without rewriting existing financial history.
5. Receipt, edition and delivery are distinct. Pin authorized original effect and report cut, confirm exact stored artifact bytes and digest, review/publish under separate approvals, and track delivery independently. An Audit workpaper traces evidence and coverage; it cannot enact treatment or authorize operations.

## Stock, cost, return and refund

Retain the synthetic sequence from [verified stock and costing design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/review/BATCH-089-HUSTLE-STOCK-COST-HANDOFF.md) and [partial return handoff](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/review/BATCH-090-HUSTLE-PARTIAL-RETURN-HANDOFF.md). Capture/admission does not move stock. Reservation affects availability only; separate native Inventory transaction qualifies exact issue and layer receipts. Costing computes the verified basis (USD2.50 plus USD3.25 = USD5.75), but only independently posted revenue and cost permit comparable gross margin (USD6.59 before return). Return request, quarantine, disposition, approved credit and cost recovery all have separate receipts; independently verified correction makes the later margin USD3.67, without overwriting original cut. A cash refund outside Vimbai reduces a refund payable only when separately qualified and applied; never initiate a payout or credit cash twice.

## Reporting and corrections

Day-close records count vs expected on same scope/currency and keeps an open variance as variance; no automatic adjustment. Approve common cut and compatible sources before presenting a final total. Keep late evidence in a superseding edition or future reporting basis; do not back-edit original accounting, moments or scopes. Private source fields, intermediates and results must not be derivable from an unauthorized projection. See the pinned [day-close case](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/review/BATCH-045-HUSTLE-DAY-CLOSE-HANDOFF.md) and [release qualification](../../platform/books/PROFILE-ACCEPTANCE.md).

---

## Revision 12: durable financial results after a Book operation

A Book capture, accepted draft and business-domain application are distinct facts. Accounting determines treatment and the journal candidate; Ledger Core validates the canonical financial effect. The approved execution/store boundary commits it atomically and Ledger Services verifies and returns the durable result. No product profile, UI flag, transport acknowledgment, or generic HTTP idempotency cache can originate a journal receipt.

An optional posting command must carry the authorized Book scope, immutable origin/lineage and canonical proposed financial legs, Accounting treatment and policy references, original operation key, applicable accounting period and expected state/cut. The ledger receipt must identify the exact scope, operation and immutable request, journal and commit reference. An authorized lookup returns the already committed outcome after a missing response; absence at an incomplete or mismatched cut remains Unknown. A retry must not create another journal or wallet/bank movement. Approved corrections are independent effects referencing prior evidence, not mutation of an issued report or posted original.

Do not hold an open transaction while waiting for a different owner. If there is no jointly qualified atomic boundary, persist one owner step at a time with durable operation identity. On interruption resume at the first unproven step; each owner can deny independently. Projections label financial effects as Posted only when matching receipts are readable under current policy. See [shared effect replay](../../platform/offline-sync/OFFLINE-SYNC-CONTRACT.md).

---

## Revision 16: close, commit and recover a journal

Use one scoped operation identity for the approved canonical request, and a separate transport identity if needed. The workflow is admission with current Book, period and approval fences; owner transaction with canonical ledger validation; and independent projection from a matching owner receipt. Ledger Core validates canonical legs. Accounting supplies treatment; the execution/store boundary commits the journal and evidence, and Ledger Services verifies the outcome. A successful API response, duplicate batch flag, matching totals or replica receipt does not replace committed owner evidence.

Before commit, verify Book, applicable period revision, exact approved amount/currency/legs, digest, authority and prior receipt for the scoped operation. Where required, consume the approval, record the immutable journal/lines, links, evidence, and durable receipt in one qualified transaction. Refusal leaves no partial journal or consumed approval. Scope changes during work must be detected at the authoritative effect boundary. A commit that might have completed remains Unknown; use the same operation and exact bytes to look up the immutable outcome. A later permitted correction or reversal is a separate referenced effect, not a destructive rollback.

A closed period competes at the same authoritative boundary with an append. Closing first refuses a stale append; appending first makes the committed effect visible in the closing cut. A recovered dataset is not live merely because its entries balance. Compare exact Book boundaries, identities, edges, amounts, receipt linkage and database durability evidence. Keep recovery publication distinct from writer activation; no restore acquires posting authority.

The existing PostgreSQL isolated recovery implementation accepts ledger-only records, stages a new namespace, compares staged readback, and writes evidence in the publication transaction. Do not broaden that output to a complete Book archive or mark its use qualified without live backend evidence.

---

## Revision 17: import, match and settle without duplicating cash

The Banking owner preserves original statement/account identity, provider line identity, raw digest, sequence coverage, exact amount, currency, direction, dates and revision. Transport receipt, provider clearing status, reconciliation, debt application and ledger posting are different outcomes. The legacy bank reconciliation matcher chooses the first unmatched same-reference candidate within its cent threshold; carry forward its old route/results, but qualify the protected path independently. Multiple eligible candidates, currency mismatch, incomplete coverage, or an unprovable account relationship must hold for review. No service here moves funds.

| Phase | Required input and owner state | Effect and refusal |
|---|---|---|
| Import | Authoritative Book/account connection, source identity, statement revision and page checkpoint; immutable digest plus canonical typed fields. | Same key/equal digest returns original. Same source identity with different immutable bytes becomes a visible version conflict; no replacement of ledger history. A file with no stable line ID uses an explicitly scoped statement edition and line identity, not amount as identity. |
| Verify coverage | Opening/closing anchors, explicit source period/timezone, expected page/line continuity and exact balance basis. | Publish coverage separately from arithmetic; a balanced total cannot prove no missing pages. Unknown evidence remains incomplete. |
| Propose match | Same scoped account, qualified direction/currency, eligible dated candidate set, exact amounts or approved split/fee basis, obligation/observation revisions. | Produce non-mutating candidate with reasons. Do not use arbitrary tie-breaks to auto-apply ambiguity. Unexplained difference stays Open. |
| Confirm allocation | Current authorization, observation capacity and obligation revision, one original scoped allocation identity. | Receivables/Payables commit allocation and remaining amounts atomically within their authority, with an immutable receipt. No overapplication, silent balancing fee, or new cash movement. |
| Qualify finance | Accounting selects treatment from approved basis including original cash/clearing anchor; authorized ledger owner independently proves committed result. | If cash already qualified elsewhere, allocate/reclassify instead of recognizing cash again. If owner commit is unknown, look up the original key. Do not back-edit closed history. |
| Return/correct | New independently authorized event linked to original qualified evidence. | Keep original cleared/imported/application state in history; record chargebacks, refunds or corrections as new effects with own receipts, not a retroactive deletion. |

Persist per-operation lineage, exact unapplied remainder and owner revisions. Do not use a bare payment number to join across provider namespaces or Books. Numeric limits are resource budgets only; exhausted verification yields an explicitly incomplete cut. Where owners cannot share a transaction, coordinate with durable correlation and per-owner receipts; observe the first unproven stage rather than reposting or treating partial progress as final.
