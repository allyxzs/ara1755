[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# ARA 1755 — Calculadora de Nota de Saltos Ornamentais

![logo](assets/logo.svg)

**Três do meio, vezes a dificuldade.** Grau de dificuldade e sete juízes ao longo do arco da plataforma — local e privado.

## O que faz

- Corte oficial de sete juízes: fora duas maiores e duas menores, soma das três do meio
- Total = soma mantida × grau de dificuldade, com dispersão do painel
- Um painel de juízes mostrando exatamente quais notas contaram

## Demonstração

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

![Captura de tela](assets/print.png)

## Gráfico

![Gráfico](assets/grafico.svg)

## Como rodar

Zero dependências (só biblioteca padrão de Rust). O servidor escuta só em `127.0.0.1:17550`.

```console
./bin/ara1755 demo
./bin/ara1755 score exemplo/dive.json
./bin/ara1755 grafico assets/grafico.svg
./bin/ara1755 serve   # http://127.0.0.1:17550
make check
```

## API

`GET /api/health` → `{"ok":true,"agente":"ara1755","porta":17550}` · `GET /api/demo` · `POST /api/score` com o formato JSON do exemplo.

## Testes

`make check` roda a suíte de testes (núcleo, API, dicionários trilíngues da interface e READMEs), regenera o gráfico e compara byte a byte, e executa a demo e o arquivo de exemplo.

## Privacidade

Local e privado: sem chamadas de rede, sem CDN, sem telemetria. Suas entradas nunca saem desta máquina; a preferência de idioma fica no `localStorage`.

## Limites honestos

Apenas aritmética da nota — não é arbitragem nem orientação técnica ou médica. Salte só em instalações supervisionadas, com profundidade e ajuda adequadas.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (17xx Esporte).
