# TODO(fill): project name

A Rust service and a React web app. `AGENTS.md` says where everything is and how to add a feature.

```bash
scripts/setup-worktree.sh                       # once
db="$(scripts/dev-db.sh)"                       # a Postgres in a container
export DATABASE_URL="${db%/*}/dev"              # made on the first start
(cd rust && cargo run -p server -- token Acme you@example.com)    # prints an access token
(cd rust && cargo run -p server)                # http://127.0.0.1:8080
(cd web && bun run dev)                         # http://localhost:5173, sign in with the token
```
