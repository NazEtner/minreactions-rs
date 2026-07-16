# minreactions-rs

A minimal, anonymous emoji-reaction backend for static blogs. Single binary, SQLite storage, no accounts, no cookies, no IP addresses stored.

## How it works

- Visitors are identified by a random ID the client generates and keeps in `localStorage`. The server never stores IP addresses; they are only used in memory for rate limiting.
- One `(slug, emoji, visitor)` triple is one reaction. Posting the same triple again removes it (toggle).
- Slugs are restricted to kebab-case, emoji to a configurable allowlist.

## API

### `GET /reactions/{slug}?visitor=<id>`

```json
{
  "slug": "my-post",
  "counts": { "👍": 3, "❤️": 1, "🎉": 0, "🚀": 0, "👀": 0 },
  "reacted": ["👍"]
}
```

`visitor` is optional; without it `reacted` is empty.

### `POST /reactions/{slug}`

```json
{ "emoji": "👍", "visitor": "3f9c1a2b-..." }
```

Response:

```json
{ "slug": "my-post", "emoji": "👍", "count": 4, "reacted": true }
```

Errors: `400` invalid slug/emoji/visitor, `429` rate limited, `500` internal.

### `GET /healthz`

Returns `ok`.

## Configuration

Pass a TOML file as the first argument (or via `MINREACTIONS_CONFIG`). Every key is optional; see [config.example.toml](config.example.toml) for defaults.

```
minreactions-rs config.toml
```

- `server.client_ip_header` — header to read the client IP from for rate limiting (default `CF-Connecting-IP`, for use behind Cloudflare Tunnel). Set to `""` to use the socket peer address instead. Only trust this header when a proxy you control sets it.
- `cors.allowed_origins` — origins allowed to call the API from the browser (default: none).
- `reactions.allowed_emoji` — the emoji set clients may post.
- `rate_limit.max_posts` / `window_secs` — per-IP POST budget.

## Client example

```js
const API = "https://api.example.com";
const visitor =
  localStorage.visitor ??= crypto.randomUUID();

const res = await fetch(`${API}/reactions/${slug}?visitor=${visitor}`);
const { counts, reacted } = await res.json();

await fetch(`${API}/reactions/${slug}`, {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ emoji: "👍", visitor }),
});
```

## Build & run

```
cargo build --release
./target/release/minreactions-rs config.toml
```

SQLite (bundled) is the only storage; the database file is created on first run.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
