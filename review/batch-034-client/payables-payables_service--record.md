# record: Flutter client acceptance contract

**Workstream:** payables. **Status:** Proposed / NotRun.  
**Pinned declaration:** [record](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/data/payables_service.dart#L161) at Git blob `ccfbdd7cac0bfea5cd2340fd8801833538fa9b90`. Directly referenced transport in the selected source block: POST. Literal client fragments: `$_base$_door/transactions`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Keep obligation projections separate from recognized financial balance. Review state never initiates payment and does not replace settlement evidence.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
