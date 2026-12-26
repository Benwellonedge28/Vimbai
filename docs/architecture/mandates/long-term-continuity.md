# Generational continuity

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `review/design-coverage/DESIGN-AUTHORITY.md`.

## Normative contract
Version schemas, protocols, policy and cryptography. Maintain portable export, migration tools, reproducible artifacts and independent recovery documentation. Preserve historical policy versions and evidence. Migration stages validate, checkpoint, switch authority and retain rollback or forward recovery plan.

## Acceptance scenarios
Restore older export on supported successor; compare ledger totals and evidence; migrate keys and schemas; operate without original vendor infrastructure.

## Integration and freeze
All dependent component contracts must cite this mandate and specify concrete interfaces, failure behavior and evidence. Freeze requires reviewed dependency mapping and executed conformance scenarios; none executed here.
