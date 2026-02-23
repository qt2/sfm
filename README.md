# sfm

Rust製の群衆シミュレータです。歩行者モデルにはHelbingらのSocial Force Model [^1] を元に、ディスタンスマップを使用したナビゲーションと障害物の斥力計算を追加しています。

## 実行方法

```sh
cargo run -r --example bidirectional
```

`output` フォルダに実行結果のアニメーションGIFが生成されます。

## ディレクトリ構成

- `src`: シミュレータの実装
- `examples`: 各シナリオの定義

新たにシナリオを追加したい場合は、`examples` に追加してください。

[^1]: https://doi.org/10.1103/PhysRevE.51.4282