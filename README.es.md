[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 1755 — Calculadora de Nota de Saltos Ornamentales

![logo](assets/logo.svg)

**Tres del medio, por la dificultad.** Grado de dificultad y siete jueces a lo largo del arco de la plataforma — local y privado.

## Qué hace

- Corte oficial de siete jueces: fuera dos altas y dos bajas, suma de las tres del medio
- Total = suma mantenida × grado de dificultad, con dispersión del panel
- Un panel de jueces mostrando exactamente qué notas contaron

## Demostración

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

![Captura de pantalla](assets/print.png)

## Gráfico

![Gráfico](assets/grafico.svg)

## Cómo ejecutar

Cero dependencias (solo biblioteca estándar de Rust). El servidor escucha solo en `127.0.0.1:17550`.

```console
./bin/ara1755 demo
./bin/ara1755 score exemplo/dive.json
./bin/ara1755 grafico assets/grafico.svg
./bin/ara1755 serve   # http://127.0.0.1:17550
make check
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1755","porta":17550}` · `GET /api/demo` · `POST /api/score` con el formato JSON del ejemplo.

## Pruebas

`make check` ejecuta la suite de pruebas (núcleo, API, diccionarios trilingües de la interfaz y READMEs), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el archivo de ejemplo.

## Privacidad

Local y privado: sin llamadas de red, sin CDN, sin telemetría. Tus entradas nunca salen de esta máquina; la preferencia de idioma queda en `localStorage`.

## Límites honestos

Solo aritmética de la nota — no es arbitraje ni orientación técnica o médica. Salta solo en instalaciones supervisadas, con profundidad y ayuda adecuadas.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (17xx Deporte).
