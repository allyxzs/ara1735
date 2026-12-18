# ARA 1735 — Baseball Scorebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1735 logo">

> Every pitch has a pencil mark — keep the book honest.

## What it does

Scorekeeping and pitch log for the diamond — local and private. It computes: batting average (×1000), on-base sketch (×1000), strike percentage, contact index — plus an overall score, a recommendation and a menu of plays/notes.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, deterministic)

```console
$ ./bin/ara1735 demo
Baseball Scorebook
Batting average (×1000): 281
On-base sketch (×1000): 361
Strike percentage: 65%
Contact index: 72
Score: 75.9/100
Recommendation: Lineup is raking — keep the book, enjoy the rally
```

## Run it

```console
./bin/ara1735 serve        # http://127.0.0.1:17350
./bin/ara1735 score exemplo/game.json
./bin/ara1735 grafico assets/grafico.svg
./bin/ara1735 demo --lang en
make check
```

Local only: the server binds to `127.0.0.1:17350`. No network calls, no telemetry, no dependencies — Rust standard library only. The web UI is fully trilingual (EN/PT/ES selector, preference saved in your browser, English by default).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1735","porta":17350}` · `GET /api/demo` · `POST /api/score` with the example JSON.

## Tests

`make check` runs the test suite (including trilingual UI/README coverage), regenerates the chart and diffs it byte-for-byte, and runs the demo plus the main command on the bundled example.

## Privacy

Everything runs on your machine. Your data never leaves `127.0.0.1`; the only stored preference is the UI language in localStorage.

## Honest limits

Averages use the classic formulas; on-base here omits hit-by-pitch and sacrifice flies, so treat it as a close sketch. Demo data is fictional and fixed (reference date 2026-12-18); scores are transparent heuristics from the inputs you type, not measurements of real athletes or teams.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
