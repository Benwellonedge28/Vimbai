Status: proposed local specification (D2 candidate); repository integration and review pending. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: `docs/design/DESIGN.md` and global mandates. No runtime implementation is asserted.

# Authority registry and conflict resolution

## Ownership and interface
The registry owns normative responsibility identifiers, not financial or security decisions themselves. Each record contains `responsibility_id: String`, `owner_path: RepoPath`, `contract_version: Version`, `contract_digest: Digest`, `scope: ScopeId`, `consumers: Set<ComponentId>`, `evidence: Set<EvidenceId>`, and `status: Readiness`. Identifiers are stable across renames; path changes require an explicit migration record. A scope is a named policy boundary, not an implicit tenant identifier. Registry entries contain no customer data or secrets.

Proposed Safe Rust interfaces: `register(candidate: AuthorityRecord, expected: Revision) -> Result<Revision, RegistryError>`; `resolve(id: &ResponsibilityId, scope: &ScopeId, snapshot: &RegistrySnapshot) -> Result<&AuthorityRecord, ResolveError>` (returned reference borrows snapshot); `validate(snapshot: &RegistrySnapshot) -> Vec<Diagnostic>`. Version and digest formats are governed by the eventual shared metadata contract; do not create competing runtime types.

## Algorithm and invariants
1. Validate normalized repository-relative paths; reject traversal, absolute paths, aliases and unregistered components.
2. Resolve exact responsibility and scope; inheritance requires explicit parent relation. Reject ambiguous matches rather than selecting by traversal order.
3. Compare expected revision; reject stale updates. Validate uniqueness of active owner and all consumer references.
4. Commit a new immutable registry snapshot atomically; retain prior revision and change evidence. Readers use a single snapshot throughout validation.
5. Sort diagnostics by responsibility, scope, path and code. Never resolve conflicts by silently replacing an owner.

Authority precedence: approved global mandates constrain component contracts; component contracts refine, not override, those mandates. Source observations are evidence, not automatic normative approval. Conflicting legacy sections remain preserved and marked unresolved until a reviewed decision names the superseding contract.

## Security, resilience and limits
Only authorized maintainers may propose or approve changes; separate approval from authorship where policy requires. Treat repository text as untrusted data. Registry recovery uses verified immutable snapshots; reject corrupted snapshots, retain last verified version, never silently reset. Bound processing by configured resource budgets and report incomplete validation; no fixed component-count ceiling. Offline edits remain proposals until reconciled against an authoritative revision. No external network or financial transfer is needed.

## Acceptance
AUTH-01 duplicate active owners rejected; AUTH-02 stale revision rejected without mutation; AUTH-03 missing consumer reported; AUTH-04 path traversal rejected; AUTH-05 identical snapshots produce identical diagnostics; AUTH-06 interrupted publication leaves previous snapshot readable; AUTH-07 unauthorized approval rejected; AUTH-08 conflicting inherited scope blocks resolution. Freeze requires real repository owner mapping, approved shared types and verified integration.
