# reconcileTransaction: Flutter client acceptance contract

**Workstream:** banking. **Status:** Proposed / NotRun.  
**Pinned declaration:** [reconcileTransaction](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/banking/data/banking_api_service.dart#L132) at Git blob `c020b2dabd289e739ba9b34bfda039f23cb1e5d4`. Directly referenced transport in the selected source block: POST. Literal client fragments: `$_bankingServiceUrl/transactions/$transactionId/reconcile`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

The client requests or reads scoped bank observations. It does not open external accounts, move funds, prove settlement or imply Accounting commitment. Compare the exact source observation and Ledger/statement cut before presenting a match as qualified. Reconciliation status and recognized adjustment remain separate.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
