# KYC legacy source companion

**Purpose, status and traceability:** proposed contract for existing src/kyc.rs at pinned blob baf1270395b7a8a411d28ab4ec6f459430f22009; expanded master §§50–51 and §§60–61. It governs legacy profile compatibility, not account auth, legal status, security policy or ledger posting.

**Ownership, dependencies and consumers:** Domain Identity owns scoped profile-to-subject semantics. Existing API handlers consume create_profile(), get_profile(), verify_profile(), and profile_for_subject(). Keep current shared call boundaries until independently qualified; no new dependency or new domain authority is approved. Existing by-subject aliases must retain one compatible interpretation.

**Interface, inputs and outputs:** before an admitted effect, resolve exact trusted actor, Book, subject/profile, purpose and authoritative evidence. Return only approved projections; do not infer complete absence from a bounded list. Legacy count-driven status and supplied timestamps are historical source observations. Only a separately validated evidence revision, subject binding, time and policy permit a new authoritative assessment.

**State, persistence and recovery:** preserve identities and history; stage against original Book and operation binding. A concurrent revision requires revalidation rather than stale promotion. Require owner proof before publication; on uncertain outcome inspect original attempt, never duplicate it. Restore and retry follow recorded original mapping, not user-derived remapping. New adapters may not modify source history to make parity pass.

**Security, privacy, offline and resources:** require current owner protection proof at disclosure/promotion; unqualified offline proof allows no active assurance. Keep appropriate masked references only. Budget refusal is distinct from no record; no universal record limit is a completeness rule or benchmark target.

**Acceptance and freeze:** validate exact alias parity, stable complete scoped lookup, no assured outcome from duplicate evidence, and denial with changed Book. Retain non-sensitive scoped comparison and interruption evidence. No freeze or deprecation before compatibility, current owner policy and non-destructive recovery are verified. NotRun.
