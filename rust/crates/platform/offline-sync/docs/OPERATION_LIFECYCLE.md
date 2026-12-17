# Sync operation lifecycle

Proposed contract against Vimbai baseline `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Governing [OFFLINE-SYNC-DESIGN](../OFFLINE-SYNC-DESIGN.md) §§17–20, 24–28, 33–37, 53, 55–57 and 75–77. Preserve push/pull compatibility behavior explicitly; no existing runtime API is asserted here.

## Observations and authority

Track receipt of bytes, integrity verification, durable storage, authorisation, domain validation, committed application, and reconciliation as distinct evidence facets. Quarantine records inability to proceed safely; rejection records explicit refusal. Not every topology may observe each facet, and facets must not be encoded as an ordinal used to infer more than the actual evidence: a relay may hold durably stored ciphertext without domain-validation or application evidence. Scope each observation to the immutable operation identity and representation, Book/tenant and applicable replica/protocol/authority epoch.

On ingest validate envelope integrity and resource limits; where policy permits receive/store without application, explicitly distinguish that limited outcome. Require current authorisation, expected domain state and satisfied dependencies before the applicable owner applies; causal gaps cannot advance a complete applied checkpoint. Only owner evidence of committed effect advances application; cross-replica or repair confirmation advances reconciliation only within its authorised coverage. Accounting/Ledger owners determine financial meaning and finality, not a transport or sequence counter. No received, stored or forwarded record may contribute to a confirmed financial report merely by being present in a sync journal.

## Replay, recovery and public results

Retain the original scoped operation identity and immutable content binding under authorised retention; same binding replay must never mint another effect. A different binding for the same identity is collision/refusal. Missing outcome means unknown, not success or proof a retry with a new identity is safe. Reconnection revisits quarantine at the applicable original scope and freshness boundary; no stale authority, absent dependency or partial coverage is silently repaired by restamping. Public progress reports show the strongest actually proved facet with scope/coverage; independent or unresolved outcomes remain explicit.

A later synthetic acceptance case compares a store-only relay with a consumer reaching owner-authorised application for the same operation. Both may prove durable storage, but only the consumer may prove application; add a missing prerequisite and confirm the consumer stops before application with its previous applied frontier intact. Evidence must include the store and owner observations rather than relying on one self-reported status. No tests have been run.
