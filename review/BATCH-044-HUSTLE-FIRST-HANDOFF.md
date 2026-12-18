# First implementation handoff: one stocked cash sale in Hustle Book

**Design-only candidate. NotRun.** The default branch was checked read-only for this package. [Vimbai main at the checked revision](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d) was the same revision used by Batch 043. New behavior below is proposed, never inferred from a design file. No code, deployment, or PR is authorized by this ZIP.

## What the first slice includes

Using an already enrolled synthetic Hustle Book with a valid scoped local capability, enter one sale of two stocked units for exact USD 3.25 each; observe cash USD 6.50 without sending or holding anyone's money. Save on device without network, kill/reopen the client, recover the same local pending sale, then reconnect to one qualified authoritative adopter. Re-delivery and a lost response must not create another sale. The inventory result and, where admitted, any Accounting/Ledger result must have separate owner receipts. No taxes, refunds, electronic funds transfers, external receipt distribution, offline Book creation, automatic FX, or monetization changes in this first slice.

### Current source inventory and exact decision

| Verified source | What it means for the first implementation |
|---|---|
| [Flutter Book creation implementation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart#L399) and [offline test](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart#L39) | Current remote-only creation uses the engine. Preserve OfflineException when unavailable; pre-enroll the synthetic Book for the sale pilot. Saving a sale in an enrolled Book is a separate feature from creating a Book offline. |
| [Client's signed receipt test](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart#L30) and [Rust Offline Sync legacy Books path](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs#L173) | Existing signed receipt work is a concrete seam, not proof that local Hustle sale, stock operations or payment recognition are wired. Preserve existing identities and check the receipt owner, scope, digest and evidence class on every accepted outcome. |
| [POS ingest](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs#L224) | Candidate cash sale can use existing ownership boundaries, but observation alone is neither settlement nor Ledger recognition. No outbound rail involvement. |
| [Inventory master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L63) and [Common/Accounting design seam](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Target standalone Inventory is not registered at this pin. First stock-enabled pilot requires a verified single current stock authority or qualified target migration. Do not have the Flutter cache and a new Inventory writer both adjusting the same declared stock. |

## Numbered build tickets

| Ticket | Depends on | Files and acceptance |
|---|---|---|
| H44-01: Lock baseline | None | Characterize the existing remote-only Book tests in the two Flutter paths above, the exact sale/stock authority routes, and the actual operating profile. Capture pre/post values and response/error classes. If a proposed route is absent, state that in the fixture, do not claim already supported. |
| H44-02: Enroll and gate | H44-01 | Books/Offline Sync and Access Control define exact Book B, tenant T, admitted device instance and owner-generation cut. Test a valid Book and equivalent-looking foreign Book. Keep remote-only creation unchanged. |
| H44-03: Admit local sale | H44-02 | Reuse Flutter's exact amount carrier from apps/flutter/lib/core/api/amount.dart and Book service seam. In the qualified local profile, stage one encrypted local sale intent and pending outbox record atomically using stable key, immutable semantic digest, line IDs and exact Money. Implement no local financial authority. |
| H44-04: Restart recovery | H44-03 | Force a synthetic stop before and after durable local save, through startup/reopen. Before commitment no success; after commitment a pending item with identical key/body appears once. Do not require network to show already-saved local status. |
| H44-05: Scoped reconnect | H44-04 | Confirm current eligible tenant/Book/device generation and original intent. Retained provisional operation with a revoked device stays held. Distinguish refused before handoff, forwarded, unknown, confirmed and conflicting digest. Do not promote a generic 409 or delivery ACK to accepted. |
| H44-06: Authoritative sale adoption | H44-05 | Through the admitted sale/POS owner port, adopt one original scoped outcome or resolve same identity. Two deliveries must read back exactly one accepted sale. Deposit/transfer rails are outside scope. |
| H44-07: Inventory and Ledger oracles | H44-06 | For enabled stock path, confirm exact linked stock 9→7 with one authorized movement. Preserve intentionally pending sale when inventory proof is not present; do not show completed stock or posted recognition by implication. If the profile requires atomic sale/stock and a qualified coordinator is absent, keep it disabled. A separately enabled Accounting/Ledger posting needs authoritative owner receipt. |
| H44-08: Acceptance and ship hold | H44-01 through H44-07 | Run the scoped smoke, exactness, duplicate, conflict, device revocation, restart and interrupted response cases. Publish artifact, configuration, fixtures and independent readback only after they execute. Release remains blocked while a mandatory proof is absent. |

### Typed synthetic witness

- Stable identities: synthetic tenant T1, Book B1, enrolled device generation 7, product P9 revision 2, stock position SP at cut C7, original sale intent S1, and a canonical semantic digest. Do not bind buyer, case, or stock identity by display label.
- Exact inputs: quantity 2 each; opening stock 9 each; price USD 3.25 per each; sale USD 6.50; observed cash USD 6.50. Treat explicit zero separately from missing or unknown.
- Local states: LocalPending must survive a completed local commit and restart once. SyncForwarded and SyncUnknown are not owner acceptance, and owner rejection differs from timed out. Republish status only with durable/scope-qualified owner evidence.
- Owner witnesses: Sale lookup S1 with exact scoped digest, stock movement linked to S1 and qualified exact quantity if enabled, separate Posting application receipt only if qualified profile authorizes it. Independently inspect read-only owner state; don't use the same UI flag as both expected and actual.
- Mandatory negative variants: revocation before reconnect → zero new accepted effects; same original identity with changed price → conflict and no replacement of old effect; timeout after handoff → lookup original, no fresh sale; owner missing → explicit unavailability; cutoff after restart → same prior claim until authenticated owner update.
- Before adopting across multiple owners, explicitly define which effects are atomic under one qualified owner or coordinator. In the absence of that proof, remain pending with correct separate phase states; do not silently promise atomic multi-owner commit.

This is a build handoff, not a device instruction to submit a real transaction. Use only synthetic local fixtures, Safe Rust for authored Rust, and preserve a Markdown contract for each changed Rust source file.
