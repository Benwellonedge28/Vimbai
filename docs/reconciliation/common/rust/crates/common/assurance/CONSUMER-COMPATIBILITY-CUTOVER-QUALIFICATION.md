# Batch 141 — Consumer compatibility and migration qualification

Fresh complete `rust/crates/kernel/ledger-core/Cargo.toml`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `eabaaa41ba14f10beef819f654a9e4c51fde949e`: direct path dependency `vimbai_common = { path = "../../common" }`, library and cdylib targets, empty default features. Manifest proves dependency, not actual imports or ABI compatibility. Other cohorts use inherited evidence below. No source changes.

## Preserved cohort evidence

| Consumer | Evidence | Migration contract | Blocking acceptance |
|---|---|---|---|
| Ledger Core | CE-01 manifest | Money identity; canonical bytes | lib/cdylib builds; historical hash fixtures; no kernel changes |
| Ledger Services | CE-02 manifest | typed posting inputs | duplicate submission, atomic failure, book isolation |
| Accounting | CE-03 manifest; Batch113 standards excerpt | explicit framework, rate and policy revisions | journal proposal and arbitrary-window statement comparisons |
| Treasury FX | CE-04 manifest; Batch98 exports | Money reexport; qualified FX and model APIs | type assignment, rate direction, option parity and tails |
| Wire | CE-05 manifest | exact decimal lexemes and versioned schemas | old/new decoding, malformed/null distinction, six-decimal boundary |
| Invoicing | document_money module documentation only | qualified document currency and rate | locate actual callers; compare invoice and posting interpretations |
| Taxation | Batch111 rates source | historical jurisdiction and rate selection | unknown rate rejection; inclusive-end migration; gross/net conservation |
| Inventory | Batch114 historical design excerpt only | typed quantity and commodity evidence | fresh consumer inspection; stock and cost reconciliation |
| Analytics | Batch112 historical design excerpt only | classification references and Statistics | fresh source inventory; historical metric comparisons |

## Individual cutover requirements

| Cohort | Compatibility check | Stop condition | Recovery |
|---|---|---|---|
| Ledger Core | Build lib and cdylib; compare original committed byte fixtures and verify historical chain | Any changed historical commitment or unapproved public signature | Keep original reader and release; never rewrite entries |
| Ledger Services | Compare typed posting proposals, retry identity and atomic failure | Duplicate posting or partial commit | Restore routing; reconcile via authoritative ledger |
| Accounting | Compare arbitrary-window reports under pinned policy editions | Unexplained report delta | Keep original policy reader and investigate |
| Treasury FX | Verify Money type identity and rate direction, missing rate and tail behaviour | Implicit parity or incompatible type | Retain compatibility facade for historical reads |
| Wire | Compare exact decimal lexemes, schema editions and duplicate-key rejection | Lossy conversion or ambiguous presence | Preserve original bytes; reject unsupported new inputs |
| Invoicing | Locate actual callers; compare document totals and posting proposals | Missing caller inventory or mismatched currency | Retain original document reader |
| Taxation | Compare effective-date and jurisdiction evidence; gross/net conservation | Silent default rate or unqualified boundary change | Preserve historical rate edition |
| Inventory | Locate actual quantity/cost imports; compare movement and cost reconciliation | Unit mismatch or unexplained stock delta | Preserve movement evidence and old reader |
| Analytics | Locate actual classification/statistics imports; compare versioned metrics | Unexplained historical metric delta | Retain old metric edition |

## Legacy API gates

Root exports Money, MoneyError and service_id retain identity. The seven legacy root functions remain available until complete call-site inventory and approved retirement. Do not equate existing floating-point output with correct authoritative arithmetic: distinguish intended correction from regression, record exact expected differences and policy edition. No dual posting during shadow evaluation. Unknown offline versions block retirement; retain historical readers and use explicit version negotiation. Rollback changes routing, not committed facts. Require signed-off evidence per cohort: source revision, imports, target and features, fixtures and digests, expected versus observed outputs, error mapping, rollback drill and approval. None of nine cohorts is qualified for cutover. No actual import audit, compilation or migration executed in this batch.
