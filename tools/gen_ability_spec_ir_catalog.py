#!/usr/bin/env python3
"""Regenerate docs/exports/rcore-ability-spec-ir-catalog.md from imported JSON."""

from __future__ import annotations

import json
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
IMPORTED = ROOT / "data/arkhamdb/imported"
OUT = ROOT / "docs/exports/rcore-ability-spec-ir-catalog.md"

PACKS = [
    ("rcore", IMPORTED / "rcore.json"),
    ("core_encounter", IMPORTED / "core_encounter.json"),
]


def main() -> None:
    rows: list[dict] = []
    for pack, path in PACKS:
        data = json.loads(path.read_text(encoding="utf-8"))
        for code, card in sorted(data.items()):
            ir = card.get("ability_spec_ir")
            if not ir:
                continue
            rows.append(
                {
                    "pack": pack,
                    "code": code,
                    "title": card.get("title")
                    or card.get("name")
                    or card.get("real_name")
                    or "",
                    "dup": card.get("duplicate_of") or "",
                    "src": card.get("ability_spec_ir_source") or "",
                    "text": (card.get("text") or "").strip(),
                    "ir": ir,
                    "st7": card.get("ability_spec_ir_st7") or {},
                }
            )

    lines: list[str] = [
        "# Revised Core · AbilitySpecIr 原文对照",
        "",
        f"> 生成日期：{date.today().isoformat()}  ·  数据源：`data/arkhamdb/imported/{{rcore,core_encounter}}.json`",
        ">",
        "> 仅列出 **已有** `ability_spec_ir` 的卡；本表跟随 PR [#198](https://github.com/BlastMasterCreeper/arkhamhorror/pull/198) 分支转译进度。",
        "> 活预览（每批同步）：[`docs/fp/fp-rcore-translation-preview.md`](../fp/fp-rcore-translation-preview.md)",
        "> 计划：[`docs/fp/fp-notz-translation-plan.md`](../fp/fp-notz-translation-plan.md)",
        "",
        f"**已镜像卡数**：{len(rows)}（rcore {sum(1 for r in rows if r['pack']=='rcore')} + encounter {sum(1 for r in rows if r['pack']=='core_encounter')}）",
        "",
        "## 索引",
        "",
        "| pack | id | 名 | 原码 | abilities |",
        "|---|---|---|---|---:|",
    ]
    for r in rows:
        n = len(r["ir"]) if isinstance(r["ir"], list) else 1
        lines.append(
            f"| {r['pack']} | **{r['code']}** | {r['title'] or '—'} | {r['dup'] or '—'} | {n} |"
        )
    lines.append("")

    for r in rows:
        lines.append(f"## {r['code']} · {r['title'] or '(untitled)'}")
        lines.append("")
        meta = []
        if r["dup"]:
            meta.append(f"原码 `{r['dup']}`")
        if r["src"]:
            meta.append(f"source `{r['src']}`")
        meta.append(f"pack `{r['pack']}`")
        lines.append(" · ".join(meta))
        lines.append("")
        lines.append("**EN**")
        lines.append("")
        if r["text"]:
            for para in r["text"].split("\n"):
                lines.append(f"> {para}")
        else:
            lines.append("> _(no text field)_")
        lines.append("")
        lines.append("```json")
        lines.append(json.dumps(r["ir"], ensure_ascii=False, indent=2))
        lines.append("```")
        lines.append("")
        st7 = r.get("st7") or {}
        if st7:
            lines.append(
                "**ST.7 companion EffIr**（`ability_spec_ir_st7` · 完整效果体，与 `st7_plan` 同键）"
            )
            lines.append("")
            lines.append("```json")
            lines.append(json.dumps(st7, ensure_ascii=False, indent=2))
            lines.append("```")
            lines.append("")

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines), encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)} ({len(rows)} cards)")


if __name__ == "__main__":
    main()
