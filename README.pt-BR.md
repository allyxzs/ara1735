# ARA 1735 — Livro de Pontuação de Beisebol

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1735 logo">

> Cada arremesso tem uma marca de lápis — mantenha o livro honesto.

## O que faz

Anotação e registro de arremessos para o diamante — local e privado. Calcula: média de rebatida (×1000), esboço de on-base (×1000), percentual de strikes, índice de contato — mais um índice geral, uma recomendação e um cardápio de jogadas/notas.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, determinística)

```console
$ ./bin/ara1735 demo
Livro de Pontuação de Beisebol
Média de rebatida (×1000): 281
Esboço de on-base (×1000): 361
Percentual de strikes: 65%
Índice de contato: 72
Índice: 75.9/100
Recomendação: A ordem está batendo forte — mantenha o livro e aproveite o rally
```

## Como rodar

```console
./bin/ara1735 serve        # http://127.0.0.1:17350
./bin/ara1735 score exemplo/game.json
./bin/ara1735 grafico assets/grafico.svg
./bin/ara1735 demo --lang pt
make check
```

Só local: o servidor escuta em `127.0.0.1:17350`. Sem chamadas de rede, sem telemetria, sem dependências — só a biblioteca padrão de Rust. A interface web é totalmente trilíngue (seletor EN/PT/ES, preferência salva no navegador, inglês por padrão).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1735","porta":17350}` · `GET /api/demo` · `POST /api/score` com o JSON de exemplo.

## Testes

`make check` roda a suíte de testes (incluindo cobertura trilíngue de UI/README), regenera o gráfico e compara byte a byte, e executa a demo mais o comando principal no exemplo incluído.

## Privacidade

Tudo roda na sua máquina. Seus dados nunca saem de `127.0.0.1`; a única preferência guardada é o idioma da interface no localStorage.

## Limites honestos

As médias usam as fórmulas clássicas; o on-base aqui omite boladas e sacrifícios, então trate como esboço próximo. Os dados da demo são fictícios e fixos (data de referência 2026-12-18); os índices são heurísticas transparentes a partir dos dados que você digita, não medições de atletas ou times reais.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
