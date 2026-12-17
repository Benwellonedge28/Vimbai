# postRun: Flutter client acceptance contract

**Workstream:** payroll. **Status:** Proposed / NotRun.  
**Pinned declaration:** [postRun](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payroll/data/payroll_service.dart#L299) at Git blob `ce8e3244b13c0a07e91bd989a35cca578166f06d`. Directly referenced transport in the selected source block: POST. Literal client fragments: `$_base/accounting/payroll`. These are client expressions, not resolved gateway routes.

## Authority and expected behavior

Payroll records and amounts require approved employee-specific scope and exact values. Local calculation/approval cannot prove postings or disbursement. Verify independently witnessed committed posting receipt tied to original run. Retry resolves same intent rather than issuing another payroll operation.

## Implementation and qualification

Keep unsupported/unknown and refused outcomes distinct from empty success. Recheck app state after an ambiguous transport response before retrying. Use only synthetic scoped inputs. Capture actual encoded request and admitted client configuration, typed response/error class and precise rendered state; compare against an independently qualified server route and owner evidence where applicable. A client helper, mock response or locally saved object does not prove a deployed endpoint, durable state or external effect. Do not infer base URL, gateway rewrite or server profile not verified here.
