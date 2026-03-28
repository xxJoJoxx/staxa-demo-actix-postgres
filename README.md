# Staxa Demo: Actix Web + PostgreSQL — Contact Manager

A fullstack contact manager application built with **Actix Web 4** and **PostgreSQL 16**. This is a demo/starter template designed for deployment on the [Staxa](https://staxa.dev) PaaS platform.

## Tech Stack

- **Framework**: Actix Web 4
- **Language**: Rust 1.77
- **Database**: PostgreSQL 16
- **Templates**: Tera (Jinja2-like)
- **ORM/Query**: SQLx (async, runtime queries)
- **Port**: 8080

## Features

- Full CRUD for contacts (create, read, update, delete)
- Server-rendered HTML with Tera templates
- JSON API endpoints (`/api/contacts`)
- Health check endpoint (`/healthz`) with database connectivity verification
- Automatic database migrations on startup
- Idempotent seed data (3 sample contacts)
- Form validation (name and email required, email format check)
- Responsive, minimal UI

## Environment Variables

| Name | Required | Default | Description |
|------|----------|---------|-------------|
| `DATABASE_URL` | Yes | — | PostgreSQL connection string |
| `PORT` | No | `8080` | Server port |

## Local Development

1. Ensure you have Rust 1.77+ and PostgreSQL 16 installed.

2. Create the database:
   ```bash
   createdb actix_postgres
   ```

3. Set environment variables:
   ```bash
   export DATABASE_URL="postgresql://postgres:postgres@localhost:5432/actix_postgres"
   ```

4. Run the application:
   ```bash
   cargo run
   ```

5. Visit http://localhost:8080

## Running with Docker

```bash
docker build -t staxa-demo-actix-postgres .
docker run -e DATABASE_URL="postgresql://postgres:postgres@host.docker.internal:5432/actix_postgres" -p 8080:8080 staxa-demo-actix-postgres
```

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/` | Contact list (HTML) |
| `GET` | `/contacts/new` | New contact form (HTML) |
| `POST` | `/contacts` | Create contact (form) |
| `GET` | `/contacts/:id` | View contact (HTML) |
| `GET` | `/contacts/:id/edit` | Edit contact form (HTML) |
| `POST` | `/contacts/:id/edit` | Update contact (form) |
| `POST` | `/contacts/:id/delete` | Delete contact (form) |
| `GET` | `/api/contacts` | List all contacts (JSON) |
| `POST` | `/api/contacts` | Create contact (JSON) |
| `GET` | `/api/contacts/:id` | Get contact (JSON) |
| `PUT` | `/api/contacts/:id` | Update contact (JSON) |
| `DELETE` | `/api/contacts/:id` | Delete contact (JSON) |
| `GET` | `/healthz` | Health check (JSON) |

## Deployment on Staxa

This app is designed as a Staxa template. When deployed:

- `DATABASE_URL` is injected automatically by the platform
- The app listens on `0.0.0.0:8080`
- Migrations and seed data are applied automatically on startup
- No authentication required (demo app)
