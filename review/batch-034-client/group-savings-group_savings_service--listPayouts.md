# listPayouts: Flutter client acceptance contract

**Workstream:** group-savings. **Status:** Proposed / NotRun.  
**Pinned declaration:** [listPayouts](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/group_savings/data/group_savings_service.dart#L164) at Git blob `b61841d3194e1d9b0d8083c43fac81a03ff234bf`. Directly referenced transport in the selected source block: GET. Literal client fragments: `/groups/$groupId/payouts`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Keep group identity and membership evidence scoped. Contributions, payout schedules and cycle observations are non-custodial and remain separate from settled financial effects. Read scheduled, observed and recognized amounts distinctly. A displayed entitlement or tranche never sends money.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
