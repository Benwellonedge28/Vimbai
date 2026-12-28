# Data sovereignty

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Normative contract
Classify data and bind every access to principal, tenant, purpose and policy revision. Local operators control residency, encryption keys, retention and export. Minimize telemetry; default to no external disclosure. Revocation blocks future access but cannot erase independently exported copies. Legal holds and deletion policies must be explicit.

## Acceptance scenarios
Attempt cross-tenant reads and exports; verify denied operations leak no data; restore with local keys; verify retention and legal-hold conflicts are reported.

## Integration and freeze
All dependent component contracts must cite this mandate and specify concrete interfaces, failure behavior and evidence. Freeze requires reviewed dependency mapping and executed conformance scenarios; none executed here.
