# Signature migration gates 114
Preserve all 13 entry points until caller migration is proven. Proposed destinations, not implemented APIs.

| Symbol | Destination | Gate |
|---|---|---|
| create_entity | perspectives/consolidation.rs | authoritative entity reference, no duplicate identity registry |
| list_entities | api/queries.rs | authorized group snapshot |
| create_transaction | perspectives/consolidation.rs | stable occurrence identity and evidence |
| list_transactions | api/queries.rs | scoped snapshot and pagination |
| match_transactions | perspectives/consolidation.rs | consume Ledger Services matching evidence; accounting decides elimination |
| list_eliminations | perspectives/consolidation.rs | perimeter, revision and completeness |
| allocate_price | treatments/revenue.rs | selected basis; delegate reusable arithmetic; conserve total |
| recognise | treatments/revenue.rs | explicit partial effect identity and remaining obligation; no implicit full recognition |
| create_contract | treatments/revenue.rs | accounting assessment referencing authoritative contract |
| recognise_revenue | engine/recognition.rs | stable recognition identity, validated intent, durable receipt |
| list_contracts | api/queries.rs | arbitrary entity scope, compatibility for company_id |
| revenue_summary | statements/performance.rs | committed snapshot, no projections as actual |
| required_amount | compatibility/legacy_api.rs | canonical Money parsing; explicit missing/invalid error |

Retain legacy Graph/BookScope/Value/StoreError adapters until verified callers migrate. Do not bypass trusted context or invent a new ledger. Common and Calculations design contracts remain frozen. No upstream Rust inspected. No tests executed.
