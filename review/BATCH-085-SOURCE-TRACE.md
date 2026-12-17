# Batch 085 source trace

These named source blobs were verified at the same pinned repository baseline used by Batch 084. This is not a claim about current production behavior.

[Pinned commit](https://github.com/Benwellonedge28/Vimbai/commit/ddae2b599eecf9032955ce2d6fa2698e358ccd1d).

| Area | Source file at pin | Git blob |
|---|---|---|
| Exact typed capture | [apps/flutter/lib/core/api/amount.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/amount.dart) | a923b849dc3a0eda132b72eaf01c600593eecaf8 |
| Exact typed capture | [apps/flutter/lib/features/books/data/book_context.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_context.dart) | 78d98a45eb99e642f1e76c7ccc8d74f06e94ce9e |
| Single writer and restart | [apps/flutter/lib/features/books/data/book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart) | 25d35342706788fcac4373d5fdd6a00115204150 |
| Single writer and restart | [apps/flutter/lib/core/local_db/database_helper.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/local_db/database_helper.dart) | 0d2f8e5db6df3946df08719a03c4ddc4d4d062ac |
| Reauthorization and inert dispatch | [apps/flutter/lib/core/offline/sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/offline/sync_service.dart) | 44c3fe0f8493b59d56af609637a489770355ab27 |
| Reauthorization and inert dispatch | [apps/flutter/lib/features/books/data/offline_journal_delivery.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/offline_journal_delivery.dart) | 551d31f097375d4d780221c1c7bf9f673ab87ee3 |
| Reauthorization and inert dispatch | [rust/crates/platform/offline-sync/src/sync.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/sync.rs) | 0cdf819f18d2d3b6d4271f3543609cdae732451d |
| Display and no-post boundary | [apps/flutter/lib/features/books/data/offline_journal_delivery.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/offline_journal_delivery.dart) | 551d31f097375d4d780221c1c7bf9f673ab87ee3 |
| Display and no-post boundary | [rust/crates/platform/offline-sync/src/conflict.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/conflict.rs) | 479d8e8f36288a81b9a90d0cb122c6dbf5a5a213 |
| Compatibility and qualification | [apps/flutter/test/features/books/book_sync_offline_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart) | de3078b80f244742506f79722141207205ebb860 |
| Compatibility and qualification | [apps/flutter/test/features/books/offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart) | 3ddb7f8207466f079a7d3a4a134689a6e8fced61 |
