# pushAccountToServer: Flutter client acceptance contract

**Workstream:** accounting. **Status:** Proposed / NotRun.  
**Pinned declaration:** [pushAccountToServer](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/accounting_api_service.dart#L377) at Git blob `9ffe9b57247ae97bf12525dbf0b8edd459864cc2`. Directly referenced transport in the selected source block: POST. Literal client fragments: `$_baseUrl/accounts`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Accounting interprets client intent and exact amounts; the qualified Ledger writer independently confirms posting. Client cache, draft and local receipts remain separately labelled. Keep account identity distinct from display text, preserve history and scope, and do not upgrade local account metadata into authority for new posting. Preserve the exact original account and Book association when resolving an already-present response; cross-scope or non-equivalent conflict is not acceptance.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here. Related static test: [trial_balance_reads_big_money_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/accounting/trial_balance_reads_big_money_test.dart#L27). It is context, not evidence of execution or exact coverage of this method.
