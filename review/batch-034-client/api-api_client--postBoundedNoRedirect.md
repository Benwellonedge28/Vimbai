# postBoundedNoRedirect: Flutter client acceptance contract

**Workstream:** api. **Status:** Proposed / NotRun.  
**Pinned declaration:** [postBoundedNoRedirect](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/api_client.dart#L111) at Git blob `c345d7e6c6c7ea179dbc002543876f238ff67b25`. No direct HTTP transport identified in the selected source block. The operation may be local or delegate through a helper; no URL or method is assumed.

## Authority and expected behavior

This low-level boundary transports bytes and returns a response, not an admitted business outcome. Keep timeout, refusal and unknown post-dispatch state distinct. Exercise only an authorized synthetic origin; retain response budget and redirect refusal, without recording scoped bearer material. No resource or posting qualification from receipt.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here. Related static test: [api_client_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/core/api_client_test.dart#L17). It is context, not evidence of execution or exact coverage of this method.
