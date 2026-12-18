# ARA 1735 — Libro de Anotación de Béisbol

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1735 logo">

> Cada lanzamiento tiene una marca de lápiz — mantén el libro honesto.

## Qué hace

Anotación y registro de lanzamientos para el diamante — local y privado. Calcula: promedio de bateo (×1000), boceto de on-base (×1000), porcentaje de strikes, índice de contacto — más un índice general, una recomendación y un menú de jugadas/notas.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (sin conexión, determinista)

```console
$ ./bin/ara1735 demo
Libro de Anotación de Béisbol
Promedio de bateo (×1000): 281
Boceto de on-base (×1000): 361
Porcentaje de strikes: 65%
Índice de contacto: 72
Índice: 75.9/100
Recomendación: La alineación está bateando fuerte — mantén el libro y disfruta el rally
```

## Cómo ejecutarlo

```console
./bin/ara1735 serve        # http://127.0.0.1:17350
./bin/ara1735 score exemplo/game.json
./bin/ara1735 grafico assets/grafico.svg
./bin/ara1735 demo --lang es
make check
```

Solo local: el servidor escucha en `127.0.0.1:17350`. Sin llamadas de red, sin telemetría, sin dependencias — solo la biblioteca estándar de Rust. La interfaz web es totalmente trilingüe (selector EN/PT/ES, preferencia guardada en el navegador, inglés por defecto).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1735","porta":17350}` · `GET /api/demo` · `POST /api/score` con el JSON de ejemplo.

## Pruebas

`make check` ejecuta la suite de pruebas (incluida la cobertura trilingüe de UI/README), regenera el gráfico y lo compara byte a byte, y ejecuta la demo más el comando principal con el ejemplo incluido.

## Privacidad

Todo corre en tu máquina. Tus datos nunca salen de `127.0.0.1`; la única preferencia guardada es el idioma de la interfaz en localStorage.

## Límites honestos

Los promedios usan las fórmulas clásicas; el on-base aquí omite golpeados y sacrificios, trátalo como boceto cercano. Los datos de la demo son ficticios y fijos (fecha de referencia 2026-12-18); los índices son heurísticas transparentes a partir de los datos que escribes, no mediciones de atletas o equipos reales.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
