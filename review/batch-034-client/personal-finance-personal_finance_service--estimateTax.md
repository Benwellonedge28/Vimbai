# estimateTax: Flutter client acceptance contract

**Workstream:** personal-finance. **Status:** Proposed / NotRun.  
**Pinned declaration:** [estimateTax](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/personal_finance/data/personal_finance_service.dart#L194) at Git blob `04c4703b79d167371fda6cf0dfccadf7e5c4137b`. Directly referenced transport in the selected source block: POST. Literal client fragments: `/tax/estimate`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Client handles observations and analytical models. Account, debt, recurring and portfolio records must not be presented as custody, payments or real investment trades. Tax estimate inputs are explicitly sourced and versioned. A displayed approximation is not legal determination, liability, filing or payment.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
