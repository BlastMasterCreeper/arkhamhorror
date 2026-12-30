#!/usr/bin/env python3
"""Export official Simplified Chinese card translations from `ahlcg简中信息录入.xlsx`.

Zero external dependencies (uses Python stdlib `zipfile` + `xml.etree.ElementTree`).

Outputs under `data/arkhamdb/translations/zh-cn/`:
  - `pack/core/core.json`             : Classic Core Set (01p + 01c) array
  - `pack/core/core_2026.json`        : Core 2026 player cards array (blank reprints backfilled)
  - `pack/core/core_2026_encounter.json`: Core 2026 encounter cards array
  - `cards_all.json`                  : Unified code-keyed catalog across all 28 card sheets + Revised Core aliases
"""

from __future__ import annotations

import argparse
import json
import re
import zipfile
from datetime import date
from pathlib import Path
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_XLSX = Path(r"G:\arkham horror\ahlcg简中信息录入.xlsx")
TRANS_ROOT = ROOT / "data" / "arkhamdb" / "translations" / "zh-cn"
PACK_CORE_DIR = ROOT / "data" / "arkhamdb" / "pack" / "core"

NS = {
    "m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
    "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
}
T_TAG = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}t"
REL_ID_ATTR = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"

TAG_TYPO_FIXES: dict[str, str] = {
    "[per_invesetigator]": "[per_investigator]",
    "[per_inverstigator]": "[per_investigator]",
    "[intellent]": "[intellect]",
    "[aagility]": "[agility]",
    "[agiility]": "[agility]",
    "[atuo_fail]": "[auto_fail]",
    "[aciton]": "[action]",
    "[reation]": "[reaction]",
    "[rouge]": "[rogue]",
}

HEADER_TO_FIELD: dict[str, str] = {
    "代码": "code",
    "名称": "name",
    "副名称": "subname",
    "特性": "traits",
    "正文": "text",
    "风味文本": "flavor",
    "背面名称": "back_name",
    "背面副名称": "back_subname",
    "背面特性": "back_traits",
    "背面正文": "back_text",
    "背面风味文本": "back_flavor",
}

FIELD_ORDER = (
    "code",
    "name",
    "subname",
    "traits",
    "text",
    "flavor",
    "back_name",
    "back_subname",
    "back_traits",
    "back_text",
    "back_flavor",
)


def normalize_code(raw: str) -> str:
    s = raw.strip()
    if not s:
        return ""
    if s.isdigit() and len(s) < 5:
        return s.zfill(5)
    m = re.match(r"^(\d+)([a-z])$", s)
    if m and len(m.group(1)) < 5:
        return m.group(1).zfill(5) + m.group(2)
    return s


def clean_text(raw: str) -> str:
    if not raw:
        return ""
    s = raw.replace("\r\n", "\n").replace("\r", "\n")
    # Strip accidental multi-space indentation on continuation lines inside Excel cells
    lines = [line.strip() for line in s.split("\n")]
    # Drop leading/trailing empty lines while keeping interior paragraph breaks
    while lines and lines[0] == "":
        lines.pop(0)
    while lines and lines[-1] == "":
        lines.pop()
    s = "\n".join(lines)
    for bad, good in TAG_TYPO_FIXES.items():
        if bad in s:
            s = s.replace(bad, good)
    return s


def clean_single_line(raw: str) -> str:
    s = clean_text(raw).replace("\n", " ")
    return re.sub(r"\s{2,}", " ", s).strip()


def col_index(cell_ref: str) -> int:
    col = "".join(c for c in cell_ref if c.isalpha())
    idx = 0
    for ch in col:
        idx = idx * 26 + (ord(ch.upper()) - ord("A") + 1)
    return idx - 1


def read_xlsx_sheets(xlsx_path: Path) -> list[tuple[str, list[list[str]]]]:
    with zipfile.ZipFile(xlsx_path) as zf:
        shared_strings: list[str] = []
        if "xl/sharedStrings.xml" in zf.namelist():
            ss_root = ET.fromstring(zf.read("xl/sharedStrings.xml"))
            for si in ss_root.findall("m:si", NS):
                shared_strings.append("".join(t.text or "" for t in si.iter(T_TAG)))

        wb_root = ET.fromstring(zf.read("xl/workbook.xml"))
        rels_root = ET.fromstring(zf.read("xl/_rels/workbook.xml.rels"))
        rel_map = {rel.attrib["Id"]: rel.attrib["Target"] for rel in rels_root}

        out: list[tuple[str, list[list[str]]]] = []
        for sh in wb_root.findall(".//m:sheet", NS):
            sname = sh.attrib["name"]
            rid = sh.attrib[REL_ID_ATTR]
            target = "xl/" + rel_map[rid].lstrip("/")
            sroot = ET.fromstring(zf.read(target))
            rows: list[list[str]] = []
            for row in sroot.findall(".//m:sheetData/m:row", NS):
                vals: dict[int, str] = {}
                max_c = -1
                for cell in row.findall("m:c", NS):
                    ci = col_index(cell.attrib["r"])
                    if ci > max_c:
                        max_c = ci
                    ctype = cell.attrib.get("t", "")
                    v_el = cell.find("m:v", NS)
                    is_el = cell.find("m:is", NS)
                    val = ""
                    if ctype == "s" and v_el is not None and v_el.text is not None:
                        val = shared_strings[int(v_el.text)]
                    elif ctype == "inlineStr" and is_el is not None:
                        val = "".join(t.text or "" for t in is_el.iter(T_TAG))
                    elif v_el is not None and v_el.text is not None:
                        val = v_el.text
                    vals[ci] = val
                if max_c >= 0:
                    rows.append([vals.get(i, "") for i in range(max_c + 1)])
            out.append((sname, rows))
        return out


def parse_card_sheet(rows: list[list[str]]) -> list[dict[str, str]]:
    if not rows:
        return []
    header = [h.strip() for h in rows[0]]
    col_map: dict[int, str] = {}
    for idx, col_name in enumerate(header):
        if col_name in HEADER_TO_FIELD:
            col_map[idx] = HEADER_TO_FIELD[col_name]
    if "code" not in col_map.values():
        return []

    cards: list[dict[str, str]] = []
    for row in rows[1:]:
        raw_entry: dict[str, str] = {}
        for idx, field in col_map.items():
            val = row[idx] if idx < len(row) else ""
            if field == "code":
                val = normalize_code(val)
            elif field in ("name", "subname", "traits", "back_name", "back_subname", "back_traits"):
                val = clean_single_line(val)
            else:
                val = clean_text(val)
            if val:
                raw_entry[field] = val
        if not raw_entry.get("code"):
            continue
        ordered = {k: raw_entry[k] for k in FIELD_ORDER if k in raw_entry}
        cards.append(ordered)
    return cards


def load_existing_pack_map(path: Path) -> dict[str, dict[str, str]]:
    if not path.exists():
        return {}
    data = json.loads(path.read_text(encoding="utf-8"))
    out: dict[str, dict[str, str]] = {}
    if isinstance(data, list):
        for item in data:
            if isinstance(item, dict) and item.get("code") is not None:
                code = normalize_code(str(item["code"]))
                entry: dict[str, str] = {"code": code}
                for field in FIELD_ORDER[1:]:
                    val = item.get(field)
                    if isinstance(val, str) and val.strip():
                        entry[field] = (
                            clean_single_line(val)
                            if field in ("name", "subname", "traits", "back_name", "back_subname", "back_traits")
                            else clean_text(val)
                        )
                out[code] = entry
    return out


def collect_duplicate_aliases() -> dict[str, str]:
    aliases: dict[str, str] = {}
    for pack_file in sorted(PACK_CORE_DIR.glob("*.json")):
        data = json.loads(pack_file.read_text(encoding="utf-8"))
        if not isinstance(data, list):
            continue
        for item in data:
            if not isinstance(item, dict):
                continue
            code = normalize_code(str(item.get("code", "")))
            dup = normalize_code(str(item.get("duplicate_of_code", "")))
            if code and dup and code != dup:
                aliases[code] = dup
    return aliases


def main() -> None:
    parser = argparse.ArgumentParser(description="Import Simplified Chinese translations from Excel.")
    parser.add_argument("--xlsx", type=Path, default=DEFAULT_XLSX, help="Path to ahlcg简中信息录入.xlsx")
    args = parser.parse_args()

    if not args.xlsx.exists():
        raise SystemExit(f"Excel file not found: {args.xlsx}")

    existing_c26 = load_existing_pack_map(TRANS_ROOT / "pack" / "core" / "core_2026.json")
    existing_c26e = load_existing_pack_map(TRANS_ROOT / "pack" / "core" / "core_2026_encounter.json")
    aliases = collect_duplicate_aliases()

    sheets = read_xlsx_sheets(args.xlsx)
    all_cards: dict[str, dict[str, str]] = {}
    core_classic_list: list[dict[str, str]] = []
    core_2026_list: list[dict[str, str]] = []
    core_2026_enc_list: list[dict[str, str]] = []

    backfilled_c26 = 0
    sheet_stats: list[tuple[str, int]] = []

    for sname, rows in sheets:
        if sname == "APP简中UI翻译":
            continue
        cards = parse_card_sheet(rows)
        sheet_stats.append((sname, len(cards)))

        for entry in cards:
            code = entry["code"]
            # Backfill blank reprint rows in `core_2026` from existing zh-cn JSON when Excel only lists the code
            if sname == "core_2026" and "name" not in entry and code in existing_c26:
                merged = dict(existing_c26[code])
                merged.update(entry)
                entry = {k: merged[k] for k in FIELD_ORDER if k in merged}
                backfilled_c26 += 1
            elif sname == "core_2026剧本卡" and "name" not in entry and code in existing_c26e:
                merged = dict(existing_c26e[code])
                merged.update(entry)
                entry = {k: merged[k] for k in FIELD_ORDER if k in merged}

            # Store without redundant "code" in cards_all map (key is already code)
            compact_entry = {k: v for k, v in entry.items() if k != "code" and v}
            if compact_entry:
                all_cards[code] = compact_entry

            if sname in ("01p.基础玩家卡", "01c.基础剧本卡"):
                core_classic_list.append(entry)
            elif sname == "core_2026":
                core_2026_list.append(entry)
            elif sname == "core_2026剧本卡":
                core_2026_enc_list.append(entry)

    # Synthesize separate `<code>b` entry if English pack lists `<code>b` (e.g. 12179b from 12179 back_*)
    en_c26e_codes: set[str] = set()
    en_c26e_path = PACK_CORE_DIR / "core_2026_encounter.json"
    if en_c26e_path.exists():
        for item in json.loads(en_c26e_path.read_text(encoding="utf-8")):
            if isinstance(item, dict) and item.get("code"):
                en_c26e_codes.add(normalize_code(str(item["code"])))
    c26e_existing_set = {e["code"] for e in core_2026_enc_list}
    for entry in list(core_2026_enc_list):
        b_code = entry["code"] + "b"
        if b_code in en_c26e_codes and b_code not in c26e_existing_set and entry.get("back_name"):
            b_entry: dict[str, str] = {"code": b_code}
            for src_k, dst_k in (
                ("back_name", "name"),
                ("back_subname", "subname"),
                ("back_traits", "traits"),
                ("back_text", "text"),
                ("back_flavor", "flavor"),
            ):
                if entry.get(src_k):
                    b_entry[dst_k] = entry[src_k]
            core_2026_enc_list.append(b_entry)
            c26e_existing_set.add(b_code)
            all_cards[b_code] = {k: v for k, v in b_entry.items() if k != "code"}

    # Sort pack arrays stably by code
    core_classic_list.sort(key=lambda x: x["code"])
    core_2026_list.sort(key=lambda x: x["code"])
    core_2026_enc_list.sort(key=lambda x: x["code"])

    pack_out_dir = TRANS_ROOT / "pack" / "core"
    pack_out_dir.mkdir(parents=True, exist_ok=True)

    (pack_out_dir / "core.json").write_text(
        json.dumps(core_classic_list, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    (pack_out_dir / "core_2026.json").write_text(
        json.dumps(core_2026_list, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    (pack_out_dir / "core_2026_encounter.json").write_text(
        json.dumps(core_2026_enc_list, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )

    sorted_cards = {k: all_cards[k] for k in sorted(all_cards.keys())}
    sorted_aliases = {k: aliases[k] for k in sorted(aliases.keys())}
    unified = {
        "_meta": {
            "source": args.xlsx.name,
            "exported_at": date.today().isoformat(),
            "card_count": len(sorted_cards),
            "alias_count": len(sorted_aliases),
        },
        "aliases": sorted_aliases,
        "cards": sorted_cards,
    }
    cards_all_path = TRANS_ROOT / "cards_all.json"
    cards_all_path.write_text(
        json.dumps(unified, ensure_ascii=False, separators=(",", ":")) + "\n",
        encoding="utf-8",
    )

    missing_c26 = [c["code"] for c in core_2026_list if not c.get("name")]
    print(f"Exported {len(sorted_cards)} cards ({len(sorted_aliases)} Revised Core aliases)")
    print(f"  core.json                : {len(core_classic_list)} cards")
    print(f"  core_2026.json           : {len(core_2026_list)} cards (backfilled={backfilled_c26}, missing_name={len(missing_c26)})")
    print(f"  core_2026_encounter.json : {len(core_2026_enc_list)} cards")
    print(f"  cards_all.json           : {cards_all_path.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
