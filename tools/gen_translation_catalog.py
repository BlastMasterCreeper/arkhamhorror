#!/usr/bin/env python3
"""Generate docs/exports/core-2026-translation-catalog.md from imported JSON."""

from __future__ import annotations

import json
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "exports" / "core-2026-translation-catalog.md"
PACKS = [
    (ROOT / "data/arkhamdb/imported/core_2026.json", "玩家包 core_2026"),
    (ROOT / "data/arkhamdb/imported/core_2026_encounter.json", "遭遇包 core_2026_encounter"),
]


def load(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def esc(s: str) -> str:
    return (s or "").replace("|", "\\|").strip()


def collect(path: Path) -> tuple[dict, list[dict]]:
    data = load(path)
    summary = data.get("_meta", {}).get("ability_compile_summary", {})
    cards: list[dict] = []
    for code, card in data.items():
        if code.startswith("_") or not isinstance(card, dict):
            continue
        segs = card.get("ability_segments") or []
        comps = card.get("compiled_abilities") or []
        if not comps:
            continue
        entries = []
        for c in comps:
            if not isinstance(c, dict):
                continue
            idx = c.get("segment_index")
            body = ""
            kind = ""
            if isinstance(idx, int) and 0 <= idx < len(segs) and isinstance(segs[idx], dict):
                body = segs[idx].get("body") or ""
                kind = segs[idx].get("kind") or ""
            if not body:
                body = c.get("trigger") or ""
            entries.append(
                {
                    "segment_index": idx,
                    "segment_kind": kind or c.get("register_as") or c.get("ability_kind") or "",
                    "original": body,
                    "compiled": c,
                }
            )
        cards.append(
            {
                "code": code,
                "title": card.get("title") or "",
                "card_type": card.get("card_type") or "",
                "text": card.get("text") or "",
                "entries": entries,
                "seg_count": len(segs),
                "comp_count": len(comps),
            }
        )
    cards.sort(key=lambda x: x["code"])
    return summary, cards


def main() -> None:
    lines: list[str] = []
    lines.append("# Core 2026 · 已编译能力原文对照")
    lines.append("")
    lines.append(
        f"> 生成日期：{date.today().isoformat()}  ·  数据源：`data/arkhamdb/imported/*.json`"
    )
    lines.append(">")
    lines.append(
        "> 仅列出 **已有** `compiled_abilities` 的卡段；未编译段落不在此表。"
    )
    lines.append(
        "> `status`：`full` 完整展开 · `partial` 部分 · `effect_only` 仅效果体（hook/费用等未齐）。"
    )
    lines.append("")
    lines.append("## 总览")
    lines.append("")
    lines.append("| 包 | 段落总数 | 已编译 |")
    lines.append("|---|---:|---:|")

    pack_data: list[tuple[Path, str, dict, list[dict]]] = []
    total_seg = total_comp = 0
    for path, label in PACKS:
        summary, cards = collect(path)
        seg = int(summary.get("segment_total", 0))
        comp = int(summary.get("compiled_total", 0))
        total_seg += seg
        total_comp += comp
        lines.append(f"| {label} | {seg} | {comp} |")
        pack_data.append((path, label, summary, cards))
    lines.append(f"| **合计** | **{total_seg}** | **{total_comp}** |")
    lines.append("")
    lines.append("## 目录")
    lines.append("")
    for _path, label, _summary, cards in pack_data:
        anchor = label.replace(" ", "-")
        lines.append(f"- [{label}](#{anchor})（{len(cards)} 张有编译）")
    lines.append("")

    status_count = {"full": 0, "partial": 0, "effect_only": 0, "other": 0}

    for path, label, _summary, cards in pack_data:
        lines.append(f"## {label}")
        lines.append("")
        rel = path.relative_to(ROOT).as_posix()
        lines.append(f"源文件：`{rel}`")
        lines.append("")
        lines.append("| 卡码 | 名称 | 类型 | 已编译段 |")
        lines.append("|---|---|---|---:|")
        for c in cards:
            denom = c["seg_count"] or c["comp_count"]
            lines.append(
                f"| {c['code']} | {esc(c['title'])} | {c['card_type']} | {c['comp_count']}/{denom} |"
            )
        lines.append("")

        for c in cards:
            lines.append(f"### {c['code']} · {c['title']}")
            lines.append("")
            lines.append(f"- **类型**：`{c['card_type']}`")
            if c["text"]:
                text_one = " / ".join(
                    line.strip() for line in c["text"].splitlines() if line.strip()
                )
                lines.append(f"- **卡面全文**：{esc(text_one)}")
            lines.append("")
            for e in c["entries"]:
                compiled = e["compiled"]
                status = str(compiled.get("status", "") or "other")
                if status in status_count:
                    status_count[status] += 1
                else:
                    status_count["other"] += 1
                aid = compiled.get("ability_id", "")
                reg = compiled.get("register_as", "")
                tpl = compiled.get("template", "")
                lines.append(
                    f"#### 段 {e['segment_index']} · `{reg or e['segment_kind']}` · `{aid}` · **{status}**"
                )
                lines.append("")
                lines.append("**原文**")
                lines.append("")
                orig = e["original"] or "（无 segment body；见 trigger/卡面）"
                lines.append("```text")
                lines.append(orig)
                lines.append("```")
                lines.append("")
                if compiled.get("trigger"):
                    lines.append(f"- **trigger**：{esc(str(compiled.get('trigger')))}")
                if tpl:
                    lines.append(f"- **template**：`{tpl}`")
                if compiled.get("translation"):
                    lines.append(f"- **translation**：`{compiled.get('translation')}`")
                if (
                    compiled.get("match_kind")
                    or compiled.get("phase")
                    or compiled.get("timing")
                ):
                    lines.append(
                        "- **hook**：match=`"
                        f"{compiled.get('match_kind', '')}` · phase=`"
                        f"{compiled.get('phase', '')}` · timing=`"
                        f"{compiled.get('timing', '')}`"
                    )
                if compiled.get("action_types"):
                    lines.append(f"- **action_types**：`{compiled.get('action_types')}`")
                if compiled.get("notes"):
                    lines.append(f"- **notes**：{esc(str(compiled.get('notes')))}")
                lines.append("")
                lines.append("**编译 JSON**")
                lines.append("")
                lines.append("```json")
                lines.append(json.dumps(compiled, ensure_ascii=False, indent=2))
                lines.append("```")
                lines.append("")

    lines.append("## 状态统计（已编译条目）")
    lines.append("")
    lines.append("| status | 数量 |")
    lines.append("|---|---:|")
    for key in ("full", "partial", "effect_only", "other"):
        lines.append(f"| `{key}` | {status_count[key]} |")
    lines.append("")
    lines.append("## 维护")
    lines.append("")
    lines.append("重新生成：")
    lines.append("")
    lines.append("```bash")
    lines.append("python3 tools/gen_translation_catalog.py")
    lines.append("```")
    lines.append("")

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)} ({OUT.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
