# Iron Framework - Copilot Instructions

You are assisting with **Iron**, a fullstack Rust web framework combining Next.js-like developer experience with Rust's performance and type safety.

## Architecture Overview

Iron is a **workspace of 3 crates** with clear separation of concerns:

- **`iron-core`**: Runtime, HTTP server (Axum), routing, database layer (SQLx), SSR (Leptos), hot reload
- **`iron-cli`**: Project scaffolding, development server orchestration (`iron new`, `iron dev`, `iron build`)
- **`iron-macros`**: Compile-time route discovery from filesystem (file-based routing)

**Key insight**: Routes are generated at compile-time via proc macros from the `src/routes/` directory structure, not runtime reflection.

## Critical Workflows

### Development Workflow
```bash
make test              # Run all 217 tests (must pass before commits)
cargo build --release # Production binary
iron dev              # Start dev server with hot reload (<2s feedback)
```

Use `make` targets for common tasks—they're in `Makefile` and provide consistency.

### Database Setup
```bash
# Set DATABASE_URL environment variable
export DATABASE_URL=postgres://user:pass@localhost:5432/dbname

# Run migrations
sqlx migrate run

# Verify with example
cargo run --example db_integration
```

Database layer uses **SQLx** with compile-time verification—queries checked at compile time, not runtime.

## Project Structure & Key Files

| Path | Purpose |
|------|---------|
| `iron-core/src/router.rs` | File-based route discovery (TODO: expand macro output) |
| `iron-core/src/server.rs` | Axum HTTP server entry point |
| `iron-core/src/ssr/` | Leptos SSR rendering, hydration, asset serving |
| `iron-core/src/db/` | SQLx pool, repository pattern, error handling |
| `iron-core/src/hot_reload/` | File watcher, WebSocket server, error overlay |
| `iron-core/src/server_fn/` | Type-safe server function bridge (Leptos→Axum) |
| `iron-core/src/config.rs` | Configuration from `iron.toml` |
| `iron-macros/src/route_gen.rs` | Proc macro logic for file-based routing |
| `iron-cli/src/commands/` | CLI subcommands (new, dev, build) |
| `docs/` | Comprehensive guides—check here before starting features |

## Essential Patterns & Conventions

### File-Based Routing Convention
```
src/routes/
├── index.rs           → GET /
├── about.rs           → GET /about
├── [id].rs            → GET /:id (dynamic segment)
├── blog/
│   ├── index.rs       → GET /blog
│   └── [slug].rs      → GET /blog/:slug
```

Each file exports a handler function that Axum routes to automatically.

### Server Functions (Leptos)
```rust
#[server(FunctionName)]
pub async fn function_name(arg: Type) -> Result<Response, ServerFnError> {
    // Automatically serialized and sent to /api/function_name
    // Use server_context!()? to access db_pool, session, etc.
}
```

Use in components with `create_resource()` for suspense-aware data loading.

### Database Layer Pattern
```rust
struct UserRepository { pool: Pool }

#[async_trait]
impl Repository for UserRepository {
    type Entity = User;
    fn table_name(&self) -> &str { "users" }
    // Inherited: find_by_id(), find_all(), count(), delete_by_id(), etc.
}

// In handlers: let user = repo.find_by_id(id).await?;
```

Errors implement `IntoResponse` for seamless Axum integration.

### Hot Reload & Development
- **File watcher**: Monitors `src/**/*.rs`, `components/`, `static/`, `iron.toml`—rebuilds on change
- **WebSocket server**: Broadcasts reload to browser on port 3001 (configurable)
- **Error overlay**: Beautiful UI shows compiler errors, panics, syntax highlighting
- **Sub-2s feedback**: From file save to browser reload

Feature-gated (`hot-reload` flag)—zero overhead in production.

### Leptos SSR Integration
```rust
#[component]
fn App() -> impl IntoView {
    // Server-side rendered with hydration
    // Components automatically hydrate on client
}

// In main.rs
let state = SsrState::with_db(config, db_pool);
let app = create_ssr_router(state, App);
```

SSR is fully integrated—no separate configuration needed.

## Testing

**All 217 tests must pass before any commit or PR.** Test structure:

- **`iron-core/tests/`**: Integration tests (SSR, routing, database, hot reload)
- **`iron-macros/tests/`**: Macro unit tests
- **`iron-cli/tests/`**: CLI behavior tests

Run specific test suites:
```bash
make test-core       # iron-core tests
make test-macros     # iron-macros tests
make test-cli        # iron-cli tests
make test-watch      # Watch mode (auto-rerun on changes)
make test-verbose    # Show println! output
```

Key test utilities in `iron-core/tests/test_utils.rs` and `test_db_utils.rs`.

## Documentation Quality Standards

Docs are **extensive**—before building a feature, read related docs:

- **Phase completion reports** (`docs/PHASE*.md`): Architecture decisions
- **Module READMEs** (e.g., `iron-core/src/ssr/README.md`): Implementation details with examples
- **Quick references** (e.g., `docs/QUICKREF_HOT_RELOAD.md`): Common tasks and patterns

When adding features, **create parallel documentation** in the same directory.

## External Dependencies & Integration Points

**Key dependencies**:
- **Axum 0.7**: HTTP server, routing, extractors, middleware
- **Leptos 0.6**: SSR, components, server functions, hydration
- **SQLx 0.7**: Async database driver with compile-time verification
- **Tokio**: Async runtime (full features)
- **Notify 6.1**: File system watching for hot reload

**Integration points**:
- Database: `env var DATABASE_URL` required for pool creation
- Configuration: Read from `iron.toml` (or env fallback)
- CLI: Orchestrates build, server start, file watching
- Macros: Generate code at compile-time (check expansion with `cargo expand`)

## Security & Production Ready

- **Hot reload**: Feature-gated, development-only, zero overhead when disabled
- **Path validation**: File watcher validates paths (no traversal)
- **HTML escaping**: Error overlay sanitizes all output
- **WebSocket**: Localhost-only by default
- **Database**: Use `sqlx::query!` for compile-time SQL verification

No unsafe blocks in production code. All errors have proper handling.

## Common Gotchas & Tips

1. **Routes must be in `src/routes/`**: Macro searches from manifest dir—nested correctly
2. **Handler signature**: Must be `async fn(extractors) -> impl IntoResponse`
3. **Database**: Migrations must run before tests access database
4. **SQLx offline mode**: Use `.sqlx` cache if no database available during build
5. **Feature flags**: `hot-reload` feature controls development server; must be enabled for `iron dev`
6. **Leptos hydration**: Component IDs must match between SSR and client—don't use random IDs

## When Adding Features

1. **Read existing docs** in `docs/` for architectural context
2. **Check test patterns** in `iron-core/tests/` for testing approach
3. **Add tests alongside code** (100% test-to-code ratio expected)
4. **Document architecture** in module README or dedicated file
5. **Update module exports** in `mod.rs`
6. **Run `make quality`** before commit: format, lint, all tests

## Snyk Security

See `.github/instructions/snyk_rules.instructions.md` for security scanning requirements. Always run `snyk_code_scan` on new first-party code and fix any issues found.
