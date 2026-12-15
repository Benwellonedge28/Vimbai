# Platform authority reconciliation — batch 018

Baseline commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Opening 2,200 characters of each design inspected; full contracts and APIs remain unverified.

| Design under rust/crates/ | Git blob | Boundary |
|---|---|---|
| runtime/RUNTIME-DESIGN.md | ae30cfcac64e7913d4135953e79d9d07e04fe482 | Runtime schedules and budgets execution; Accounting defines deterministic work. |
| platform/books/BOOKS-DESIGN.md | f631a36cb0c5e774a85cce0648ded19e69f7a00a | Books owns identity, lifecycle and encrypted portability; Accounting consumes scoped references. |
| domains/security/SECURITY-DESIGN.md | 9d5cbaf60eda9334757db5b6a38a152f83d24528 | Security evaluates policy; Accounting consumes trusted decisions. |
| platform/identity/PLATFORM-IDENTITY-DESIGN.md | 28564638e928640e2766dbc0ff0af919a30a0898 | Identity authenticates actors; Accounting does not issue credentials. |
| platform/integrations/INTEGRATIONS-DESIGN.md | 265c310398518e911f337cd548da18ddf0182308 | Integrations normalises external evidence; Accounting evaluates substance. |
| platform/offline-sync/OFFLINE-SYNC-DESIGN.md | 1a19056f38097a29e5c86b4d22fa8ab18c498550 | Sync replicates evidence; cannot override financial commitments. |

Regulatory and platform/access_control directory lookups failed at this commit. Locate authoritative contracts before binding interfaces. The identity design reports a historical MFA weakness; current remediation is not verified. Reject untrusted authentication evidence; do not implement authentication in Accounting.

Acceptance: same authorised facts and policy versions produce equivalent decisions across runtimes; cross-book requests without valid scope fail; external provider identity cannot change recognition; no platform reverse dependency or duplicate cryptography, scheduler, connector or replication engine. Missing contracts block integration rather than justify copying.
