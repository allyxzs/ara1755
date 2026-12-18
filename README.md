[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 1755 — Diving Score Calculator

![logo](assets/logo.svg)

**Middle three, times difficulty.** Degree of difficulty and seven judges along the board arc — local and private.

## What it does

- Official seven-judge trimming: drop two high, two low, sum the middle three
- Total = kept sum × degree of difficulty, with panel spread
- A judges panel showing exactly which marks counted

## Demo

```console
$ ./bin/ara1755 demo
judge 1  8.5  kept
judge 2  8.0  dropped
judge 3  9.0  dropped
judge 4  8.5  kept
judge 5  7.5  dropped
judge 6  8.0  kept
judge 7  8.5  dropped
kept sum 25.0 (avg 8.33) x DD 3.0 = 75.0
dropped high 8.5/9.0 | dropped low 7.5/8.0 | spread 1.5 | rating: excellent
```

![Screenshot](assets/print.png)

## Chart

![Chart](assets/grafico.svg)

## How to run

Zero dependencies (Rust standard library only). The server binds only to `127.0.0.1:17550`.

```console
./bin/ara1755 demo
./bin/ara1755 score exemplo/dive.json
./bin/ara1755 grafico assets/grafico.svg
./bin/ara1755 serve   # http://127.0.0.1:17550
make check
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1755","porta":17550}` · `GET /api/demo` · `POST /api/score` with the example JSON shape.

## Tests

`make check` runs the test suite (core math, API, trilingual UI dictionaries and READMEs), regenerates the chart and diffs it byte for byte, and runs the demo plus the example file.

## Privacy

Local and private: no network calls, no CDN, no telemetry. Your inputs never leave this machine; the language preference is kept in `localStorage`.

## Honest limits

Score arithmetic only — not judging, coaching or medical advice. Dive only in supervised facilities with proper depth and spotting.

## License

MIT © 2026 allyxzs. Part of the ARA family (17xx Sport).
