# Ownership

This file owns the proposed Sync Server crate-level compatibility composition and exactly 47 declared family interfaces from [Sync Server master](../SYNC-SERVER-DESIGN.md#L576). The current `main.rs` and active `surface.rs` remain the operative source at pinned main; no `lib.rs` implementation is introduced. All 538 declared descendant roles have owner-local documentary coverage in this batch, including 537 new companion designs and one append-only existing surface façade mapped to its future role. The source root's public composition and child interfaces remain to be implemented and tested.

Exact root family design references:

- [`rust/apps/sync-server/src/foundation/mod.rs.md`](foundation/mod.rs.md) SHA-256 `1b81534b9217f42b88b2f665b5c01cdadbd263bc6ae5a0405923f658bf90737e`
- [`rust/apps/sync-server/src/cli/mod.rs.md`](cli/mod.rs.md) SHA-256 `1db7fb9ba5ceba4c76581400498cabe26ea5b49cf1c60b026e3ee82af657429d`
- [`rust/apps/sync-server/src/configuration/mod.rs.md`](configuration/mod.rs.md) SHA-256 `b1c17c46deb78c69e2865cb1aebf7e84401d932f36f84e86cca4c864d40caba4`
- [`rust/apps/sync-server/src/bootstrap/mod.rs.md`](bootstrap/mod.rs.md) SHA-256 `e846c7c124a5bcef94e3da76de51b49eed384e89c2093778da20fda904b88c9d`
- [`rust/apps/sync-server/src/lifecycle/mod.rs.md`](lifecycle/mod.rs.md) SHA-256 `22284608a663085ff132251dd66061e4119a889006e8bdaf72bce62d99d4b4a4`
- [`rust/apps/sync-server/src/hosting/mod.rs.md`](hosting/mod.rs.md) SHA-256 `d8fb9cd79246210b0871f139fab8432ff8d50ddc82a09d5fa65959f9a307576e`
- [`rust/apps/sync-server/src/listeners/mod.rs.md`](listeners/mod.rs.md) SHA-256 `8213a30271767d09c66e1e53891272142e596a916618a919e6389a6b8a710552`
- [`rust/apps/sync-server/src/surface.rs.md`](surface.rs.md) SHA-256 `94d2f9cf86f4194313ac710b5ba932ba52624266564026ca635768760ce4f6b4`
- [`rust/apps/sync-server/src/routing/mod.rs.md`](routing/mod.rs.md) SHA-256 `61b6e3506590be7bce14f490ae4bace02094dbfae2a58c230b21677ba3d1a780`
- [`rust/apps/sync-server/src/transport/mod.rs.md`](transport/mod.rs.md) SHA-256 `6c4cbd5719029220cc73cb7ff450096113657ec9f14404f17f4cade6f0772cb1`
- [`rust/apps/sync-server/src/protocol_binding/mod.rs.md`](protocol_binding/mod.rs.md) SHA-256 `e5f0d4e6315f6fbbc59e9bcb4424775a341307a14c7ecd0c00fc4595a589fe49`
- [`rust/apps/sync-server/src/connections/mod.rs.md`](connections/mod.rs.md) SHA-256 `1405eb49b8b8f194183ad9df345839c5cafc7a9d852bf181e3a193968344843b`
- [`rust/apps/sync-server/src/sessions/mod.rs.md`](sessions/mod.rs.md) SHA-256 `d3781cbedb55e061e67f52a4bd8f5ef113a4b5322bebe3feb45ce49767171d1a`
- [`rust/apps/sync-server/src/negotiation/mod.rs.md`](negotiation/mod.rs.md) SHA-256 `edfe12432db4302067d26b73c4873577bf5e7abbede7128d1cc5dec5366b3331`
- [`rust/apps/sync-server/src/admission/mod.rs.md`](admission/mod.rs.md) SHA-256 `6a8aa364a93d38493ecd891f253f31bc843a3908d0670e91e502b15da5547b82`
- [`rust/apps/sync-server/src/request/mod.rs.md`](request/mod.rs.md) SHA-256 `8af796663d26c40593e6e685565a6601406f2d9f5dfcaf62998ffad47424e739`
- [`rust/apps/sync-server/src/response/mod.rs.md`](response/mod.rs.md) SHA-256 `16edb74ae1dbc00078129408e962cf78ed78bd8ebbe4e974e09308387bfa2e0d`
- [`rust/apps/sync-server/src/synchronisation/mod.rs.md`](synchronisation/mod.rs.md) SHA-256 `568afa9d5d2937e851fc2657e48e88d1791bacef2b6dcb9c6f167506923ba378`
- [`rust/apps/sync-server/src/streaming/mod.rs.md`](streaming/mod.rs.md) SHA-256 `d6bb12a723a4dcf95c5cf8c53004691c72837d061b31ca83009249ec604ee6cc`
- [`rust/apps/sync-server/src/subscriptions/mod.rs.md`](subscriptions/mod.rs.md) SHA-256 `00fda703ce4c1cfac452472446fd6c130fe8d05a53d27fec1fdbc0d74cfe7f4b`
- [`rust/apps/sync-server/src/content_binding/mod.rs.md`](content_binding/mod.rs.md) SHA-256 `d4b1abf813b510e94f477061078a6763cf1db4a91ff1de768ddd07e61d9545bc`
- [`rust/apps/sync-server/src/device_binding/mod.rs.md`](device_binding/mod.rs.md) SHA-256 `336402c1b89384cb66ba120a5ff38c63863a415fd9e7dd5825316dddc11dec6f`
- [`rust/apps/sync-server/src/book_binding/mod.rs.md`](book_binding/mod.rs.md) SHA-256 `068c2cd60f6f5659a54c8681955235639cd95ee63c6c78d7c650bb535399aad1`
- [`rust/apps/sync-server/src/identity_binding/mod.rs.md`](identity_binding/mod.rs.md) SHA-256 `aa9c604b997a809483dc63b53ee63f69e481b46541ec932c0bcffed425f90e7f`
- [`rust/apps/sync-server/src/access_control_binding/mod.rs.md`](access_control_binding/mod.rs.md) SHA-256 `56f2d63fcef9ee27c94733da8c1c37f9ed283f28785c4c455c07cdb3ed0a331c`
- [`rust/apps/sync-server/src/security_binding/mod.rs.md`](security_binding/mod.rs.md) SHA-256 `3f90765a5239ae373be058d4204fba084d73e2d231a960f413b7f0b114c9c34a`
- [`rust/apps/sync-server/src/tenancy_binding/mod.rs.md`](tenancy_binding/mod.rs.md) SHA-256 `4be0c024916ede790fe33d082fcbdd822125d921230d55d4df04ad3be5edc574`
- [`rust/apps/sync-server/src/application_binding/mod.rs.md`](application_binding/mod.rs.md) SHA-256 `6b6c418df6bf104b8f7d4d00c1cfce7bcfcaf8081079a86e12432b7c3d0a6d7c`
- [`rust/apps/sync-server/src/offline_sync_binding/mod.rs.md`](offline_sync_binding/mod.rs.md) SHA-256 `3ef220dff5727b1289e5baa624761296a8c723c21c78b8df34c013075128f49b`
- [`rust/apps/sync-server/src/gateway_binding/mod.rs.md`](gateway_binding/mod.rs.md) SHA-256 `71ef1998ec074a1414cdf864e0e8b0d63a050f3d5f1692416560b8ad2f29b9ed`
- [`rust/apps/sync-server/src/wire_binding/mod.rs.md`](wire_binding/mod.rs.md) SHA-256 `efc67319ce1f065d8935dc461ce0faae024f2c098426cbd5587efb805410a099`
- [`rust/apps/sync-server/src/storage_binding/mod.rs.md`](storage_binding/mod.rs.md) SHA-256 `20830cc18acad7de31d0887fb1b4b222b34ccee016978d54b453ef953de6b12c`
- [`rust/apps/sync-server/src/runtime_binding/mod.rs.md`](runtime_binding/mod.rs.md) SHA-256 `2dd6006078fa46c1e6efe9b7611151ce7124accf3cf84e0b2067fd1c4d7d1eeb`
- [`rust/apps/sync-server/src/federation_binding/mod.rs.md`](federation_binding/mod.rs.md) SHA-256 `97eaddad4bbbd4c1ebbf0f52b0809e28963c54902e7e419a177d43c9edfb5a2e`
- [`rust/apps/sync-server/src/distributed/mod.rs.md`](distributed/mod.rs.md) SHA-256 `022b82a68ca28811c68ded786c773c2acd327bcb0ab82e3691ca259dfe823807`
- [`rust/apps/sync-server/src/coordination/mod.rs.md`](coordination/mod.rs.md) SHA-256 `f6d305a4415918c37a597305d62d547828203db0ebbeba10cf197b81aa322483`
- [`rust/apps/sync-server/src/resources/mod.rs.md`](resources/mod.rs.md) SHA-256 `88cf5843126f3be2f90507374cc97873f0576fb0c99d9718605666fc058b80ae`
- [`rust/apps/sync-server/src/resilience/mod.rs.md`](resilience/mod.rs.md) SHA-256 `bf8ff1f99bff0d3c2d2edba74aa091d7743986b588b3328bc00a44aec932d055`
- [`rust/apps/sync-server/src/recovery/mod.rs.md`](recovery/mod.rs.md) SHA-256 `ba3cc594a64a4a30796daae21e5606131c092304160ea31bcce4ac6e4b182b3b`
- [`rust/apps/sync-server/src/maintenance/mod.rs.md`](maintenance/mod.rs.md) SHA-256 `383d43ea16c8d8f55ff3cb9f59852d3ce8d2ec45e8c79d3548b9f1d7390eb24d`
- [`rust/apps/sync-server/src/health/mod.rs.md`](health/mod.rs.md) SHA-256 `2ef8415d65d2045be460bb0d4a2848a6c36cd96828724cca5c93f7c89eac951f`
- [`rust/apps/sync-server/src/observability/mod.rs.md`](observability/mod.rs.md) SHA-256 `ec3ca2270507ac6260beb69dd3160774a9ac25ec781c37985d59748ab35ee331`
- [`rust/apps/sync-server/src/events_binding/mod.rs.md`](events_binding/mod.rs.md) SHA-256 `a6718044bebe05350c1300fd92ffd6002d649d3adcc9612d5686eb8ddee6fca0`
- [`rust/apps/sync-server/src/administration/mod.rs.md`](administration/mod.rs.md) SHA-256 `c6120947aa8673e9308c7587182c56a214e99028f5891d9ba3c0a4635cb7efa6`
- [`rust/apps/sync-server/src/compatibility/mod.rs.md`](compatibility/mod.rs.md) SHA-256 `aeb59099fdb89e69079ad7bb363e064904a6aa2de95d2775ec8c754a62c6ff9f`
- [`rust/apps/sync-server/src/diagnostics/mod.rs.md`](diagnostics/mod.rs.md) SHA-256 `d9d71321b339bc0e29e5acb8324dbaf3c235b2b6abc3f3c15182eb086dc8e418`
- [`rust/apps/sync-server/src/errors/mod.rs.md`](errors/mod.rs.md) SHA-256 `503e8f76eb84c740591872c51729fb56a48c710f056851fc722c7d289bc858c3`

# Does not own

The crate boundary does not duplicate authoritative Offline Sync replication/conflict semantics, Runtime scheduling, storage mutation, Identity or Security authority, Gateway route ownership, Application business semantics or financial effects. The new root is design-only. No live listener, protected operation, configuration, source migration or service deployment is created.

# Invariants

Each family owns its own documented interface and evidence scope. Preserve original operation identity, tenant/Book scope and owner result references; a transport receipt, readiness descriptor or structurally complete family list does not establish a durable application, posting, or permission decision. Existing main and flat surface behavior remains compatible until coordinated migration, with only one active surface implementation. The family manifest is complete only if all 47 exact child contract references and current digests resolve.

# Integration

```text
existing Sync Server host boundary and scoped owner-supplied synthetic records
    ↓
proposed lib.rs composition of 47 owner-local family interfaces
    ↓
existing consumer contracts and independent verification evidence
```

Preserve explicit owner boundaries and existing caller interfaces; no competing implementation of the synchronization or gateway semantics.

# Scalability

No semantic limit is imposed on legitimate scoped host, session, request, subscription or synchronization references. Configured operational budgets, bounded queues, continuation and partial-result status must be explicit; no missing record may become complete merely because the budget ended.

# Determinism

Use pinned source/contract versions, exact child hashes, recorded external result identities, scope and fixture edition. Preserve semantic ordering and compare repeat observations with identical inputs; a change in any child evidence requires requalification.

# Resource safety

Safe Rust for future implementation; bounded memory and task lifetime, explicit cancellation and resource cleanup. All current acceptance design cases are isolated and synthetic. No live traffic, secrets, protected payloads, permission decisions, storage changes or activations occur in this package.

# Errors

Report missing child contract, incompatible edition or owner scope, incomplete evidence, conflicting original identity, exhausted resource budget and migration compatibility gaps distinctly. Unknown outcome retains original operation identity and must not be assumed successful or retried under a different identity.

# Serialization

Use typed, versioned scoped descriptors, exact original operation ID, owner and result references, source edition, child digest set and explicit outcome completeness. Separate provisional transport acknowledgement, owner applied state, and independently qualified durable outcome. Never serialize private credentials or infer an owner result from metadata.

# Testing

**Proposed; NotRun.** SYNC145-LIB-47: in an inert manifest of all 47 explicitly named family interfaces, remove only `rust/apps/sync-server/src/errors/mod.rs.md` while retaining the other 46 hashes. Structural closure remains incomplete; restoring that exact descriptor qualifies the documentary structure only. Separately future isolated compatibility and feature tests must connect all actual source entry points, verify retained main/surface interface, preserve original operation identity through uncertain outcomes, and verify owner evidence. None have been executed in this design package.
