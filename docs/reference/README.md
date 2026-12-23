# 官方规则参考（PDF + Markdown + ArkhamDB）

本目录存放 **2026 Core Set** 入门规则书、**Grimoire 历史抽出（v1.0）**、**现行 Grimoire v1.2 的版本说明与短摘录**，以及 **[ArkhamDB 规则合集](https://zh.arkhamdb.com/rules)** 离线镜像。引擎规格仍以 [`../design/`](../design/) 为准。

## 权威层级

| 优先级 | 来源 | 说明 |
|---|---|---|
| **1** | 官方 [Grimoire v1.2 PDF](https://cdn.svc.asmodee.net/production-fantasyflightgames/uploads/2026/12/Arkham-Grimoire-v1.2-web.pdf) | **现行裁定**。产品页 [Support](https://www.fantasyflightgames.com/product/arkham-horror-the-card-game/) 列出 v1.2。对照说明见 [`grimoire-v1.2-changelog.md`](grimoire-v1.2-changelog.md) |
| **1b** | [`arkham-grimoire-v1.0.pdf`](arkham-grimoire-v1.0.pdf) / [`.md`](arkham-grimoire-v1.0.md) | 仓库内 **v1.0 历史抽出**（2026 Core 初版）。与 v1.2 冲突时以 v1.2 为准 |
| **2** | [`2026-core-rulebook.pdf`](2026-core-rulebook.pdf) / [`.md`](2026-core-rulebook.md) | 2026 入门规则书 |
| **3** | [ArkhamDB 规则](https://zh.arkhamdb.com/rules) / [`arkhamdb-rules-reference.md`](arkhamdb-rules-reference.md) | 第一版 RR + FAQ + 扩增订；**中文可读**。与 Grimoire 冲突时 **以现行 Grimoire 为准** |

## 文件索引

| 文件 | 来源 | 用途 |
|---|---|---|
| [`2026-core-rulebook.pdf`](2026-core-rulebook.pdf) | AHC100 入门规则书 | 新手流程、回合概览 |
| [`2026-core-rulebook.md`](2026-core-rulebook.md) | PDF 提取 | grep / 全文检索 |
| [`arkham-grimoire-v1.0.pdf`](arkham-grimoire-v1.0.pdf) | Grimoire v1.0 | 历史抽出；非现行版 |
| [`arkham-grimoire-v1.0.md`](arkham-grimoire-v1.0.md) | PDF 提取 | v1.0 全文检索；现行条文见 changelog |
| [`grimoire-v1.2-changelog.md`](grimoire-v1.2-changelog.md) | 官方 v1.2 PDF + 公告 | **v1.0→v1.2 差异、短摘录、出处** |
| [`arkhamdb-rules-reference.md`](arkhamdb-rules-reference.md) | [zh.arkhamdb.com/rules](https://zh.arkhamdb.com/rules) | 英文 RR+FAQ 镜像；**`[symbol]` 记法来源** |
| [`arkham-symbol-notation.md`](arkham-symbol-notation.md) | 本项目约定 | design 文档统一符号表 |
| [`terminology-zh.md`](terminology-zh.md) | 本项目约定 | **简中术语对照**（Retaliate→反击、Alert→警戒 等） |
| [`personal-card-text.md`](personal-card-text.md) | **个人版**（非官方） | 卡面改写：让持续/延时/仍投入/`may` 辖域/取消攻击时点从描述自明（如 06111、08001） |
| [`grimoire-glossary-extract.md`](grimoire-glossary-extract.md) | 手工策展 | 高频条目 + 引擎映射草案 |

版权：Grimoire 与规则书 © Fantasy Flight Games。本目录不收录 v1.2 全文；需要逐字核对时下载上方官方 PDF。

## 刷新离线镜像

```powershell
python -m pip install pypdf
python tools/pdf_to_markdown.py
python tools/fetch_arkhamdb_rules.py
```

PDF 抽出时，自定义图标字体会写成 Unicode 私用区（如 ``）。脚本按 [`arkham-symbol-notation.md`](arkham-symbol-notation.md) 转义为 `[reaction]` / `[action]` / `[free]` 等。已有 Markdown 可再跑 `python tools/pdf_to_markdown.py --rewrite-md`（无需 PDF）。

`pdf_to_markdown.py` 目前仍指向仓库内的 **v1.0** PDF。现行官方文件是 v1.2，不在本仓库内。

## 与 `design/` 文档的分工

| 层次 | 位置 |
|---|---|
| 官方原文 | 官方 PDF（现行 v1.2）；仓库内 v1.0 为历史抽出 |
| 可检索全文 | v1.0 的本目录 `.md`；v1.2 差异见 changelog |
| 引擎抽象 / API | [`../design/`](../design/) |
| 未裁决疑点 | [`../open-questions-master.md`](../open-questions-master.md) |

## Grimoire 关键章节（引擎常查 · 页码按 v1.2）

| 主题 | Grimoire v1.2 | ArkhamDB（近似条目） |
|---|---|---|
| **Drawing Cards** | p.10 | `## Drawing Cards` |
| When / After / Triggering | p.4–5, p.24–25 | Glossary + Appendix I–II |
| 同时结算 | Nested Sequences p.18 | `Priority of Simultaneous Resolution` |
| Initiation + AOO | p.32 | `Appendix I: Initiation Sequence` |
| Framework / Mythos 1.4 | p.28–30 | `Appendix II: Timing and Gameplay` |
| Skill Test ST.1–ST.8 | p.31 | Skill Test Timing |
| Search | p.21 | `## Search` |
| Heal | p.13 | `## Heal` |

v1.0 抽出里的旧页码见 [`arkham-grimoire-v1.0.md`](arkham-grimoire-v1.0.md)。对照表见 [`grimoire-v1.2-changelog.md`](grimoire-v1.2-changelog.md)。

### 已知与 2026 Grimoire 可能存在的差异（查疑时用）

| 主题 | ArkhamDB（旧 FAQ/RR） | 2026 Grimoire |
|---|---|---|
| 空库抽牌 + horror | 完成 **整次 draw 后** 再受 1 horror（FAQ 2.x 表述） | horror 与抽牌 **同时**（v1.0 p.10 / v1.2 p.10） |
| 同时抽 ≥2 张 | 两来源均写 simultaneously + mid-draw shuffle | Grimoire 额外：带 Revelation 的牌 **按入手顺序** resolve（不限 weakness） |
| Heal *in excess* | 旧 RR 亦写超额治疗 | **v1.2 删除** *in excess*；满血/满神智不能治疗 |

> 2026 Grimoire 退役旧 FAQ；上表仅作 **迁移对照**，实现以 **现行 Grimoire v1.2** 为准。

## 版本

- **现行官方**：Grimoire v1.2 · Traces to Nowhere Edition · 公告 2026-12-14  
  PDF：https://cdn.svc.asmodee.net/production-fantasyflightgames/uploads/2026/12/Arkham-Grimoire-v1.2-web.pdf
- **中间官方版**（仓库未入库）：Grimoire v1.1 · 公告 2026-07-14
- **仓库历史抽出**：Grimoire v1.0 · 2026 Core Set
- ArkhamDB 镜像：随 `fetch_arkhamdb_rules.py` 更新
