# variance: Flutter client acceptance contract

**Workstream:** budgeting. **Status:** Proposed / NotRun.  
**Pinned declaration:** [variance](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/budgeting/data/spending_plan_service.dart#L87) at Git blob `bf662a42d3bfc23f808a6df64e41fd851cf955d4`. Directly referenced transport in the selected source block: GET. Literal client fragments: `$_base$_door/$id/variance`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Budget and spending-plan revisions are projections or approved plans. Observed actuals need independent authoritative evidence; incomplete inputs cannot be represented as recognized spending. Bind same period/currency/scope and exact actuals cut. Estimated/pending values remain labelled and excluded from actual totals.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
