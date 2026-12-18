# Detailed cutover fixtures

Both positive and stop cases are mandatory. Runtime: NotRun. [Shared harness and receipt contract](BATCH-117-IMPLEMENTATION-HANDOFF.md).

## G01: Clause preservation

**Arrange:** Archive A has clauses A1 and A2. Copy A1 unchanged to a different heading in candidate B; omit A2.
**G01-A (expected success or valid report):** Map A1 by normalized heading ordinal and content digest; classify relocated unchanged after matching.
**G01-B (expected refusal):** Reject replacement while A2 has no mapped candidate clause; an equal section title is not a mapped clause.
**Independent observations:** Original and candidate file inventories; owner-reviewed clause IDs.
**Current design:** [companion](../review/BATCH-116-PRESERVATION-AUDIT.md).

## G02: Exact associated Book

**Arrange:** Set principal P active in T1; A and B both display Trade; A→T1/g4, B→T2/g4.
**G02-A (expected success or valid report):** Request scoped listing and A read: return A only using stable ID, tenant and generation.
**G02-B (expected refusal):** Request B by ID and compare with unknown ID: no routing, visibility signal or owner effect.
**Independent observations:** Tenancy attachment read, routing call count, response and disclosed fields.
**Current design:** [companion](../rust/crates/platform/tenancy/specifications/BOOK-ASSOCIATION-SPEC.md).

## G03: No fallback from attached scope

**Arrange:** A→T1/g4, organisation membership becomes inactive at epoch 8 while direct A grant stays active. U is unattached with active direct membership.
**G03-A (expected success or valid report):** U remains allowed with current proof; active organisation control for A independently passes at epoch 7.
**G03-B (expected refusal):** Attached A at epoch 8 stays denied; A/g4 proof is rejected after g5 even with a direct grant.
**Independent observations:** Tenancy revision, Access Control snapshot, zero denied dispatch.
**Current design:** [companion](../rust/crates/platform/tenancy/src/access.rs.md).

## G04: Protected detachment

**Arrange:** A protected A→T1/g4; grant revision r7; success count n. Reset per route.
**G04-A (expected success or valid report):** Exact no-op verification leaves attachment/secondary indexes/grants intact; records read-only verification separately.
**G04-B (expected refusal):** Attempt detach through direct, batch, offline replay and migration; refuse each and leave tuple A→T1/g4,r7,n intact.
**Independent observations:** Check indexes, Book owner journal count and Tenancy-qualified success records independently.
**Current design:** [companion](../rust/crates/platform/tenancy/docs/BOOK_ASSOCIATIONS.md).

## G05: Successor lineage

**Arrange:** A belongs to E1; C belongs to E2. Put prior grant and balance on A.
**G05-A (expected success or valid report):** Approved lineage A→C under distinct ID records a link only; C starts with no implied opening balance, grant or legal ownership inheritance.
**G05-B (expected refusal):** Reject A identifier reuse or any implicit transition carrying an A grant or financial posting into C.
**Independent observations:** Book authority, grants snapshot and independent ledger receipt absence.
**Current design:** [companion](../rust/crates/platform/books/docs/MIGRATION.md).

## G06: Legacy vs admitted protected action

**Arrange:** Same logical command sent through compatibility/simulation and an independently admitted route; one synthetically valid owner context.
**G06-A (expected success or valid report):** Compatibility result is explicitly non-authorizing; qualified current production context separately permits its one requested dispatch.
**G06-B (expected refusal):** Route alias lacking qualified admission or caller-supplied simulation facts never open protected dispatch.
**Independent observations:** Verify gateway route admission, dispatch count and owner operation receipt separately.
**Current design:** [companion](../rust/crates/domains/security/SECURITY_CONTRACT.md).

## G07: Governing policy approval

**Arrange:** Use an isolated test-only authority manifest scoped to candidate C, policy revision 5 and admission epoch 12; no production approvals inferred.
**G07-A (expected success or valid report):** With all signed test manifest inputs and matching epoch, report fixture qualification.
**G07-B (expected refusal):** Remove governing clause receipt or set decision policy epoch 11 while current epoch is 12; deny qualification.
**Independent observations:** Audit decision classification, evidence digest and zero protected runtime effect.
**Current design:** [companion](../review/SECURITY-PROVENANCE.md).

## G08: Commit-time reviewer revocation

**Arrange:** Prepare journal command J with two distinct valid non-maker reviewers. Sequence revocation and commit using explicit barriers.
**G08-A (expected success or valid report):** Revoke after durable commit: one J, one quota/nonce consumption and one linked effect receipt; independently enforce current disclosure.
**G08-B (expected refusal):** Revoke before commit fence: no journal, quota/nonce consumption or positive receipt, even though preparation succeeded.
**Independent observations:** Ledger state, security quota/nonce state, reviewer authority revision, durable receipt.
**Current design:** [companion](../rust/crates/domains/security/src/transaction_security/commit/preconditions.rs.md).

## G09: Ambiguous acknowledgement

**Arrange:** Persist operation O and stable journal hash H; drop response at durable barrier and restart the process.
**G09-A (expected success or valid report):** Resolve or replay O with identical immutable inputs; return O/H, with exactly one total durable effect.
**G09-B (expected refusal):** Change canonical payload under O; reject conflict. If owner evidence unavailable, remain Unknown, no new operation.
**Independent observations:** Owner lookup after restart and effect count before/after retry.
**Current design:** [companion](../rust/crates/domains/security/src/transaction_security/commit/fencing_contract.rs.md).

## G10: Receipt scope and recovery binding

**Arrange:** Original accepted confirmation bound to Book A, scope S, submission digest H.
**G10-A (expected success or valid report):** Current matching owner confirmation validates once without minting duplicate effect.
**G10-B (expected refusal):** Change Book, scope or digest one at a time, then supply restored confirmation; no positive new receipt for any variant.
**Independent observations:** Check persisted owner evidence and historical bytes independently.
**Current design:** [companion](../rust/crates/domains/security/src/transaction_security/receipts/transaction_binding.rs.md).

## G11: Domain Identity aliases and legacy winner

**Arrange:** Two profiles for same subject with equal timestamp strings, differing original source list order; separate control has unequal strings. Another subject shares same display name.
**G11-A (expected success or valid report):** Preserve eligible set, aliases and observed legacy winner for complete cut under each control order.
**G11-B (expected refusal):** Quarantine input-order or unresolved timestamp-tie drift, unknown issuer or incomplete scoped set; no display-name merge or silent UTC normalization.
**Independent observations:** Legacy KYC selection filters by subject and sorts by created_at string; compare actual owner list and winner.
**Current design:** [companion](../rust/crates/domains/identity/src/kyc.rs.md).

## G12: Session and revocation continuity

**Arrange:** A has revoked S1 with epoch1 and current S2 with epoch2. Restore pre-revocation data into an isolated candidate.
**G12-A (expected success or valid report):** Require current account proof to authorize S2; preserve epoch2 and prior revocation as immutable historical evidence.
**G12-B (expected refusal):** Never revive S1; refuse S2 if fresh verification absent, and do not switch to snapshot authority before reconciliation.
**Independent observations:** Check owner session storage and independent admission result.
**Current design:** [companion](../rust/crates/platform/identity/src/durable_session.rs.md).

## G13: Same-entity Books final inventory

**Arrange:** Two Books, two historical revisions each; initial source cut 40. Hold target pending and insert final source write at 41 before fence.
**G13-A (expected success or valid report):** Recompute authoritative cut at 41; verify complete histories and switch only on successful exact inventory, owner and fence verification.
**G13-B (expected refusal):** If cut 41 absent, one revision unsupported or target mapping ambiguous, maintain source writer and prevent target activation; do not silently convert Hustle.
**Independent observations:** Compare per-Book digests, migration ID, writer generation and latest receipt. Books implementation itself was not observed in pinned platform Books directory.
**Current design:** [companion](../rust/crates/platform/books/docs/MIGRATION.md).

## G14: Dependency approval per profile

**Arrange:** Resolve manifest/lock for P1 and P2. Change one enabled feature under P2 with same crate names; independently test a lock change.
**G14-A (expected success or valid report):** Admit P1 only with matching lock, target, normal/build/dev edge roles, selected source/version, feature set and decision revision.
**G14-B (expected refusal):** Deny P2 or changed lock using P1 approval; deny unresolved reverse/cyclic dependencies and fallback.
**Independent observations:** Locked dependency graph, reviewed proposal and owner receipt; manifest declaration alone does not qualify.
**Current design:** [companion](../rust/crates/platform/identity/docs/DEPENDENCY_CONTRACT.md).

## G15: Single-writer cutover

**Arrange:** Source at g4/cut40; target candidate g5. Inject first failure before activation, and separately accept op-X at target cut41 after activation.
**G15-A (expected success or valid report):** Before activation restore only source authority after candidate fence; after successful activation one g5 writer and durable op-X retained.
**G15-B (expected refusal):** After op-X request rollback to g4/cut40; refuse before writes. Resume forward at g6 only after exact cut41 reconciliation and fresh fence.
**Independent observations:** Read writer lease generations, effect snapshots, op-X receipt and route admission at each barrier.
**Current design:** [companion](../review/batch-019-migration/BOOK-ASSOCIATIONS.md).

