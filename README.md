# Amigo invisible

A small Secret Santa web app. Enter the players, draw the pairs, and share one private link per player. Built with Axum, Maud, SQLite, small vanilla JavaScript files for the reactive inputs, restriction dialog, and copy buttons, and a vendored HTMX build for in-place error updates.

## Run

```sh
cargo run
```

Open <http://localhost:3000>.

Environment variables:

- `BIND_ADDR`: address to listen on. Defaults to `0.0.0.0:3000`.
- `DATABASE_URL`: SQLite connection string. Defaults to `sqlite://amigo-invisible.db`.
- `BASE_URL`: optional public URL used in player links, for example `https://amigo.example.com`. When unset, links use the request's scheme and host, honoring `X-Forwarded-Proto` and `X-Forwarded-Host`.

## Test

```sh
cargo test
```

## Deploy with Docker

The `Dockerfile` builds a multi-stage image: dependencies are compiled in a cached layer, then the app is built and copied into a slim Debian runtime. The image runs as the non-root user `amigo` (UID/GID `10001`), listens on port `3000`, and uses `/data` as its working directory.

```sh
docker build -t amigo-invisible .
docker run -d \
  --name amigo-invisible \
  -p 3000:3000 \
  -v amigo-invisible-data:/data \
  -e BASE_URL=https://amigo.example.com \
  amigo-invisible
```

The SQLite database lives in the `/data` volume. The container must be able to write to it, so bind mounts need to be writable by UID/GID `10001`; a named volume handles ownership automatically.

Runtime configuration:

- `BIND_ADDR`: defaults to `0.0.0.0:3000` in the image.
- `DATABASE_URL`: defaults to `sqlite://amigo-invisible.db`, resolved inside `/data`. Set it to another path inside the mounted volume if needed.
- `BASE_URL`: optional public URL used in player links, for example `https://amigo.example.com`. When unset, links use the request's scheme and host, honoring `X-Forwarded-Proto` and `X-Forwarded-Host`.

## How it works

- `POST /partidas` validates the names and any optional forbidden pairs, draws the pairs, stores the game and the player tokens in SQLite, and redirects to the results page.
- Every player field on the home page has a restriction button that opens a dialog with the other currently named players. Restrictions are symmetric: selecting Beto under Ana means neither Ana nor Beto can be assigned to the other. The dialog is a progressive enhancement over hidden form fields named `prohibido_<player-index>` whose values are the forbidden player names. The server validates every restriction name against the submitted player list (rejecting unknown names, self-restrictions, and malformed indices), and restrictions are only used for the draw: they are not stored in SQLite. If the restrictions make a valid draw impossible, a request without the `HX-Request` header re-renders the home page with a 400 status while keeping the names and restrictions so they can be adjusted. HTMX requests receive only the error banner fragment with a 400 status; the form's `hx-status` attributes explicitly swap only `400` responses into the message area above the form while the inputs and dialog state stay untouched, and suppress swaps for other `4xx`/`5xx` responses. Successful HTMX requests return an `HX-Redirect` header to the results page.
- `GET /partida/{game_id}` shows every player as a square tile in a responsive grid. Each tile has a flowing wavy outline derived from the player's token, so it looks the same on every visit. The initial outline is rendered on the server so the first paint is already correct; the browser script only animates it. The motion pauses for tiles outside the viewport and stays still under `prefers-reduced-motion`. Names are clamped to two lines with an ellipsis when they overflow; the full name stays in the tooltip and the button's accessible label. Clicking a tile copies that player's link and confirms it on the tile; if copying fails, the tile shows the link selected so it can be copied by hand. The game id is a random UUID and acts as the organizer's secret, so this page is only for the person who created the draw.
- `GET /regalo/{token}` shows that player who they are gifting. Tokens are random UUIDs and the link can be opened again at any time.
- The draw places players on a single random cycle that avoids every forbidden pair in both directions, so nobody gifts themselves and, with three or more players, no two players gift each other.

## License

Released under the [MIT License](LICENSE). You may use, modify, and distribute the code, including commercially, as long as the copyright and permission notice are included in copies or substantial portions of the software.
