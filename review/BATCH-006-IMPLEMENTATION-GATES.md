# Batch 6 implementation gates

## Ordered authority handoff

1. **Identity and scope:** Resolve current actor, tenant, Book, session and relevant policy generations. Scope claims, historical compatibility and parsed provider metadata alone cannot authorize a protected effect.
2. **Proposal and exactness:** Accounting interprets source facts, delegates approved calculations using Common Money, and composes the exact proposal. Ledger Services orchestrates without consumer-specific permission bypass. Ledger Core validates balancing, reversal semantics and chain integrity under its current boundary.
3. **Effect barrier:** Security and applicable workflow evidence bind the exact scope, payload, approvals and policy/revocation epochs. The approved writer/adapter checks qualified conditions at the actual durable boundary, and the original owner provides canonical outcome. Neither a Security evaluation nor database transport success proves posting.
4. **Outcome and disclosure:** Separate refusal before effect, durable effect known, and ambiguous acknowledgment. Unknown resolves under original owner identity. Independently enforce current receipt disclosure rights, even for previously committed effects.
5. **Adoption:** Verify existing feature and API behavior with exact consumer fixtures before applying changes. Preserve interpretations of qualified historical evidence; do not restore old authority as a rollback shortcut. Secure feasibility depends on the acknowledged local Security contract and readable original TRUST archive.

## Joint acceptance, NotRun

| Case | Fixture | Required owner observations |
|---|---|---|
| F6.1 Exact journal and diagnostic | Run an exact one-unit imbalance through diagnostic and Core validation while an authorized API requests posting. | No owner commit; diagnostic output remains advisory even if its profile tolerates the difference. |
| F6.2 Lost acknowledgment | Commit an admitted scoped posting and interrupt after database commit but before acknowledgment; repeat original input, then repeat changed currency. | First repeat resolves the original receipt once; changed intent refuses; durable effect count stays one. |
| F6.3 Stale policy between stages | Qualify initial scoped approval, activate a successor policy or revoke authority, then attempt commit under obsolete evaluation. | No protected effect crosses the qualified barrier; previous unrelated receipts remain unchanged. |
| F6.4 Restore with missing proof | Restore isolated candidate with available bytes but absent trust anchor or effect receipt link. | No active pointer switch or orphan publication; verification records exact missing proof without leaking private bytes. |
| F6.5 Disclosure after revocation | Commit qualified effect before revoking actor's right to retrieve record. Request through original route and an unrelated permitted route. | Owner outcome persists once; unqualified actor receives no protected projection; independently authorized access remains scoped. |
| F6.6 Compatibility and rollback | Stage migration of old legacy classifications and Account/Book data. Inject a missing mapping and an unrepresentable new receipt for old reader. | Keep source authoritative before qualification; after any governed cutover, incompatible rollback cannot hide data or restore obsolete permissions. |
