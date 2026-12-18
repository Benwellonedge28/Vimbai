# pushJournalEntryToServer: Flutter client acceptance contract

**Workstream:** accounting. **Status:** Proposed / NotRun.  
**Pinned declaration:** [pushJournalEntryToServer](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/accounting_api_service.dart#L70) at Git blob `9ffe9b57247ae97bf12525dbf0b8edd459864cc2`. Directly referenced transport in the selected source block: POST. Literal client fragments: `$_baseUrl/journal-entries`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Accounting interprets client intent and exact amounts; the qualified Ledger writer independently confirms posting. Client cache, draft and local receipts remain separately labelled. Preserve exact draft/posted/reversed/provisional classifications, original operation and Book ownership. Verify successful UI does not derive commitment from acceptance or local selection. The pinned client currently maps a 409 branch to local synced state. Qualify only the exact original equivalent receipt as confirmed; another conflict or unverified outcome must not clear the pending item.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here. Related static test: [trial_balance_reads_big_money_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/accounting/trial_balance_reads_big_money_test.dart#L27). It is context, not evidence of execution or exact coverage of this method.
