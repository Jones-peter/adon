# Registry API (Redoc)

The adon Package Registry exposes an OpenAPI 3.1 HTTP API used by `adon search`,
`adon add`, and `adon publish` (planned for Phase 4 alongside `RFC-0003`).

- **[Open interactive Redoc viewer](registry.html)** *(renders `registry-openapi.yaml` in browser)*
- **[Download OpenAPI 3.1 YAML spec](registry-openapi.yaml)**

## Planned endpoints

| Method & Path | Purpose |
| --- | --- |
| `GET /packages` | Search packages by text, `kind`, and pagination |
| `GET /packages/{name}` | Retrieve package metadata, repository URL, and published versions |
| `GET /packages/{name}/{version}` | Retrieve version manifest, `adon_range`, declared permissions, and tarball SHA-256 |
| `POST /packages/{name}/publish` | Publish a signed package release with 2FA / OIDC provenance |

!!! note "Open Question O8"
    Whether the initial Phase 4 rollout backs this API with a git/static JSON
    index or a dedicated hosted service is tracked in [Open decisions](../open-decisions.md).
