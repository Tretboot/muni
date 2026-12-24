<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
  <img src="assets/logo.svg" alt="Muni" width="300">
</picture>

### 直感が提案し、証明が決める。

現実の世界で、人のそばで動く AI のための小さな言語です。

[![CI](https://github.com/softkid/muni/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/softkid/muni/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-2b2a63)](LICENSE)
[![Status: experimental](https://img.shields.io/badge/status-experimental-e4442b)](spec/guarantees.md)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-00794a)](CONTRIBUTING.md)

[English](README.md) · [한국어](README.ko.md) · **日本語** · [简体中文](README.zh-CN.md) · [Español](README.es.md)

</div>

![人から 0.8 m 離れるロボットが証明され、数字を一つ変えると、近づきすぎる状況を示して拒否される。](assets/demo.gif)

AI には、人のためらいに気づいて動いてほしい。けれども、その推測が当たるかどうかに誰かの安全を賭けたくはありません。

Muni では、エージェントが何を感じ、何をしてよく、何が決して起きてはならないかを書きます。

- **直感の層**は「かすかなためらい」のような手がかりを読み、行動を提案します。小さな表でも大きなモデルでもよく、**間違えてもかまいません**。
- **証明コア**は、どんな提案もルールを破れないことを、プログラムが動く前に数ミリ秒で証明します。

その瞬間に安全だと証明できない提案なら、エージェントは証明済みの安全な行動をとります。

## 試す

[Rust](https://rustup.rs) 1.82 以降が必要です。

```bash
cargo install --git https://github.com/softkid/muni-cli
```

```bash
muni new greeter.muni
```

```bash
muni run greeter.muni --world worst
```

ファイルの `1.3m` を `1.2m` に変えて、もう一度実行してください。Muni は実行を拒否し、どんなときに失敗するかを示します。

## もっと知る

- [例](examples/)：ロボット、部屋、蓄電池、充電器、雨水タンク
- [言語の説明](spec/language.md)、[保証と限界](spec/guarantees.md)（英語）
- [「沈黙の賢者」の物語](docs/story.md)（英語）

Muni は研究用の試作品です。人の安全を任せないでください。このページは短い紹介で、最新の内容は[英語版](README.md)にあります。

## 参加する

証明の知識は要りません。壊してみる、身近なシステムを例として教える、この翻訳を直すなど、どれも助けになります。[CONTRIBUTING](CONTRIBUTING.md) をご覧ください。Issue は日本語でもかまいません。
