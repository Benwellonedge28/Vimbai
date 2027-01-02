# Unknown future domains accounting — conformance profile

This is an illustrative consumer profile, not an industry engine, dependency or allowlist entry.

## Inputs and ownership
The authoritative producer supplies registered economic facts, evidence and capability references. Accounting does not acquire ownership of operational records. Shared types come from common; reusable computation comes from its authoritative owner in Common or, only after unique-composition admission, Calculations; applicable requirements come from standards/regulatory authorities. Resolve actual contracts before implementation.

## Accounting behavior
Apply existing or explicitly registered accounting treatments through the existing recognition, measurement, classification, policy and statement engines. Select by economic substance, reporting scope, effective policy and evidence, never caller identity. Record fact identity/version, policy version, calculation references and decision rationale. Submit posting intents via ledger services; ledger core owns commitment.

## Failure and recovery
Missing or conflicting evidence, unsupported policy or unavailable calculation yields explicit deferred/rejected/indeterminate outcome; no fabricated amount or posting. Retry using stable operation identity and reconcile authoritative commitment before reporting finality.

## Acceptance
Verify that new caller requires no engine source change; unsupported treatment fails explicitly. Exercise the same neutral contract with two unrelated producers; check equivalent authorized facts produce equivalent decisions, duplicate delivery does not duplicate postings, and historical replay uses pinned inputs. Test missing evidence and denied access. No industry-specific engine branch or duplicate upstream algorithm is permitted.

Status: conformance profile, tested.

## As built, 2027-01-02

Run as a test fixture through the one neutral engine in `src/universal/conformance_tests.rs`; this profile's acceptance line is checked there, with the checks every profile shares. There is no engine branch for it.
