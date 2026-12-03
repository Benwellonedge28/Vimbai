# src/neo4j_client.rs — implementation contract

Source: `rust/crates/adapters/database/src/neo4j_client.rs`. Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `b859fd01d0fb627db1a5986080938560488e56b4`. Complete source inspection; proposed D2 candidate, unclaimed local draft. D4 requires consumer and backend reconciliation.

## Authority and existing behaviour
Legacy Neo4j adapter, not deployment selection authority. Existing Neo4jConfig exposes password and derives Debug; parse_uri uses prefix stripping and last colon, connect returns driver without verified readiness; run retries with default exponential backoff; all_edges filters malformed rows; create_edge matches bare IDs and does not confirm endpoints. Numeric conversion may lose precision; unsupported values stringify Debug. capabilities declares transactions false. Preserve ADR-007 selection policy; do not promote this adapter to production transaction authority without evidence.

## Proposed interfaces and algorithm
`LegacyConnectionConfig` contains validated endpoint, database, credential reference, TLS policy and bounded retry policy; secret resolution occurs at connect, redacted diagnostics only. `connect_verified(config, secrets, budget) -> Result<LegacyReader, LegacyError>` validates URI scheme, IPv6, port, host, database and TLS trust; performs authenticated readiness and schema capability probe. No silent plaintext downgrade or default credential. `read_page(snapshot, cursor, budget) -> Result<LegacyPage, LegacyError>` uses registered query templates and parameters; validate labels against registry, not character set alone. `decode_value(value, schema, budget) -> Result<PortableValue, ConversionError>` preserves supported typed values; rejects unsupported or nonfinite values with protected location evidence. Financial floats are legacy evidence, not proof of original decimal precision. Edge enumeration fails on malformed endpoint or type; composite scope and kind identify endpoints, require exactly one match. Legacy write/import only through explicit restore authority; check returned affected count. Retry read operations within deadline, retry mutation only with durable idempotency or proven no commit; ambiguous outcomes require reconciliation. Snapshot export must refuse completeness when consistency cannot be established; use controlled quiescence where supported and verified.

## Integration and resilience
Graph owns semantic operations, dump owns export format, choose owns backend policy. Migration tool consumers and driver TLS/transaction support must be reviewed. Bound connections, query bytes, response pages, nesting and retries by deployment policy; release connections on cancellation. No credentials, DSN or raw driver payload in public errors. Preserve source on migration failure; no automatic fallback. Safe Rust boundary includes audited external driver and transitive dependencies.

## Acceptance criteria
1. Debug and errors redact passwords and connection secrets.
2. Invalid URI, port and ambiguous endpoint fail validation.
3. TLS failure cannot downgrade silently.
4. Failed authentication cannot report ready.
5. Malformed edge rows cause explicit export failure.
6. Ambiguous or missing edge endpoints cannot report successful restoration.
7. Unsupported value types are preserved explicitly or rejected, never silently stringified.
8. Financial values cannot silently round through floating-point conversion.
9. Ambiguous mutation outcome is not blindly retried.
10. Legacy adapter cannot satisfy transactional deployment requirements without verified capability evidence.
