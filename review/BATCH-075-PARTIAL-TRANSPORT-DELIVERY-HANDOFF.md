# Partial transport delivery and freight billing

Synthetic design-only; all acceptance NotRun. No carrier instructions, physical dispatch, bank or ledger effects. [Operations](BATCH-075-OPERATION-INDEX.md) · [Source trace](BATCH-075-SOURCE-TRACE.md) · [Reconciled designs](BATCH-075-RECONCILIATION.md) · [Acceptance](BATCH-075-ACCEPTANCE-METHOD.md).

## Repository findings and custody boundary

Pinned Transport and Logistics master documents describe proposed domains, with operational responsibilities distinct from commercial offers and Accounting. A direct pinned fetch did not return Transport src/lib.rs; this batch does not assert a native transport runtime exists. Existing legacy invoice creation requires a scoped customer, unique invoice number and tolerates up to a one-cent difference; preserve its admitted compatibility behavior but do not use that tolerance to fabricate the new freight basis. Documents and capture store their own scoped records and potential metadata; neither an attachment ID nor OCR result certifies who accepted physical cargo. The database dump preserves explicit relationships, so do not reconstruct lost custody chains from similar names. The source trace includes design-only Transport and Logistics masters and verified related implementation bytes; the word transport in network/gateway docs does not mean freight delivery.

## Proposed terms and state

Consignment scope: tenant, Book, commercial customer, carrier, origin, receiving party/stop and cargo ownership classification. Stable identifiers: ConsignmentId, ManifestRevision, ParcelSliceId, StopId, separate HandoverId (each admitted edge) and ProofId. Freeze exact unit/quantity, approved service terms, price policy per accepted unit, effective and observed dates, and eligible currency. Dispatch authorization creates no movement by itself. Independently qualified origin release moves physical custody into transit; a carrier update or arrival metadata may annotate it but never records receiver acceptance. Signed or otherwise qualified proof binds exact statement bytes/ref, scoped receiver authority, stop, manifest and disjoint slice quantities. Keep raw proof privately; provide only scoped minimized views. Return is independent: proposed or carrier in-transit status does not restore origin availability until verified handover. Expose ownership independently; do not imply transfer of title.

A scoped operation has stable key, canonical digest and expected manifest, slice and permission/phase revisions. Durably fence predecessor state and eligible quantity for any accepted/rejected/returned transition. Maintain conserved disjoint quantity buckets, including outbound, return transit, accepted, returned and unresolved/loss review. No automatic damage claim, write-off or money effect from a missed timestamp. In one owning transaction persist exact disposition edge, original outcome and outbox. Lose-response retries use original key; unknown cannot cause another movement, billing or acknowledgement. No assumptions of cross-owner atomicity: stock, Transport, Invoicing, Accounting and Ledger outcomes are separate. Use native Safe Rust and Markdown beside each future Rust source, and backend-supported version fences rather than worker arrival times.

## Synthetic walkthrough

| Cut | Dispatch total | Accepted | Outstanding | Qualified returned | Candidate freight |
|---|---:|---:|---:|---:|---:|
| C0 approved plan | 0 | 0 | 0 | 0 | Unqualified |
| C1 origin handover | 10 | 0 | 10 | 0 | Unqualified |
| C2 eligible receiver proof | 10 | 7 | 3 | 0 | USD14, seven accepted × approved USD2 |
| C3 independently qualified origin return | 10 | 7 | 0 | 3 | Same USD14 under synthetic no-return-charge agreement |

At C2 the three may still be unresolved/outbound under the physical evidence available. A return arrangement moves them to return transit only with a separate scoped carrier evidence fact; origin stock/receipt is a subsequent fact. C3 accounts for all ten, without charging USD6 for the rejected or returned units, issuing a refund, or changing already-eligible seven. USD20 for ten evaluated at the tariff is at most a planning estimate. Eligibility is an exact recognized commercial source for an invoice **draft** if owner rules allow. Issuance, receivable, revenue, posting and cash each require independently qualified owner evidence and legitimate fiscal cut. Approved deviations such as a real return fee or a claim follow their own separate agreement and decision, not invented here. Late proof or after-close correction keeps historic cut and gives a successor or eligible-period proposal rather than re-dating issued evidence.

## Ticket sequence and readiness gates

1. Preserve pinned related transport/logistics master goals and legacy invoices/Documents/capture behavior. Create a separate pilot capability and scoped typed transport-facing ABI; no mutation on existing invoice or generic transport endpoints.
2. Build manifest, exact per-slice conserved quantities and authority-specific proof storage. Verify same slice cannot be accepted twice, lost/returned labels are not ownership change, and a disputed proof remains an independently visible unqualified observation.
3. Bind exact rate/terms and owner draft eligibility only. Validate accepted7 → USD14, returned3 → zero additional charge under this agreed policy. Keep separate invoice issuance, customer payment evidence, tax handling, posting and fiscal fences.
4. Verify phone/offline provisional receipt, scoped redaction, authentic actor evidence, reroutes/return ordering and retry after lost response under original operation. Recovered outcomes must not resend, dispatch or issue new business records.
5. Qualify isolated restore against actual archive bytes, exact proof and dispatch edges, owner scopes, amount and event fences. Keep CI compatibility, backend concurrency, cut replay and recovery separately proven. Skipped checks remain NotRun. Pause intake without deleting evidence or exposing foreign requester records; never fall through to auto-issue or unqualified legacy actions.
