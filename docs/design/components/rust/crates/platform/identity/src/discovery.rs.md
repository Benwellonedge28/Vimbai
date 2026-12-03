# discovery.rs — implementation contract

Status: D2 candidate; target D4. Unclaimed local draft.

Source: `rust/crates/platform/identity/src/discovery.rs` at `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `c5ca16e9a17d22bf96dfbce4b67aec3ac635c875`. Full source inspected. Authority: root design, identity and zero-trust contracts, coverage readiness gates. Safe Rust 2021; no arbitrary business ceilings.

## Ownership and interface
Own parsing and validation of discovery metadata; no HTTP, DNS, trust registration or key fetching. Preserve `DiscoveryDocument::from_json` and `validate` as compatibility adapters. Proposed `validate_registered(raw: &[u8], registration: &ProviderRegistration, budget: &DiscoveryBudget) -> Result<ValidatedDiscovery, SsoError>` returns an opaque snapshot containing issuer, typed endpoints, permitted algorithm intersection, registration revision and document digest. Registration and budget types are provisional until idp/store consumers are reconciled.
## Algorithm and invariants
1. Check byte budget before allocation; parse one JSON object with duplicate security-field rejection, typed arrays and bounded nesting. Reject missing issuer, empty required endpoints and invalid types.
2. Compare issuer byte-for-byte with registered issuer; no trailing slash normalization. Parse URLs structurally; require HTTPS, host, valid port, no userinfo or fragment. Apply registered endpoint origin allowlist, including explicitly approved cross-origin endpoints. Do not infer trust from DNS or TLS alone.
3. Require nonempty intersection of offered and locally approved algorithms for OIDC profile; absent metadata is rejected unless a separately approved static-key profile applies. Discovery never expands algorithm authority.
4. Return immutable validated snapshot; caller fetches keys only via approved egress adapter. Adapter validates every redirect and resolved address, blocks unauthorized internal/metadata destinations, supports explicitly registered private IdPs, and enforces response and time budgets. No automatic token-supplied URL fetching.
## Failure, resilience and migration
Retain last-known-good metadata only within configured freshness and revocation policy. Failed refresh never replaces it or extends expiry. Offline deployments may import authenticated metadata snapshots under local authority. Cache by deployment, organisation, provider and revision; isolate refresh queues. Preserve legacy JSON shape for read-only display, never use unvalidated fields for authentication. Existing issuer normalization requires explicit re-registration rather than silent aliasing.
## Acceptance tests
- Reject duplicate issuer, malformed JSON, wrong field types and oversized/deep input without panic.
- Reject issuer differing only by trailing slash.
- Reject malformed HTTPS URL, userinfo and unapproved origin.
- Egress adapter refuses unapproved redirects and address changes; approved private IdP remains usable.
- No algorithm intersection or absent mandatory algorithm metadata denies activation.
- Refresh failure preserves old digest and expiry; expired snapshot cannot authenticate.
- Identical metadata and registration produce identical validation outcome.
- Two organisations using same issuer cannot share unscoped cache entries.

## D4 gate
Resolve nested instructions, exact shared types, storage transactions, all consumers and dependency approval; reconcile tests and migration before declaring D4. No runtime tests executed.
