# Batch 030: observed compatibility boundaries

All observations are static against exact source. No runtime or live gateway behavior was tested.

| Source distinction | Preservation consequence |
|---|---|
| [Shared handlers across mounts](../review/batch-030-routes/documents-post-post_document.md) | The flat file routes and the /document/documents routes share explicitly registered delegates. The /documents financial-state-machine addresses are different. |
| [Distinct selectors](../review/batch-030-routes/costing-post-overhead_base_rate-0.md) | The overhead and apportionment wrappers pass distinct selector inputs; callbacks sharing a function are not necessarily aliases. Retain each controlled basis. |
| [Method variants](../review/batch-030-routes/company-post-pay_dividend.md) | Pinned company-accounting dividend pay registration accepts both POST and PUT on the service-root path, and PUT on the matching /records path. Compare evidence for supported method/address combinations separately; do not infer /records POST. No payment initiation is implied. |
| [Report response shapes](../review/batch-030-routes/reporting-post-post_report_schedule.md) | The pinned report generate/schedule HTTP adapters delegate to legacy response-shape methods; a response label is not proof of actual document generation or registered future run. |
