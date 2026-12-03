# Database source directory integration contract

Status: D2 candidate, unclaimed local design; not frozen. Source baseline 0801fdb6807c99f985a6a8ace878cf9de42345c6. Evidence: lib.rs blob b580d226d0d5bc4027d13eba17136b2f475035cc, characters 60001–72000 inspected in this batch. Remaining source and consumers require review.

## Authority and dependency order
Parent DESIGN.md owns storage architecture. lib.rs owns public storage boundary; columns.rs owns validated projections; amounts.rs and read.rs delegate exact values to common; query.rs owns typed filters and pagination; migrations.rs owns schema transitions; shared.rs owns Book-shared access; write.rs owns receipt projection. sqlite.rs and postgres.rs implement the same transactional contract; neo4j_client.rs and file.rs remain legacy migration adapters until capability evidence supports more. fake.rs supplies deterministic test behavior, dump.rs owns snapshot interchange, choose.rs selects a verified backend. No adapter owns accounting policy or identity issuance.

## Proposed integration interfaces
Use opaque AuthorizedBookScope and AuthorizedPlatformOperation from the authorization boundary, never construct from request strings. Bind deployment, Book, principal, action, kind, policy revision, membership revision and expiry. Backend receives a validated operation with immutable record key, expected revision, schema revision and idempotency digest. Return committed receipt or typed failure including UnknownCommit; resolve unknown outcomes by receipt lookup before retry. Cross-Book membership discovery accepts only verified subject and returns authorized membership projections, not arbitrary property queries. Platform operations require deployment-scoped grants, separate from Book grants. No generic escape hatch for domain callers.

## Read and mutation algorithms
Resolve kind and scope; validate schema and allowlisted fields; select a coherent snapshot; execute indexed predicates on every endpoint of a relationship; verify cardinality; project only permitted fields. For unique reads, zero means NotFound, one means success, more means IntegrityViolation; do not select first. For list reads use stable composite ordering and snapshot-bound continuation, never silently truncate. Account line reads verify parent, line and account share deployment and Book, and line belongs to the requested parent kind. Deduplicate by scoped line identity, not amount. Reject inconsistent edges and record evidence without leaking foreign data.

For mutations begin transaction; recheck authorization and record revision; reject ownership, kind and ID changes; apply validated patch; check affected cardinality and referential invariants; append audit and receipt; commit. Zero affected rows is NotFound or revision conflict, not success. A delete with dependencies follows explicit domain policy, never generic detach for posted records. Restore uses a distinct scoped staging capability and cannot reuse unrestricted platform creation. Identity lookup uses a dedicated unique normalized index, with secrets excluded from ordinary projections.

## Security, resilience and resources
Treat payload, filters, stored rows and backend errors as untrusted. Bind values; resolve identifiers only from registry. Return stable redacted errors and correlation IDs; privileged evidence is separately protected. Scope quotas, pagination, cancellation and transaction deadlines are deployment policies; no fixed business ceilings. On partition or uncertain commit fail closed for mutations; allow explicitly marked authorized snapshot reads only. Offline grants require local revocation policy and pinned revisions. Recovery validates receipt, schema, scope and audit chain before activation. Safe Rust application code; external driver trust boundaries separately audited.

## Acceptance and freeze gates
1. Foreign parent with local account edge cannot expose a line.
2. Foreign line with local parent is rejected.
3. Duplicate unique lookup returns integrity error.
4. Missing delete never returns committed success.
5. Ownership and ID patch rejected before mutation.
6. Stale revision leaves all records unchanged.
7. Arbitrary cross-Book property lookup denied.
8. Book grant cannot invoke platform lookup or restore.
9. Pagination ties return every row once at pinned snapshot.
10. Lost commit acknowledgement resolves same receipt without duplicate write.
11. Audit failure rolls back mutation.
12. Backend error containing credentials is redacted.
13. SQLite and PostgreSQL pass same fault-injection corpus.
14. Unsupported legacy capability fails before writes.
Freeze only after actual consumers, nested instructions, backend SQL, public types and migration compatibility are reconciled; runtime conformance is separate.
