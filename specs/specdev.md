# specdev friction log

- **2026-12-14 — Closure preview disagrees with execution.** `specdev task done lqu6 --dry-run` said it would close the ready task. `specdev task done lqu6` refused because `w4qe` was in progress. Run the same concurrency checks in both paths.

- **2026-12-14 — Concurrent tasks.** The operator requested work on `lqu6` alongside `w4qe`. Running `specdev task advance lqu6 --as orch` returned `another task is already in progress in this project: w4qe (invalid_request)`. Allow explicit concurrent tasks and check changes against their combined scopes.

- **2026-12-11 — `task link` rejects a slug as the target.** Linking release tasks: `specdev task link bxyz depends website-stack-pick --version 2` -> `no such task: website-stack-pick (not_found)`; the same link with the id `y3xk` works. The skill says every task command accepts the id or its slug. **Suggestion:** resolve slugs for `<OTHER>` too.
