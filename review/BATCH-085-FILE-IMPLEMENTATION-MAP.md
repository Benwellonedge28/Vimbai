# Batch 085 file implementation map

Existing paths are scope anchors at the verified commit, not a claim about runtime. Proposed Dart file units below are companion contracts only. Before implementation, assign one owning storage adapter and recheck the exact base commit. Do not add Kotlin or modify Rust unless the relevant owner establishes a separate need.

| Kind | Path | Required decision |
|---|---|---|
| Existing | `apps/flutter/lib/core/api/amount.dart` | Reuse the exact primitive; add strict validation in the scoped wrapper, not a global breaking change to legacy parsing. |
| Existing | `apps/flutter/lib/features/books/data/book_context.dart` | UI selection and X-Book-ID header are context, not persisted draft identity or authorization. Snapshot original IDs for capture. |
| Existing | `apps/flutter/lib/features/books/data/book_sync_service.dart` | Keep POST /books and its error semantics. Extend existing approved per-Book storage behind a dedicated interface; no extra writer. |
| Existing | `apps/flutter/lib/core/local_db/database_helper.dart` | Leave legacy null-scope fallback unchanged for existing readers. Do not use it for protected Hustle drafts. |
| Existing | `apps/flutter/lib/core/offline/sync_service.dart` | Current journal and multimodal delivery stays separate. Only capability-aware coordinator handles the new inert envelope. |
| Existing | `apps/flutter/lib/features/books/data/offline_journal_delivery.dart` | Preserve signed journal receipt workflow. Do not call it for this pilot. |
| Existing | `apps/flutter/test/features/books/book_sync_offline_test.dart` | Preserve existing OfflineException expectation on fresh Book creation without engine. |
| Existing | `apps/flutter/test/features/books/offline_journal_delivery_test.dart` | Keep journal known/unknown outcome fixtures separate from candidate capture and restart proof. |
| Proposed | `apps/flutter/lib/features/hustle/domain/hustle_sale_amount.dart` | Exact scoped parser and canonical value; covers USD12.34 and invalid inputs. |
| Proposed | `apps/flutter/lib/features/hustle/domain/hustle_sale_draft.dart` | Immutable typed money, scope, operation ID, command kind and schema. |
| Proposed | `apps/flutter/lib/features/hustle/data/hustle_sale_draft_store.dart` | Scope-bound transactional operations, no UI ACK before receipt. |
| Proposed | `apps/flutter/lib/features/hustle/data/hustle_sale_sync_coordinator.dart` | Current grant and negotiated inert adapter; W2 default leaves queued. |
| Proposed | `apps/flutter/lib/features/hustle/presentation/hustle_sale_controller.dart` | Form admission, acknowledgement and restart-safe status, never posts. |
| Proposed | `apps/flutter/lib/features/hustle/presentation/hustle_sale_status.dart` | Typed local/dispatch state reducer with no W2 Posted path. |
| Proposed | `apps/flutter/test/features/hustle/hustle_sale_amount_test.dart` | Exact parsing, rejection and round-trip fixtures. |
| Proposed | `apps/flutter/test/features/hustle/hustle_sale_store_test.dart` | Atomic write, identity collision, recovery, encryption evidence with production-equivalent adapter at release. |
| Proposed | `apps/flutter/integration_test/hustle_offline_restart_test.dart` | Android install artifact, prior authorized Book, kill/relaunch and reconnect; independently assert zero posting or payout effects. |

Dependency order: amount and typed command; already admitted custody check; single writer persistent local capture; provisional view; default-deny dispatch; release-gate integration test. Keep all Flutter layout choices compatible with the existing app until explicit navigation activation. A future Rust change must have its own exact .rs.md companion and Safe Rust enforcement. All planned tests in this file are NotRun.
