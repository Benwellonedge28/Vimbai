# makePrivate: Flutter client acceptance contract

**Workstream:** organisations. **Status:** Proposed / NotRun.  
**Pinned declaration:** [makePrivate](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/organisations/data/organisation_service.dart#L107) at Git blob `7e60191d59a6049e86ac87f78d6a50b87bd0be7b`. Directly referenced transport in the selected source block: DELETE. Literal client fragments: `${AppConfig.apiUrl}/identity/organizations/$organisationId/books/$bookId`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Organization–Book associations and current member/tenant authority are separate. Changes must retain existing record lineage and never inherit broader access by display name. Keep access and visibility transition current while preserving autonomous record ownership and obligations. Don't emulate protected access selection purely on client.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
