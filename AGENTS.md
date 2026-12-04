# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + Svelte 5 + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia Svelte page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `bun run types:check`
- Lint/format frontend: `bun run check` / `bun run check:fix`
- Build frontend assets: `bun run build` (or `bun run build:ssr` for SSR)
- Add shadcn-svelte components: `bunx --bun shadcn-svelte@latest add <name>`

## Conventions

- **Never read `.env` files** (`.env`, `.env.local`, `.env.*.local`, `.env.production`, `.env.testing`) — not with file tools, `cat`, `grep`, or any other command. They hold real secrets. Use `.env.example` to learn which variables exist, and ask the user if you need an actual value.
- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- **All business logic lives in action files under `src/actions/`. This rule is mandatory.**
    - Business logic means every write (`create!`, `update!`, `.delete()`, bulk inserts), every domain rule or decision (uniqueness checks, "can't delete while in use", categorization, derived timestamps, audit rows, timezone rules), and every multi-step or transactional operation. Models hold only fields, enums, relationships, policies and factories.
    - Handlers only do HTTP work. They take typed input (`Valid<T>`, `Query<T>`, bound models, `Authenticated<User>`), authorize with policies, call **one** action, run the read queries a page needs, then render or redirect. A handler that writes to the database or makes a business decision is a bug. Jobs, listeners and console commands call the same actions; they never repeat the logic.
- **Each action file does exactly one thing.**
    - One file holds one public `async fn`, and the file is named after it with a verb first: `store_new_user.rs` → `pub async fn store_new_user(...)`. Small private helpers that serve only that function may live in the same file.
    - The name says the whole job. `store_new_user` only stores the user's row. Seeding their categories is a separate action (`seed_default_categories`).
    - Group actions in a folder per domain (`src/actions/auth/`, `src/actions/categories/`, `src/actions/financial_accounts/`, `src/actions/transaction_rules/`, `src/actions/transactions/`). Each folder's `mod.rs` declares the files and re-exports their functions, and callers use `actions::auth::store_new_user(&form)`.
    - Workflows that need several steps get their own action that calls the single-purpose ones, usually inside `db::transaction`. For example, `auth::register_user` calls `store_new_user` and then `seed_default_categories`. A check used by several actions (`ensure_unique_category_name`) is its own action file too, not something copied into each caller.
    - Never add a second public function to an existing action file. Create a new file instead.
- **Frontend work follows [STYLE_GUIDE.md](STYLE_GUIDE.md).** Use its tokens and shared components (`PageHeader`, `Panel`, `Money`, `Tag`, `Notice`, `ConfirmDialog`, `EmptyState`, `Field`) instead of styling pages one by one, and run its checklist before finishing a screen.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + Svelte 5 + TypeScript pages, forms, shared props, and Vite Plus assets.

## Commits

When the user says `commit_changes`, commit the changes following [COMMIT_RULES.md](COMMIT_RULES.md).
