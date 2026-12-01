<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

# Laravel Rust task board

This app is a Laravel for Rust playground for developers coming from Laravel PHP. Register or sign in, then open **Task board** from the starter welcome page. You can add tasks with optional notes, move them between **To do**, **In progress**, and **Done**, and delete them. Each account has its own board.

## Run locally

Install Rust 1.99 or later, Node.js 24 LTS, PostgreSQL, and the Laravel CLI. On a fresh checkout, copy the environment template and install the frontend dependencies. [Laravel for Rust installation guide](https://laravel.com/rust/docs/installation)

```sh
cp .env.example .env
npm ci
laravel key:generate
```

Set `DATABASE_URL` in `.env` to your local PostgreSQL database. The template uses a database named `laravel`. Then run the pending migrations and start the app. [Laravel Rust migrations](https://laravel.com/rust/docs/migrations)

```sh
laravel migrate
laravel migrate:status
laravel dev
```

Open <http://localhost:8000>. For a preconfigured account, run `laravel db:seed local_admin` with `APP_ENV=local`. The credentials are `admin@example.com` and `password`, with standard user permissions. Rerunning the seeder keeps the existing account and password.

Use `cargo run -- <command>` for application commands such as `migrate` if you do not have the Laravel CLI. Use `npm run dev` to start the app, queue worker, and Vite together in that setup.

## Follow a task through the app

| From Laravel PHP | In this app |
| --- | --- |
| `routes/web.php` and auth middleware | [`src/routes/web.rs`](src/routes/web.rs) registers the task endpoints inside the authenticated route group. The `{task}` parameter resolves to a `Task` in the update and delete handlers. |
| Eloquent model and enum cast | [`src/models/task.rs`](src/models/task.rs) defines a `#[model]` and a `TaskStatus` enum that Laravel can use in Postgres, request bodies, and JSON. |
| Form Requests and policies | [`src/http/handlers/tasks.rs`](src/http/handlers/tasks.rs) uses `Valid<T>` to validate input and `TaskPolicy::manage` to enforce ownership. The create handler takes the owner from the session. |
| Schema builder | The [task migration](database/migrations/0001_01_01_000003_create_tasks_table.rs) creates the table and its foreign key in a forward-only Rust migration. |
| Inertia controllers and forms | The [React board](resources/js/pages/Tasks/Index.tsx) submits Inertia forms and renders the refreshed task list, validation errors, and flash messages. |
| HTTP feature tests | [`tests/tasks.rs`](tests/tasks.rs) exercises task creation, status changes, deletion, validation, and account isolation through real routes. |

## Check your changes

```sh
cargo test --locked
npm run check
npm run build
```

The Rust tests use isolated PostgreSQL test databases. Point `.env.testing` at a local PostgreSQL instance if you want to override the database settings in `.env`.

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

If you discover a security vulnerability within Laravel, please send an e-mail to Taylor Otwell via [taylor@laravel.com](mailto:taylor@laravel.com). All security vulnerabilities will be promptly addressed.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
