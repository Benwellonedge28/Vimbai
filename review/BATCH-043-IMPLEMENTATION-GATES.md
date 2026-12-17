# Batch 043: Implementation acceptance for compatibility, migration and recovery

**Status: design contract, NotRun.** This batch adds synthetic verification contracts, not production behavior, software changes, deployment approval or evidence of a successful test. Use [the case register](BATCH-043-ACCEPTANCE-INDEX.md) to select applicable cases. Preserve safe Rust and one paired contract per Rust implementation file; this ZIP contains Markdown only.

## Required implementation record

Before implementing a change, record: stable feature/route ID, exact current behavior source and artifact digest, target behavior and artifact, owning authority and scope, admitted data/wire format versions, exact legacy and target test inputs, data cut, expected outcome class, independent owner state/receipt readback, and ambiguity/failure handling. Do not use an undocumented placeholder for an absent interface. Where the candidate assumes features not present in the pinned repository, test qualified baseline first and implement the target profile behind an inactive capability boundary.

Per affected scope store or prove the exact mapping from old identity and revision to new identity and revision. Keep the mapping evidence immutable once adopted. For financial fields, preserve explicit denomination, amount role, coefficient and precision, effective time, recorded time, origin, residual allocation and required policy. Textual labels, rounded totals and altered authorization do not demonstrate equivalence. Backwards reader, backwards writer and rollback-reader compatibility are independent. Do not choose a writer if a mapping has not proved the required direction.

## Sequence and independent gates

| Gate | Observe and compare | Stop condition |
|---|---|---|
| G1: characterize | Capture both the old admitted response and an independent owner observation for fixed inputs, method, alias, schema and profile. Identify known legacy compatibility placeholders without treating them as true outcomes. | Unsupported route, no baseline evidence, unknown owner or unexplained wire/output difference. |
| G2: preflight | Resolve tenant/Book and active authorization, prove supported artifacts and protocol, stage deterministic mappings at old qualified cut, compute data and receipt coverage. | Any required mapping missing or ambiguous; no egress, posting or cutover. |
| G3: stage isolated | Restore and replay only in an isolated candidate for the exact profile. Inspect actual archive bytes, selected records, immutable history, exact monetary values and original operation receipts. | Metadata hash alone, partial history, unknown lineage or incorrect tenant. |
| G4: fence and catch up | Keep one current writer authority. Verify the old writer is fenced, drain admitted work, retain unresolved original IDs, match final cut, consent and current policy. | Moving frontier, unknown admitted effect without retained resolver or stale authority. |
| G5: approve candidate | Compare exact staged executable/image, migration/config, provider profile and release evidence; all applicable checks executed, with independent witnesses. | NotRun, Blocked, Failed, skipped required job, artifact mismatch or missing approval leaves candidate inactive. |
| G6: authorized activation | Select a single qualified new generation at a durable transition, preserve old reader/history where approved, and observe client response plus owner independently. | Failure to release only the intended scope or recheck policy: pause new admissions and preserve original effects. |
| G7: recovery/rollback | Restore reader or prior writer only when all current accepted history is interpretable/proved. Otherwise fence further writes and use separately approved forward repair. | Do not restore old binary over newer accepted business effects or infer a successful test means deployment happened. |

### A common outcome vocabulary

Keep pre-dispatch refusal (known no effect), staged, submitted, uncertain post-dispatch, and independently confirmed terminal outcomes distinct. Partial or absent required coverage is not qualified empty. A successful HTTP response, a delivery/scheduled ACK, a report-shaped object, a matching balance or a checksum from metadata does not establish durable commitment. Retrieve unknown results with exact original scope, owning operation ID, semantics and digest. Never resolve ambiguity by dispatching a new mutation. Retry only when the responsible owner or protocol proves the stage is retryable and the submitted intent remains unchanged.

| Area | Evidence slices that cannot be substituted |
|---|---|
| Database and Data | Current source cut; authenticated actual archive bytes; isolated restore; authoritative receipt readback; eligibility of old and target writers. |
| CI/CD and Gateway | Exact candidate/config and tested profile; actual required job executions; protected promotion approval; real route/alias observation and independent owner receipt. |
| Clients and Books | Persisted local draft; device/scope qualification; acknowledged sync transport; owner-adopted change; typed archive/restoration compatibility across device/release. |
| Catalogue, Inventory, Costing | Stable product, unit and lot identities; physical position and ownership; cost-layer depletion; separate accounting treatment and posted receipt. |
| Integrations, Webhooks, Events | Original source and digest; recipient/consent; transport completion; consumer/operation durable outcome; separately authorized projection. |
| API and Finance | Stable alias+method, exact amount and scoped result, existing wire compatibility, authorization and real Ledger authority. Plain response shape is not an effect claim. |
| Accounting and Ledger Services | Original journal intent, immutable account/chart refs, calendar/time basis, ordering, links and reversals, exact approved original receipts. No reset by replay. |

No actual repository write, external delivery, CI job, staging activation, live provider test or production data restoration was performed. Release only after the owning teams implement and execute applicable cases under approval.
