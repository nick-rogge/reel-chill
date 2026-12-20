# Reel Chill

## By Michael Deas, Nick helped a lil

A multiplayer idle fishing game. Up to 10 players share a boat, cast their lines,
and type to reel fish in when they bite. Your friend's single-player build, now
running on a Rust server that decides every catch and saves everyone's progress.

```
reel-chill/
├── server/              Rust game server (Axum + SQLite)
│   ├── game.json        every rule and number: fish, prices, odds, typing speed, boss
│   ├── schema.sql       the database tables
│   └── src/
│       ├── main.rs      connections, boarding boats, saving, timers, weather
│       ├── boat.rs      one boat: crew, casting, catches, tasks, the boss fight
│       ├── rules.rs     the fishing maths (pick a fish, judge a reel, roll a hat)
│       ├── data.rs      what gets saved for each player and boat
│       └── config.rs    reads game.json
└── client/              Svelte + TypeScript front end (Vite)
    ├── public/assets/   your friend's sprites, hats and music
    └── src/
        ├── App.svelte           picks the screen
        ├── components/          Game, Tutorial, Character, Reel (typing), panels...
        └── lib/
            ├── net.svelte.ts    the connection to the server, and the game state
            ├── scene.ts         draws the boat and the crew
            ├── settings.ts      volume and music settings (this browser only)
            └── art/             your friend's pixel art, aquarium and sound code
```

## Running it

You need Rust and Node. Use two terminals.

**Terminal 1, the server:**

```
cd server
REELCHILL_DEV=1 cargo run
```

`REELCHILL_DEV=1` turns on the "Test: rain + boss" button and lets one person
fight the boss. Leave it off for real play.

**Terminal 2, the front end:**

```
cd client
npm install
npm run dev
```

Open http://localhost:5173. To play with yourself, open a private window too
(each window counts as a different player), click **Boat**, and join with the
code. Bites take 10 seconds while testing; for the real game set `minWait` and
`maxWait` in `server/game.json` to something like 300 and 600.

Ctrl+C on the server saves everyone before it stops.

## Putting it in your repo

This replaces the click-counter test:

- `server/`: replace `src/` and `Cargo.toml`, and add `game.json` and `schema.sql`.
  Your old `reelchill.db` can stay (the old `counter` table is just ignored) or be deleted.
- Your Vite folder: replace it with `client/`, or copy `client/`'s contents into it.
  If your folder has a different name, nothing else needs changing.
- Add the `.gitignore` from here (it keeps out `target/`, `node_modules/` and the database).

## How it works

Each browser opens one WebSocket to the server. The first message says who it
is (a random guest id kept in the browser) and which boat it wants. After that:

1. **Cast.** The browser asks to cast with a bait. The server checks you have
   that bait, picks the fish from the food chain, and starts a timer.
2. **Bite.** When the timer fires, the server sends *you* the words to type,
   and tells the rest of the crew your bobber is bouncing.
3. **Reel.** You type; the browser shows the patience bar. When the words match,
   the browser sends them with your mistake count. The server times it with its
   own clock, decides if the fish stayed on, rolls its size and price, and adds it
   to your dex. Reels faster than anyone can type are thrown out.
4. **Sell, bait or keep.** Each is a message; the server does the maths and
   sends back your new coins, bait box or tank.

The browser never sees the typing prompts in advance, and never decides coins,
fish, hats or task rewards. Editing the page can't give anyone anything.

**Saving:** every player and boat is one row in SQLite, holding a JSON document
(see `server/src/data.rs`). Changes are written every 10 seconds, when someone
leaves, and on Ctrl+C. New features usually only need a new field in `data.rs`
with a default value; old saves keep loading.

**Boats:** a new player gets their own boat and goes straight onto it. Next
time, they land back on their last boat. A link like `/?boat=K7M2QX` joins that
boat. The Boat panel has the invite link, a join box and "Make a new boat".
Opening the game in a second tab closes the first, so nobody is on two boats.

## Changing things

| To change...                                 | Edit                                   |
|----------------------------------------------|----------------------------------------|
| Fish, prices, odds, perks, the food chain    | `server/game.json`, then restart        |
| Typing prompts, typing speed, bite wait      | `server/game.json` → `typing`           |
| Boss strength, crew needed, fight length     | `server/game.json` → `boss`             |
| How a catch is judged, worth, or picked      | `server/src/rules.rs`                   |
| Fish pixel art                               | `client/src/lib/art/fishart.js` (ids must match `game.json`) |
| Character, hats, logo, cards                 | `client/src/lib/art/art.js` and `client/public/assets/` |
| The boat scene                               | `client/src/lib/scene.ts`               |
| Colors and layout                            | `client/src/style.css`                  |
| Music tracks and volumes                     | `client/src/lib/settings.ts`            |

A new fishing mechanic now has two halves: the typing screen in
`client/src/components/Reel.svelte`, and the judging in `judge_reel` in
`server/src/rules.rs`.

## What changed from the single-player build

- The pretend "full boat" crew is gone; the people on the boat are real.
- Fish, coins, hats, tasks and the boss are decided on the server.
- Crew tasks are shared by the boat. When one is done, everyone aboard at that
  moment is paid.
- The home port (for real rain) belongs to the boat, and only the boat's owner
  can set it. The server checks the weather.
- In the boss fight, every fighter types their own words and the server adds up
  the damage. People aboard who aren't fighting still help a little, like before.
- Name, color, hats, tank and coins follow you to any boat.
- "Test: rain + boss" only shows when the server runs in dev mode.

## Not built yet

- **Accounts.** Progress is tied to the browser's guest id, so clearing site
  data or switching computers starts over. A login will attach to the existing
  `players` row, so nobody loses progress when it's added.
- **Boat styles.** Every boat has a `style` (`"classic"` for now) that's saved
  and sent to the browser. Draw a new hull in `scene.ts` per style when the art arrives.
- Tycoon businesses, trading, automation, purchases.

## Going live later

```
cd client && npm run build      # makes client/dist
cd ../server && cargo build --release
./target/release/server         # serves the game and client/dist on port 3000
```

Set `HOST=0.0.0.0` to accept outside connections, `PORT` to change the port, and
put Caddy in front for HTTPS.
