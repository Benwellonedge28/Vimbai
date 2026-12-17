# pendingCount: Flutter client acceptance contract

**Workstream:** sync. **Status:** Proposed / NotRun.  
**Pinned declaration:** [pendingCount](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/offline/sync_service.dart#L55) at Git blob `44c3fe0f8493b59d56af609637a489770355ab27`. No direct HTTP transport identified in the selected source block. The operation may be local or delegate through a helper; no URL or method is assumed.

## Authority and expected behavior

The client maintains a queue and cached projection, not financial authority. Preserve original operation identity and Book while refreshing known outcomes. Badge counts are local queue observations, not a count of confirmed server effects or a globally complete synchronization frontier.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here. Related static test: [offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart#L1). It is context, not evidence of execution or exact coverage of this method.
