# Interoperability

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Normative contract
Use versioned schemas with explicit units, currencies, identities, provenance and compatibility negotiation. Imports stage and validate before authorization; exports are scoped and auditable. Unknown required fields or unsupported semantics fail explicitly. Federation does not confer global identity or transaction authority.

## Acceptance scenarios
Round-trip exact amounts and provenance; reject unsupported required schema; import duplicate operation safely; verify scoped export and revocation.

## Integration and freeze
All dependent component contracts must cite this mandate and specify concrete interfaces, failure behavior and evidence. Freeze requires reviewed dependency mapping and executed conformance scenarios; none executed here.
