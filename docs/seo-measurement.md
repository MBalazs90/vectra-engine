# SEO Measurement Workflow

This project now measures two SEO-related areas inside the app:

- field Web Vitals through `/api/track`
- editorial content quality through the post-level SEO checklist in admin

The following metrics still require external tools:

- Google Search Console: impressions, clicks, CTR, average position, indexing
- backlink tools: referring domains and link growth
- topic authority: cluster coverage and internal linking review

## In-App Metrics

### Field Web Vitals

Open `Admin -> Analytics`.

Tracked metrics:

- `TTFB`
- `FCP`
- `LCP`
- `CLS`
- `INP` when supported by the browser

These are collected from real visitors, not synthetic lab runs.

### Editorial SEO Checklist

Open `Admin -> Posts -> New Post` or edit an existing post.

Review before publishing:

- intent fully covered
- original insight included
- first-hand experience or direct analysis
- evidence or sources added
- title and description are clear
- internal links added

Use the notes field to capture gaps or follow-up improvements.

## External Metrics

### Google Search Console

Track these views weekly:

- Performance -> Queries
- Performance -> Pages
- Indexing -> Pages
- Core Web Vitals
- Links

Suggested KPI table:

| KPI | Source | Target |
| --- | --- | --- |
| Impressions | Search Console | growing month over month |
| Clicks | Search Console | growing month over month |
| CTR | Search Console | improve low-CTR pages with title/meta tests |
| Avg. Position | Search Console | improve for target query clusters |
| Indexed Pages | Search Console | all important pages indexed |
| Referring Domains | backlink tool | growing quarter over quarter |

### Backlinks

Recommended tools:

- Ahrefs
- Semrush
- Majestic

Track:

- referring domains
- links to priority articles
- anchor text quality
- broken backlinks

### Topic Authority

Maintain topic clusters in a sheet:

| Cluster | Hub Page | Supporting Posts | Internal Links Reviewed | Notes |
| --- | --- | --- | --- | --- |

Suggested clusters:

- AI agents
- Rust backend engineering
- SEO and blogging systems

## Review Cadence

- per post publish: fill the SEO checklist
- weekly: Search Console pages and queries
- monthly: backlink review and topic cluster gap analysis
- per deploy: Lighthouse CI SEO audit
