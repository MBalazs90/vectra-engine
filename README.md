# Vectra Engine

A modern blog engine built as a monorepo with a decoupled frontend and backend.

**Live:** [blog.bal4zs.me](https://blog.bal4zs.me)

## Architecture

```
Browser → Cloudflare CDN → ECS Fargate (public IP)
                              ├─ Frontend (Astro, port 80)
                              └─ Backend  (Rust/Axum, port 3000)
```

Both containers run in a single Fargate task sharing `localhost` networking. The frontend proxies `/graphql` and `/api/track` requests to the backend server-side.

## Tech Stack

| Layer | Technology |
|---|---|
| **Frontend** | [Astro 5](https://astro.build) (SSR, Node adapter) + [Tailwind CSS 4](https://tailwindcss.com) |
| **Backend** | [Rust](https://www.rust-lang.org), [Axum 0.8](https://github.com/tokio-rs/axum), [async-graphql 7](https://github.com/async-graphql/async-graphql) |
| **Database** | SQLite via [libsql](https://github.com/tursodatabase/libsql) |
| **Auth** | WebAuthn passkeys ([webauthn-rs](https://github.com/kanidm/webauthn-rs) + [@simplewebauthn/browser](https://simplewebauthn.dev)) |
| **Editor** | [Milkdown](https://milkdown.dev) (WYSIWYG Markdown) |
| **Vector Search** | [Pinecone](https://www.pinecone.io) + [OpenAI](https://openai.com) embeddings |
| **Infrastructure** | [Pulumi](https://www.pulumi.com) (TypeScript), AWS ECS Fargate |
| **CDN/DNS** | [Cloudflare](https://www.cloudflare.com) (proxied DNS, edge caching) |
| **CI/CD** | GitHub Actions → OIDC → AWS STS → ECR → Pulumi deploy |

## Project Structure

```
blog-engine/
├── frontend/          # Astro 5 app
│   └── src/
│       ├── components/    # PostCard, SearchBar, admin/, auth/
│       ├── layouts/       # BaseLayout, PostLayout, AdminLayout
│       ├── pages/         # Public pages, admin dashboard, auth flows
│       ├── lib/           # GraphQL client, WebAuthn, queries
│       └── styles/        # global.css, admin.css
├── backend/           # Rust Axum server
│   └── src/
│       ├── main.rs        # Axum routes, GraphQL handler, analytics
│       ├── config.rs      # YAML-based configuration
│       ├── db/            # SQLite client, migrations
│       ├── graphql/       # Schema, queries, mutations, types
│       ├── auth/          # WebAuthn, sessions, middleware
│       ├── services/      # Posts, markdown, embeddings, images
│       └── pinecone/      # Vector search REST client
├── infra/             # Pulumi IaC (TypeScript)
│   ├── index.ts           # ECS task, security group, IAM roles
│   └── Pulumi.prod.yaml   # Production config (secrets encrypted)
└── .github/workflows/ # CI/CD pipeline
    └── ci.yaml
```

## Key Features

- **Passwordless auth** — WebAuthn passkeys, no passwords stored
- **Hidden admin** — Secret gate URL sets a cookie; `/admin` returns 404 without it
- **GraphQL API** — Protected by API key (server-side) and session cookies (client-side)
- **Semantic search** — Posts embedded via OpenAI, searched via Pinecone
- **AI metadata** — Auto-generated SEO descriptions and tags (GPT-4o-mini)
- **Image pipeline** — EXIF stripping, resizing, WebP/AVIF generation
- **Cookieless analytics** — SHA-256 visitor hashing, no tracking cookies
- **Custom markdown** — `:::qa`, `:::summary`, `:::note`, `:::dl` blocks with XSS protection
- **Edge caching** — `CDN-Cache-Control` headers for Cloudflare

## Development

```bash
# Backend
cd backend
cargo run

# Frontend
cd frontend
npm install
npm run dev
```

The frontend dev server proxies `/graphql` to `localhost:3000` via Vite config.

## Deployment

Pushing to `main` triggers the CI/CD pipeline:

1. **Lint & test** — `cargo clippy`, `cargo test`, `astro build`
2. **Docker build** — Multi-stage builds for both containers, pushed to ECR
3. **Pulumi deploy** — Updates ECS task definition, rolling deploy with circuit breaker
4. **DNS update** — Fetches new task IP, updates Cloudflare A records

Pulumi state is stored in S3 (`s3://vectra-engine-pulumi-state`) with passphrase-encrypted secrets.
