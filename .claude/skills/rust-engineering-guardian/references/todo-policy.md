# TODO Policy

The TODO file is the default development authorization source. The default path is `tasks/TODO.md`.

Allowed task states:

- `Not started`
- `In progress`
- `Blocked`
- `Done`

Before implementation:

1. Find the exact task ID.
2. Read its dependencies and acceptance criteria.
3. Confirm dependencies are complete.
4. Confirm scope is within the task.
5. Move the task to `In progress` only when authorized and evidence is available.

Never create or approve new TODO entries silently. A proposed entry is not authorization.

Completion requires acceptance evidence, successful mandatory gates, and a final diff review.

