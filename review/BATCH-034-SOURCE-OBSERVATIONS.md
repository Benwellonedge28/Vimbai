# Batch 034: observed Flutter boundaries

Static reading only; not executed on device, emulator or server, and not evidence of a live deployment.

- [No engine during Book creation](../review/batch-034-client/books-book_sync_service--createBook.md): Pinned fixture expects OfflineException, not successful local Book creation. Hustle remains a proposed profile; offline-created Books require a separate admitted local creation and restart qualification.
- [Replay acceptance](../review/batch-034-client/accounting-accounting_api_service--pushJournalEntryToServer.md): Pinned journal push treats a 409 branch as locally synced. Before qualifying this path, distinguish a proven equivalent original receipt from an unrelated conflict; do not clear unresolved operations.
- [Transport is not applied state](../review/batch-034-client/sync-sync_service--syncAll.md): Capture original scoped request, provisional local state and durable owner receipt independently. A local queue badge does not certify backlog at server.
