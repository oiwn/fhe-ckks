# specdev friction log

- **2026-12-11 — `task link` rejects a slug as the target.** Linking release tasks: `specdev task link bxyz depends website-stack-pick --version 2` -> `no such task: website-stack-pick (not_found)`; the same link with the id `y3xk` works. The skill says every task command accepts the id or its slug. **Suggestion:** resolve slugs for `<OTHER>` too.
