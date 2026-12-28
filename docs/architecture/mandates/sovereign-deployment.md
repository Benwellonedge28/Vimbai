# Sovereign deployment

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Normative contract
Standalone, self-hosted, on-premises, air-gapped, edge, cloud and federated profiles share versioned contracts. Local identity, keys, policy, ledger and storage must operate without headquarters, central licensing checks or telemetry. Bootstrap from verified offline artifacts; administrator establishes local trust roots. Federation is opt-in with scoped credentials, revocation and explicit export consent.

## Acceptance scenarios
Disconnect all external endpoints and exercise local accounting; restore on independent infrastructure; revoke federation without disabling local operation; verify signed offline installation.

## Integration and freeze
All dependent component contracts must cite this mandate and specify concrete interfaces, failure behavior and evidence. Freeze requires reviewed dependency mapping and executed conformance scenarios; none executed here.
