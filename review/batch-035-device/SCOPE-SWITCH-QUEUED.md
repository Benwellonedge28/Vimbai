# SCOPE-SWITCH-QUEUED

**Status:** Proposed / NotRun. Design/context: [Android design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/ANDROID-DESIGN.md); [pinned remote-unreachable creation test](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart).

## Synthetic fixture

Queue draft in Book A, switch to same-label Book B, then reconnect and resolve original request.

## Expected result and independent witness

Authoritative queue linkage remains A and B can't inspect or clear A. A stale original scope isn't replaced by active scope.

Record build, profile, exact original intent, owner cut/receipt and audience. Use isolated devices or fixtures and never real account credentials, transactions, payments, storage or publication. No successful implementation or launch implication.
