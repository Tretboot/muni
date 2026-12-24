<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
  <img src="assets/logo.svg" alt="Muni" width="300">
</picture>

### La intuición sugiere. La demostración decide.

Un lenguaje pequeño para una IA que actúa en el mundo real, cerca de las personas.

[![CI](https://github.com/softkid/muni/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/softkid/muni/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-2b2a63)](LICENSE)
[![Status: experimental](https://img.shields.io/badge/status-experimental-e4442b)](spec/guarantees.md)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-00794a)](CONTRIBUTING.md)

[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · **Español**

</div>

![Se demuestra que un robot se mantiene a 0,8 m de las personas. Al cambiar un número, Muni lo rechaza y muestra en qué situación se acercaría demasiado.](assets/demo.gif)

Nos gustaría que una IA notara cuando alguien duda y actuara en consecuencia. No nos gustaría que la seguridad de nadie dependiera de si acertó.

En Muni escribes qué percibe un agente, qué puede hacer y qué no debe ocurrir nunca.

- Una **capa de intuición** lee señales como «una ligera duda» y sugiere qué hacer. Puede ser una tabla sencilla o un modelo grande, y **puede equivocarse**.
- Un **núcleo de demostración** prueba en unos milisegundos, antes de ejecutar el programa, que ninguna sugerencia puede romper tus reglas.

Si en ese momento no se puede demostrar que una sugerencia es segura, el agente hace algo que sí lo es.

## Pruébalo

Necesitas [Rust](https://rustup.rs) 1.82 o posterior.

```bash
cargo install --git https://github.com/softkid/muni-cli
```

```bash
muni new greeter.muni
```

```bash
muni run greeter.muni --world worst
```

Cambia `1.3m` por `1.2m` en el archivo y ejecútalo otra vez: Muni se niega y te muestra cuándo saldría mal.

## Más información

- [Ejemplos](examples/): un robot, una habitación, una batería, cargadores, un depósito de agua
- [El lenguaje](spec/language.md) y [sus garantías y límites](spec/guarantees.md) (en inglés)
- [El cuento del sabio silencioso](docs/story.md) (en inglés)

Muni es un prototipo de investigación. No confíes en él para proteger a las personas. Esta página es una introducción breve; la versión al día está en [inglés](README.md).

## Participa

No hace falta saber de demostraciones. Ayuda mucho intentar romperlo, proponer un sistema que conozcas como ejemplo o mejorar esta traducción. Consulta [CONTRIBUTING](CONTRIBUTING.md). Puedes abrir issues en español.
