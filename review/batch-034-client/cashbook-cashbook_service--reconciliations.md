# reconciliations: Flutter client acceptance contract

**Workstream:** cashbook. **Status:** Proposed / NotRun.  
**Pinned declaration:** [reconciliations](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/cashbook/data/cashbook_service.dart#L308) at Git blob `4f83f939aaf66b99bd6eef046535feb6cf1e2277`. Directly referenced transport in the selected source block: GET. Literal client fragments: `$_base/reconciliations?bank_account=${Uri.encodeQueryComponent(accountCode)}`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Cashbook preserves user-entered observations and exact currency, plus the writer's independent recognition. It does not initiate funds movement. Preserve candidate match, approved reconciliation and journal recognition as distinct. Compare independent source cuts before showing complete.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
