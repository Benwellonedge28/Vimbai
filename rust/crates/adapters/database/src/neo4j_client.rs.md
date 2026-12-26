# neo4j_client.rs design contract

**Contract:** TRUST7-014 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/neo4j_client.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use scoped typed parameters and declared qualified effects; graph projection is not journal authority.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GraphProjectionIncomplete is not verified empty. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-014-A1

Interrupt paging and verify no complete projection or ledger write. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Legacy graph extract endpoint completeness

### Ownership

This file owns directed edge projection from legacy Neo4j rows.

### Does not own

This file does not own migration authorization, provider readiness or active target selection.

### Invariants

The compatibility iterator returns only rows with text endpoints and relation labels. A qualified export must account separately for rejected rows and endpoints omitted from the exported record set; the filtered edge list alone cannot certify completeness.

### Integration

~~~text
Legacy Neo4j relationship query
   ↓
Legacy graph extract endpoint completeness
   ↓
Migration completeness verifier
~~~

### Scalability

Reconcile endpoint membership in bounded batches and keep one explicit incomplete state until all source edges are accounted for.

### Determinism

Compare directed triples by exact source identifiers and type, not provider row order or record count.

### Resource safety

Do not auto-create a dummy endpoint or send incomplete destinations to activation.

### Errors

Distinguish provider query failure from extract incomplete due to an omitted endpoint or malformed row.

### Serialization

Preserve ordered from/to identifiers and relation type; quarantine diagnostics carry scoped row identifiers without raw connection details.

### Testing

Proposed; NotRun. Produce a legacy edge A → B where B is filtered from the record extract. Even when all remaining counts match the advertised subset, require incomplete status and assert no target activation.

Provenance: pinned owner source, line 127; original design case `rust/crates/adapters/database/DATABASE-PROVIDER-ACCEPTANCE-109.md#DB109-04`.

---

## Reconciled contract: src/neo4j_client.rs — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## src/neo4j_client.rs — implementation contract

Source: `rust/crates/adapters/database/src/neo4j_client.rs`. Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `b859fd01d0fb627db1a5986080938560488e56b4`. Complete source inspection; proposed D2 candidate, unclaimed local draft. D4 requires consumer and backend reconciliation.

### Authority and existing behaviour
Legacy Neo4j adapter, not deployment selection authority. Existing Neo4jConfig exposes password and derives Debug; parse_uri uses prefix stripping and last colon, connect returns driver without verified readiness; run retries with default exponential backoff; all_edges filters malformed rows; create_edge matches bare IDs and does not confirm endpoints. Numeric conversion may lose precision; unsupported values stringify Debug. capabilities declares transactions false. Preserve ADR-007 selection policy; do not promote this adapter to production transaction authority without evidence.

### Proposed interfaces and algorithm
`LegacyConnectionConfig` contains validated endpoint, database, credential reference, TLS policy and bounded retry policy; secret resolution occurs at connect, redacted diagnostics only. `connect_verified(config, secrets, budget) -> Result<LegacyReader, LegacyError>` validates URI scheme, IPv6, port, host, database and TLS trust; performs authenticated readiness and schema capability probe. No silent plaintext downgrade or default credential. `read_page(snapshot, cursor, budget) -> Result<LegacyPage, LegacyError>` uses registered query templates and parameters; validate labels against registry, not character set alone. `decode_value(value, schema, budget) -> Result<PortableValue, ConversionError>` preserves supported typed values; rejects unsupported or nonfinite values with protected location evidence. Financial floats are legacy evidence, not proof of original decimal precision. Edge enumeration fails on malformed endpoint or type; composite scope and kind identify endpoints, require exactly one match. Legacy write/import only through explicit restore authority; check returned affected count. Retry read operations within deadline, retry mutation only with durable idempotency or proven no commit; ambiguous outcomes require reconciliation. Snapshot export must refuse completeness when consistency cannot be established; use controlled quiescence where supported and verified.

### Integration and resilience
Graph owns semantic operations, dump owns export format, choose owns backend policy. Migration tool consumers and driver TLS/transaction support must be reviewed. Bound connections, query bytes, response pages, nesting and retries by deployment policy; release connections on cancellation. No credentials, DSN or raw driver payload in public errors. Preserve source on migration failure; no automatic fallback. Safe Rust boundary includes audited external driver and transitive dependencies.

### Acceptance criteria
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
