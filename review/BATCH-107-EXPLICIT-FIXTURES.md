# Batch 107 explicitly specified readiness cases

54 concrete cases newly specified; all NotRun. These scenarios are not runtime results. Runtime receipts must identify candidate digest, scoped runtime and candidate revision, exact inputs, fixture and observed effects.

| Case | Contract | Expected evidence |
|---|---|---|
| B107-01-A | [Bind services to configured origin](../apps/flutter/lib/core/api/api_service_manager.dart.md) | Unsupported switch leaves original bundle |
| B107-01-B | [Bind services to configured origin](../apps/flutter/lib/core/api/api_service_manager.dart.md) | Valid switch discards old-origin callbacks |
| B107-02-A | [Keep compatibility flags separate from evidence](../apps/flutter/lib/core/api/json_values.dart.md) | Legacy 2 maps true but protected 2 is Invalid |
| B107-02-B | [Keep compatibility flags separate from evidence](../apps/flutter/lib/core/api/json_values.dart.md) | Canonical 0 remains false and null remains missing |
| B107-03-A | [Separate menu fallback from real capabilities](../apps/flutter/lib/core/api/machine_profile.dart.md) | Malformed health leaves legacy menus and Unknown protected execution |
| B107-03-B | [Separate menu fallback from real capabilities](../apps/flutter/lib/core/api/machine_profile.dart.md) | Known Core profile qualifies only its declared supported operations |
| B107-04-A | [Scope discovery observations to one runtime](../apps/flutter/lib/core/api/machine_profile_service.dart.md) | Malformed 200 JSON gives legacy fallback but no evidence |
| B107-04-B | [Scope discovery observations to one runtime](../apps/flutter/lib/core/api/machine_profile_service.dart.md) | Response A after switching to B cannot change B |
| B107-05-A | [Fence asynchronous session callbacks](../apps/flutter/lib/core/api/session_token.dart.md) | Read in generation 10 completes after switch to 11 and cannot update 11 |
| B107-05-B | [Fence asynchronous session callbacks](../apps/flutter/lib/core/api/session_token.dart.md) | Renewal within scope does not alter any draft or ledger publication |
| B107-06-A | [Do not certify ephemeral implementations as durable](../apps/flutter/lib/core/local_db/local_database.dart.md) | In-memory draft lacks restart guarantee |
| B107-06-B | [Do not certify ephemeral implementations as durable](../apps/flutter/lib/core/local_db/local_database.dart.md) | Persistent readback after real cold restart keeps draft ID, scope and amount |
| B107-07-A | [Restore metadata without restoring authority](../apps/flutter/lib/core/local_db/user_local_data.dart.md) | Cached profile and expired token with no renewal show reauth required |
| B107-07-B | [Restore metadata without restoring authority](../apps/flutter/lib/core/local_db/user_local_data.dart.md) | Crash between old/new metadata writes does not sign another principal in |
| B107-08-A | [Fence background work and retain original Book](../apps/flutter/lib/core/offline/sync_service.dart.md) | Timer and reconnect overlap without duplicate protected operation |
| B107-08-B | [Fence background work and retain original Book](../apps/flutter/lib/core/offline/sync_service.dart.md) | Logout during processing prevents subsequent staged send and late UI updates |
| B107-09-A | [Use realtime frames as invalidations](../apps/flutter/lib/core/realtime/realtime_service.dart.md) | Late B1 frame after B2 selection cannot update B2 |
| B107-09-B | [Use realtime frames as invalidations](../apps/flutter/lib/core/realtime/realtime_service.dart.md) | Socket loss labels last known snapshot stale until confirmed read |
| B107-10-A | [Keep failure separate from empty results](../apps/flutter/lib/core/widgets/could_not_read.dart.md) | Confirmed empty is not CouldNotRead |
| B107-10-B | [Keep failure separate from empty results](../apps/flutter/lib/core/widgets/could_not_read.dart.md) | Offline failure shows helpful retry without measured zero |
| B107-11-A | [Preserve source and scope of Book selection](../apps/flutter/lib/features/books/presentation/books_page.dart.md) | Reachability fails after qualified B1 load and stale display survives |
| B107-11-B | [Preserve source and scope of Book selection](../apps/flutter/lib/features/books/presentation/books_page.dart.md) | Revoked B1 remains refused despite saved selection |
| B107-12-A | [Separate Book creation from placement](../apps/flutter/lib/features/books/presentation/create_book_wizard.dart.md) | Created Book remains valid after declining organization placement |
| B107-12-B | [Separate Book creation from placement](../apps/flutter/lib/features/books/presentation/create_book_wizard.dart.md) | Unreachable engine before creation shows typed offline failure without local server Book |
| B107-13-A | [Require successful empty read for onboarding](../apps/flutter/lib/features/books/presentation/no_books_yet.dart.md) | Authorized empty list shows onboarding |
| B107-13-B | [Require successful empty read for onboarding](../apps/flutter/lib/features/books/presentation/no_books_yet.dart.md) | Fetch failure shows unavailable, not no Books |
| B107-14-A | [Do not infer membership authority from missing rows](../apps/flutter/lib/features/books/presentation/book_settings_sheet.dart.md) | Fresh authorized rename updates same Book |
| B107-14-B | [Do not infer membership authority from missing rows](../apps/flutter/lib/features/books/presentation/book_settings_sheet.dart.md) | Unknown member load leaves permissions unknown with no mutation |
| B107-15-A | [Keep audit events distinct from person labels](../apps/flutter/lib/features/books/presentation/book_activity_sheet.dart.md) | Authorized event and absent label retains opaque actor ref |
| B107-15-B | [Keep audit events distinct from person labels](../apps/flutter/lib/features/books/presentation/book_activity_sheet.dart.md) | Revoked access restricts cached activity without asserting that none ever existed |
| B107-16-A | [Separate receipt intake from posting](../apps/flutter/lib/features/books/presentation/book_inbox_page.dart.md) | Receipt capture shows staged/inbox without posting |
| B107-16-B | [Separate receipt intake from posting](../apps/flutter/lib/features/books/presentation/book_inbox_page.dart.md) | Late B1 refresh cannot replace B2 |
| B107-17-A | [Treat selected Book header as context not authority](../apps/flutter/lib/features/books/data/book_context.dart.md) | Selecting/clearing B1 emits/removes header and invalidates callback |
| B107-17-B | [Treat selected Book header as context not authority](../apps/flutter/lib/features/books/data/book_context.dart.md) | Unknown role fallback cannot pass a protected grant query |
| B107-18-A | [Preserve invitation aliases without active access](../apps/flutter/lib/features/books/models/book_models.dart.md) | Both pending tokens display invitation |
| B107-18-B | [Preserve invitation aliases without active access](../apps/flutter/lib/features/books/models/book_models.dart.md) | Unknown status cannot become active |
| B107-19-A | [Read release receipt not status flag](../apps/flutter/lib/features/accruals/data/accrual_posting.dart.md) | Flag true without owner receipt remains projection |
| B107-19-B | [Read release receipt not status flag](../apps/flutter/lib/features/accruals/data/accrual_posting.dart.md) | Receipt from different Book cannot qualify even if same exact amount |
| B107-20-A | [Tie cash agreement to comparable complete cut](../apps/flutter/lib/features/accounting/data/cash_movement.dart.md) | Complete posted 100+30−20=110 round-trips exactly |
| B107-20-B | [Tie cash agreement to comparable complete cut](../apps/flutter/lib/features/accounting/data/cash_movement.dart.md) | Absent cash-book total leaves agreement unavailable |
| B107-21-A | [Keep native and carrying basis distinct](../apps/flutter/lib/features/accounting/data/currency_exposure.dart.md) | Known exact outstanding zero with matching cut stays zero |
| B107-21-B | [Keep native and carrying basis distinct](../apps/flutter/lib/features/accounting/data/currency_exposure.dart.md) | Missing outstanding values do not close exposure |
| B107-22-A | [Qualify settled and held difference independently](../apps/flutter/lib/features/accounting/data/exchange_differences.dart.md) | Verified settlement goes to qualified settled bucket once |
| B107-22-B | [Qualify settled and held difference independently](../apps/flutter/lib/features/accounting/data/exchange_differences.dart.md) | Legacy bool without receipt remains Unknown for protected read |
| B107-23-A | [Keep response count separate from committed revaluation](../apps/flutter/lib/features/accounting/data/fx_restatement.dart.md) | Qualified receipt marks committed restatement only |
| B107-23-B | [Keep response count separate from committed revaluation](../apps/flutter/lib/features/accounting/data/fx_restatement.dart.md) | Positive count and no ID remain Unknown; resolve exact original ID |
| B107-24-A | [Bind paginated rows to one original ledger cut](../apps/flutter/lib/features/accounting/data/general_ledger.dart.md) | Large exact amount remains exact through same-cut pagination |
| B107-24-B | [Bind paginated rows to one original ledger cut](../apps/flutter/lib/features/accounting/data/general_ledger.dart.md) | Missing page prevents certified empty or totals |
| B107-25-A | [Require complete position evidence for balanced label](../apps/flutter/lib/features/accounting/data/position.dart.md) | A100/L30/E70 verified gives Balanced |
| B107-25-B | [Require complete position evidence for balanced label](../apps/flutter/lib/features/accounting/data/position.dart.md) | Incomplete position with same arithmetic gives Unavailable |
| B107-26-A | [Distinguish requested post from durable journal](../apps/flutter/lib/features/accounting/models/journal_entry_drafting.dart.md) | KeepAsDraft serializes old token without post |
| B107-26-B | [Distinguish requested post from durable journal](../apps/flutter/lib/features/accounting/models/journal_entry_drafting.dart.md) | Post intent with lost response remains unresolved until exact receipt |
| B107-27-A | [Qualify exact money without rewriting old keys](../apps/flutter/lib/features/accounting/models/accounting_models.dart.md) | Large admissible decimal round-trips exactly |
| B107-27-B | [Qualify exact money without rewriting old keys](../apps/flutter/lib/features/accounting/models/accounting_models.dart.md) | Null, malformed and explicit zero remain three distinct observations |
