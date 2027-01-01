# Threat model

What is worth attacking in this product, by whom, and from where. Written at setup, read by whoever
writes a spec's Risks table and by the risk reviewer. Change it when a new kind of data, caller or
outside service arrives. `scripts/security.sh` fails while `.agents/team` is `full` or `lean` and a
line below is still to be filled.

## What is worth protecting

One line each: the thing, its data class, and where it is kept. Classes: `public`, `internal`,
`personal` (about a person), `secret` (keys, tokens, passwords).

- TODO(fill): for example: account emails, personal, the users table

## Who may act

One line each, with what they may and may not do. Think of: nobody logged in, a member, an admin,
a member of another tenant, an operator, an agent with a token.

- TODO(fill)

## Where trust changes

Each boundary a request or data crosses: the browser and the API, the API and the database, each
outside service, each model call. What is checked at each.

- TODO(fill)

## What the product calls out to

Every outside address, file or URL the product reaches, and whether a user can choose it. One a user
can choose is a way into the inside network; say what stops that.

- TODO(fill), or None.

## Accepted for now

Risks the owner knows of and accepts, with the reason. A finding from a tool goes in
`.agents/security-exceptions.tsv` instead, with an expiry date.

- TODO(fill), or None.
