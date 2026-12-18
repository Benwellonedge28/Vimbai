# acceptInvite: Flutter client acceptance contract

**Workstream:** books. **Status:** Proposed / NotRun.  
**Pinned declaration:** [acceptInvite](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart#L745) at Git blob `25d35342706788fcac4373d5fdd6a00115204150`. Directly referenced transport in the selected source block: POST. Literal client fragments: `/books/$bookId/members/accept`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Book access and active-scope selection are server-authoritative. Client cache, invitations, device evidence and pending sync do not grant ownership or imply receipt application. Bind intended Book and candidate subject without implying membership accepted; verify current authority during any later acceptance or key handoff.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here. Related static test: [book_sync_offline_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart#L40). It is context, not evidence of execution or exact coverage of this method.
