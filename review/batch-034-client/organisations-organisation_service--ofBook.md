# ofBook: Flutter client acceptance contract

**Workstream:** organisations. **Status:** Proposed / NotRun.  
**Pinned declaration:** [ofBook](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/organisations/data/organisation_service.dart#L150) at Git blob `7e60191d59a6049e86ac87f78d6a50b87bd0be7b`. No direct HTTP transport identified in the selected source block. The operation may be local or delegate through a helper; no URL or method is assumed.

## Authority and expected behavior

Organization–Book associations and current member/tenant authority are separate. Changes must retain existing record lineage and never inherit broader access by display name.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
