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
