# verifyReceipt: Flutter client acceptance contract

**Workstream:** npo. **Status:** Proposed / NotRun.  
**Pinned declaration:** [verifyReceipt](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/npo/data/npo_scale_service.dart#L253) at Git blob `b161f4fc50861a265e3ca17a6840bd2d5cebd944`. Directly referenced transport in the selected source block: GET. Literal client fragments: `/receipts/verify/$token`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Distinguish organization or Book membership, donor/fund restrictions, authority to view evidence and actual Ledger outcomes. No inferred custody or payment. Bind exact admitted receipt view and public/private audience under reviewed policy; no inference of posting or wider organization access.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
