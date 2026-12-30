# arkham_gdext

GDExtension thin wrap of [`arkham_rules::host::RulesSession`](../arkham_rules/src/host/mod.rs).

Design: [`docs/design/40-gdext-rules-bridge.md`](../docs/design/40-gdext-rules-bridge.md).

```bash
# from repo root (Rust ≥ 1.87)
cargo build -p arkham_gdext
./scripts/install-gdext.sh      # Linux / macOS
.\scripts\install-gdext.ps1     # Windows (builds & copies arkham_gdext.dll)
```

Godot 4.3+ loads `addons/arkham_rules/arkham_rules.gdextension`. Class: `RulesBridge`.
Formal tabletop scene: `res://ui/tabletop/tabletop.tscn` (smoke test: `res://tests/test_tabletop_bridge.gd`).
