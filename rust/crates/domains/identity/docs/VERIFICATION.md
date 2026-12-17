# Domain Identity verification and evidence

Proposed QA design, master §§52–54 and §§56–57. Pin design, implementation, selected providers, fixture and oracle before any run. Synthetic cases only; no real identity material in review artifacts.

| Case | Independent expectation | Evidence |
|---|---|---|
| Admitted actor A, unrelated non-account subject S; repeat after permission withdrawal. | Roles distinct on allowed operation; no unauthorized disclosure or profile change. | Masked bindings, owner decision and no-effect record. |
| Two independent evidence items; repeat with one source revision supplied twice or expired. | One revision never counts as two; stale evidence cannot establish current assurance. | Approved policy version and masked provenance/time. |
| Earlier eligible subject row after initial page; unavailable continuation control. | Complete path returns independently known earliest row under approved tie rule; incomplete path does not report absence. | Scoped read route, completeness witness and both legacy projections. |
| Interrupted unpublished migration followed by original scoped resume; unavailable source precision. | No extra mapping or published effect; no exact financial value invented from lossy history. | Cut, resume record and independent mapping comparison. |

Stop on missing provider identity, inconsistent oracle, unverified accepted effect or privacy leakage. Keep proposed, observed and reviewed statuses distinct; preserve redacted artifacts and independent reviewer signoff. All cases NotRun.
