# Amigo invisible

A small Secret Santa web app. Enter the players, draw the pairs, and share one private link per player. Built with Axum, Maud, SQLite, and a small vanilla JavaScript file for the reactive inputs and copy buttons.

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

## How it works

- `POST /partidas` validates the names, draws the pairs, stores the game and the player tokens in SQLite, and redirects to the results page.
- `GET /partida/{game_id}` lists every player's link with a copy button. The game id is a random UUID and acts as the organizer's secret, so this page is only for the person who created the draw.
- `GET /regalo/{token}` shows that player who they are gifting. Tokens are random UUIDs and the link can be opened again at any time.
- The draw places players on a single random cycle, so nobody gifts themselves and, with three or more players, no two players gift each other.
