# Threat evidence and release verification
Status: D2 candidate. Own threat-control-test traceability; consume readiness-and-freeze.md. Do not replace independent penetration testing or runtime authorization.

## Evidence contract
Each evidence record binds model digest, control ID, test ID, tested artifact digest, deployment profile, result, execution time, issuer and evidence location. Verify issuer authorization, integrity, scope and freshness against local policy. Proposed API `evaluate(model_digest, evidence_stream, review_policy, budget) -> Result<GateReport, GateError>`; report is Pass, Fail or Incomplete with stable findings. Pass requires complete mandatory coverage and no unresolved blocking threat. A passing unit test is not proof of deployment isolation. Test evidence must not expose secrets; redact before persistence and retain access-controlled originals where required.

## Required scenarios
Attempt cross-tenant read/write with valid foreign credentials; expect denial and no mutation. Replay a financial command after lost response; expect same receipt and one posting. Revoke a credential during partition; enforce documented offline scope and expiry, reconcile on reconnect. Exhaust one tenant's quota; verify unrelated tenant progress within configured objectives. Corrupt a backup; reject restoration and retain evidence. Interrupt recovery between journal and receipt; verify atomic recovery or explicit pending state. Substitute unsigned extension; reject before execution. Compromise shared host in simulation; document residual blast radius, do not claim absolute isolation. Test synthetic data in isolated environments with authorization.

## Acceptance
TM-18: wrong artifact digest rejected. TM-19: missing mandatory test yields Incomplete. TM-20: failed isolation test blocks release. TM-21: revoked reviewer approval invalidates evidence. TM-22: confidential evidence inaccessible across tenants. TM-23: interrupted evaluation never publishes Pass. TM-24: local evidence verification requires no central service.
