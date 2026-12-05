# Commit message

Produce one Conventional Commit message for the whole change. Print it in a fenced block. Do not commit or push; the message is the deliverable.

## Subject

Format: `type(scope): imperative summary`.

- Types: `feat`, `fix`, `refactor`, `perf`, `docs`, `test`, `build`, `ci`, `chore`.
- Scope: the domain or cohesive area, such as `billing`, `search`, or `cli`. Never use a layer such as `client`, `server`, or `docs`.
- Omit the scope when the change spans several unrelated domains.
- Keep the subject at most 72 characters, lowercase, imperative, and without a trailing period.
- Describe the user-visible effect, not the implementation mechanism.

## Body

- Leave one blank line after the subject.
- Use `- ` bullets; keep each item telegraphic and concise (aim for 40-60 characters, at most 72, never wrapped across lines).
- List only the user-visible changes, not files or symbols.
- Do not quote or backtick symbol names.
- Do not add process meta such as “updated docs”, “added tests”, or “updated plan” unless that is the sole purpose of the change.
- Do not mention the plan file or the orchestration process.

## Footers

- Mark a breaking change with `BREAKING CHANGE: explanation`.
- When the plan names issues, close them in the footer, one line per issue, using the project's format.

## Example

```text
feat(area): add the new capability

- send the new value from the client
- store it with the record
- show it in the history

Closes #42
```
