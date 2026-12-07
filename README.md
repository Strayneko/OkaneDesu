<a id="readme-top"></a>

<!-- PROJECT LOGO -->
<div align="center">
  <img src="public/favicon.svg" alt="OkaneDesu" width="96" height="96">

  <h1>OkaneDesu</h1>

  <p>
    A personal finance app that reads your bank's notification emails from Gmail and records them as transactions,
    so your accounts, spending and budgets stay up to date without typing every purchase.
  </p>

  <p>
    <a href="https://okanedesu.strayneko.dev"><strong>Try the live demo</strong></a>
    &middot;
    <a href="#getting-started">Run it locally</a>
    &middot;
    <a href="#gmail-sync">Connect Gmail</a>
    &middot;
    <a href="#deploying-with-docker">Deploy with Docker</a>
    <br />
    <sub>English and Bahasa Indonesia</sub>
  </p>
</div>

<p align="center">
  <img src="public/tutorial/dashboard.png" alt="The OkaneDesu overview" width="800">
</p>



<!-- TABLE OF CONTENTS -->
<details>
  <summary>Contents</summary>
  <ol>
    <li>
      <a href="#about-the-project">About the project</a>
      <ul>
        <li><a href="#key-features">Key features</a></li>
        <li><a href="#built-with">Built with</a></li>
      </ul>
    </li>
    <li>
      <a href="#getting-started">Getting started</a>
      <ul>
        <li><a href="#prerequisites">Prerequisites</a></li>
        <li><a href="#local-setup">Local setup</a></li>
        <li><a href="#logging-in">Logging in</a></li>
        <li><a href="#gmail-sync">Gmail sync</a></li>
      </ul>
    </li>
    <li><a href="#configuration">Configuration</a></li>
    <li><a href="#demo-account">Demo account</a></li>
    <li><a href="#deploying-with-docker">Deploying with Docker</a></li>
    <li><a href="#development">Development</a></li>
    <li><a href="#load-testing">Load testing</a></li>
    <li><a href="#license">License</a></li>
  </ol>
</details>



<!-- ABOUT THE PROJECT -->
## About the project

Banks like BCA send an email for every transfer, card payment and top-up. OkaneDesu connects to the Gmail inbox that
gets them, with read-only access, and turns each one into a transaction on the right account. Rules sort them into
categories, and the overview shows where the money went.

### Key features

**Money**
* **Overview:** balances, income and spending by week, month or a custom range, spending by category, and the latest transactions.
* **Transactions:** imported or added by hand, grouped by day, with search and filters by date, account, category,
  type and status. Every edit is kept in an audit trail.
* **Accounts:** bank accounts, cash and e-wallets with their balances. Imported emails find their account by the
  masked number the bank prints (`xxx1234`).
* **Budgets:** a spending limit per category over a range of days, with how much is left or how far over you are.

**Automation**
* **Categories** for money in and money out, each with a colour.
* **Rules** set the category of new transactions by matching their text (`counterparty contains GOJEK`), with
  and/or groups and a priority order.
* **Email review:** emails that couldn't become a transaction wait here with the reason. Fix the cause, then
  reprocess them, enter them by hand, or dismiss them.
* **Gmail sync** runs every night at 00:00 WIB, or on demand, with a history of every run.

**The app**
* English and Bahasa Indonesia, light and dark themes, switched from the account menu.
* A guide on every page and a first-run tutorial.
* An optional read-only demo login for showing the app to others, and a switch to close sign-ups.
* Server and browser errors can go to a Discord channel.

Supported banks: **BCA** (emails from `bca@bca.co.id`). Each bank is an adapter in `src/banks/`.

<p align="right">(<a href="#readme-top">back to top</a>)</p>



### Built with

[Laravel for Rust][laravel-rust-url] for the server, queue and scheduler, [PostgreSQL][postgres-url] for storage, and
[Inertia][inertia-url], [Svelte 5][svelte-url], [TypeScript][typescript-url], [Tailwind CSS 4][tailwind-url] and
[shadcn-svelte][shadcn-url] for the interface, built with [Vite+][vite-plus-url] and [Bun][bun-url].

<p align="right">(<a href="#readme-top">back to top</a>)</p>



<!-- GETTING STARTED -->
## Getting started

### Prerequisites

* [Rust](https://www.rust-lang.org/tools/install) 1.99 or newer (stable)
* [Bun](https://bun.sh) 1.x
* [PostgreSQL](https://www.postgresql.org) 18, installed or in Docker
* Optional: the [`laravel` CLI][laravel-rust-url]. Every `laravel <command>` below also works as
  `cargo run -- <command>`.

Redis is not needed locally: sessions, cache and the queue use the database by default.

### Local setup

1. Clone the repo and install the frontend packages
   ```sh
   git clone <repo-url> okanedesu
   cd okanedesu
   bun install
   ```
2. Start PostgreSQL. With Docker:
   ```sh
   docker run -d --name okanedesu-db -p 5432:5432 \
     -e POSTGRES_PASSWORD=password -e POSTGRES_DB=laravel \
     postgres:18-alpine
   ```
3. Create `.env` and an app key
   ```sh
   cp .env.example .env
   laravel key:generate
   ```
   Then point `DATABASE_URL` in `.env` at your database:
   ```sh
   DATABASE_URL=postgres://postgres:password@127.0.0.1/laravel
   ```
4. Create the tables and fill them with sample data
   ```sh
   laravel migrate
   laravel db:seed
   ```
5. Start everything
   ```sh
   bun run dev
   ```
   This runs four processes side by side and restarts each one when its files change:

   | Name | What |
   |---|---|
   | `server` | The web server (`cargo run`) on <http://localhost:8000> |
   | `queue` | The queue worker that runs Gmail syncs and imports (`queue:work`) |
   | `schedule` | The scheduler for the nightly sync and clean-ups (`schedule:work`) |
   | `vite` | The frontend dev server with hot reload |

   The first start compiles the Rust code and takes a few minutes. Later restarts are quick.

6. Open <http://localhost:8000>.

### Logging in

`laravel db:seed` creates **`test@example.com`** with the password **`password`**, plus three months of transactions,
accounts, categories, rules, budgets, a sample Gmail inbox and a review queue.

To sign up as a new user instead: `MAIL_MAILER=log` prints emails to the `server` output instead of sending them, so
copy the verification link from there.

To start over with an empty database: `laravel migrate:fresh`, then `laravel db:seed` again.

### Gmail sync

Gmail sync needs a Google OAuth client. Without one, the app works, but the **Gmail sync** page says it can't connect.

1. In the [Google Cloud console](https://console.cloud.google.com), create a project and enable the **Gmail API**.
2. Under **Google Auth Platform**, set up the consent screen. While the app is in testing, add your Gmail address
   under **Test users**.
3. Create an **OAuth client ID** of type **Web application**, with this authorised redirect URI:
   ```
   http://localhost:8000/integrations/gmail/callback
   ```
4. Put its ID and secret in `.env` and restart `bun run dev`:
   ```sh
   GOOGLE_CLIENT_ID=...apps.googleusercontent.com
   GOOGLE_CLIENT_SECRET=...
   ```
5. In OkaneDesu, open **Gmail sync**, press **Connect Gmail**, then add your bank under **Banks**.

OkaneDesu only asks for `gmail.readonly`: it can read emails but never send, change or delete them. Email bodies are
deleted after their purge date, and sync runs older than 30 days are pruned every day.

<p align="right">(<a href="#readme-top">back to top</a>)</p>



<!-- CONFIGURATION -->
## Configuration

Everything is set in `.env`; [`.env.example`](.env.example) lists every variable. The ones specific to OkaneDesu:

| Variable | What |
|---|---|
| `DATABASE_URL` | PostgreSQL connection, such as `postgres://postgres:password@127.0.0.1/laravel` |
| `APP_URL` | The address people open, used in email links |
| `MAIL_MAILER` | `log` prints emails to the server output; `resend` sends them with `RESEND_API_KEY` |
| `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` | The Google OAuth client for [Gmail sync](#gmail-sync) |
| `GOOGLE_REDIRECT_URI` | Where Google sends people back to (default `/integrations/gmail/callback`) |
| `REGISTRATION_ENABLED` | `false` closes sign-ups; existing users can still log in (default `true`) |
| `DEMO_EMAIL` | The email of the shared [demo account](#demo-account); empty means no demo account |
| `DISCORD_WEBHOOK_URL` | A Discord webhook that receives server and browser errors; empty turns it off |

<p align="right">(<a href="#readme-top">back to top</a>)</p>



<!-- DEMO -->
## Demo account

### Live demo

Try OkaneDesu at **<https://okanedesu.strayneko.dev>** with this shared login:

| Email | Password |
|---|---|
| `demo@exxample.test` | `DemoAccount123!` |

It comes with three months of sample data. Everyone uses the same account, so others may change what you see. It
can't connect Gmail or change its own name or password.

### Running your own

Set `DEMO_EMAIL` (for example `demo@exxample.test`) to offer a shared login for trying the app. Then seed it:

```sh
laravel db:seed demo
```

It creates that user with the password **`DemoAccount123!`** and the same sample data as the test user. It's safe to
run again, and on a production database: it touches no other user and does nothing once the demo user has data.

In a deploy pipeline, run it after `migrate` with `--force`, since `db:seed` otherwise asks for confirmation in
production:

```sh
okanedesu db:seed demo --force
```

Every deploy can run it. A failed run rolls back completely, and two deploys running at once take turns: the second
waits for the first to finish, then sees its data and skips.

The demo account can browse and edit its transactions, accounts, categories, rules and budgets, but can't connect,
sync or disconnect Gmail, and can't change its own name or password.

<p align="right">(<a href="#readme-top">back to top</a>)</p>



<!-- DEPLOYING -->
## Deploying with Docker

[`compose.yaml`](compose.yaml) builds one image and runs it four times: `migrate` (once, before the others), `app` on
port 8000 (inside Docker's network, for a reverse proxy such as Coolify's), `worker` and `scheduler`. It uses an external PostgreSQL and Redis, so set these in `.env`:

```sh
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...    # make it once with `laravel key:generate --show` and never change it
APP_URL=https://money.example.com
DATABASE_URL=postgres://user:password@db-host/okanedesu
REDIS_URL=redis://redis-host:6379
GOOGLE_REDIRECT_URI=https://money.example.com/integrations/gmail/callback
```

```sh
docker compose up -d --build
```

Add the production redirect URI to the Google OAuth client too.

The image has no Rust toolchain, so the `laravel` CLI doesn't work inside it. The app binary runs the same commands:

```sh
docker compose run --rm app okanedesu migrate:status
docker compose run --rm app okanedesu db:seed demo --force
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>



<!-- DEVELOPMENT -->
## Development

| Command | What |
|---|---|
| `cargo test` | Rust tests (feature tests need the PostgreSQL from `DATABASE_URL`); filter with `cargo test budgets` |
| `cargo clippy --all-targets` | Lint the Rust code |
| `cargo fmt` | Format the Rust code |
| `bun run types:check` | Typecheck the frontend |
| `bun run check` / `bun run check:fix` | Lint and format the frontend |
| `bun run build` | Build the frontend for production into `public/build` |
| `laravel route:list` | Every route |
| `laravel schedule:list` | The scheduled tasks |

| Path | What |
|---|---|
| `src/actions/` | All business logic, one action per file, grouped by domain |
| `src/http/handlers/` | Request handlers: typed input, a policy check, one action, then render or redirect |
| `src/models/` | Models with their factories and policies |
| `src/banks/` | One parser per bank's notification emails |
| `src/routes/` | Web, API and channel routes |
| `database/migrations/`, `database/seeders/` | SQL migrations and sample data |
| `resources/js/pages/` | Inertia pages in Svelte 5 |
| `resources/js/lang/` | `en.json` and `id.json` |
| `tests/` | Feature tests |


<p align="right">(<a href="#readme-top">back to top</a>)</p>



<!-- LOAD TESTING -->
## Load testing

[`tests/load/browse.js`](tests/load/browse.js) is a [k6](https://k6.io) script: each virtual user logs in once, then
opens random pages (overview, transactions with filters, accounts, budgets, rules, email review, Gmail sync, settings)
with 1 to 3 seconds between them. It only reads, so it's safe to point at a seeded database.

```sh
k6 run tests/load/browse.js
# or without installing k6:
docker run --rm --network host -v "$PWD/tests/load:/scripts:ro" grafana/k6 run /scripts/browse.js
```

| Variable | Default | What |
|---|---|---|
| `BASE_URL` | `http://localhost:8000` | The app to test |
| `EMAIL`, `PASSWORD` | `test@example.com`, `password` | The user every virtual user logs in as |
| `VUS` | `20` | Virtual users at the peak |
| `DURATION` | `1m` | How long to hold the peak, after a 30 s ramp-up |

Pass them with `-e`, such as `k6 run -e VUS=100 -e DURATION=5m tests/load/browse.js`. The run fails when more than 1%
of requests fail or the 95th percentile is over 500 ms. Test a release build (`cargo run --release`), not
`bun run dev`, for numbers that mean anything.

<p align="right">(<a href="#readme-top">back to top</a>)</p>



<!-- LICENSE -->
## License

Distributed under the MIT License. See [`LICENSE.md`](LICENSE.md) for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>



<!-- MARKDOWN LINKS & IMAGES -->
[laravel-rust-url]: https://laravel.com/rust/docs
[postgres-url]: https://www.postgresql.org
[inertia-url]: https://inertiajs.com
[svelte-url]: https://svelte.dev
[typescript-url]: https://www.typescriptlang.org
[tailwind-url]: https://tailwindcss.com
[shadcn-url]: https://www.shadcn-svelte.com
[vite-plus-url]: https://viteplus.dev
[bun-url]: https://bun.sh
