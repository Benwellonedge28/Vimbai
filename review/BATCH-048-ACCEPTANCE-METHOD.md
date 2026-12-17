# Batch 048 acceptance criteria and scope

Each authored contract has nine derived synthetic cases. Evaluate each against its decisive input, expected effect and owner witness. For read cases require no side effects; for writes independently inspect both before and after. NotRun means unexecuted, Blocked means a required owner or fixture is unavailable, Failed denotes a mismatch, and Pass requires independent runtime evidence. Exact matching, UI labels and transport status are never enough. Existing protected repository and runtime state are untouched.
