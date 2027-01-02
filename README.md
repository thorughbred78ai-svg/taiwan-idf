# Taiwan IDF Tool — Design rainfall without the spreadsheet

> **Pain point:** IDF curves and design hyetographs are rebuilt per project. This provides Horner IDF, alternating-block storms, rational-method peaks and climate-uplift scenarios.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-idf && cd taiwan-idf && cargo run --release → http://127.0.0.1:8902`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣降雨頻率 / IDF 工具（taiwan-idf）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-idf)](https://github.com/thorughbred78ai-svg/taiwan-idf/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-idf.git && cd taiwan-idf && cargo run --release`，然後開啟 <http://127.0.0.1:8902>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-idf/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。

Rust axum 單一服務（綁 `127.0.0.1:8902`，前端內嵌 binary、無外部依賴、免金鑰），以 Horner 公式 `I = a / (t + b)^c`（I：mm/hr，t：分鐘）計算台灣設計降雨：

- **IDF 強度表與曲線**：重現期 2/5/10/25/50/100 年 × 延時 5–1440 分鐘，含各延時雨量
- **設計雨型**：交替區塊法（最大值置中央、先右後左），總延時 60–1440 分鐘、單位刻度 5/10/15/30/60 分鐘，雨量組體圖與逐時段表
- **合理化公式**：`Q = C·I·A / 360`（Q：m³/s，I：mm/hr，A：公頃），I 取集流時間 Tc 之 Horner 強度
- **氣候變遷加成係數**：情境選項（見下）或自訂值，乘在強度與雨量上，同時顯示不加成對照
- **CSV 匯出**：IDF 表、雨型、合理化公式計算摘要
- **計算步驟說明**：依目前輸入即時產生逐步說明與檢核要點
- **雙語介面**：頁首按鈕即時切換繁體中文 / English，偏好存 localStorage（`taiwan-idf-lang`）

## 參數來源（重要）

內建三個**範例站**，參數抄錄自公開文獻引述之水利署 Horner 分析成果，**不代表任何地點的現行公告參數**；正式設計請改填主管機關核定之治理規劃報告、雨水下水道規劃報告或水利署最新分析成果所採用參數（介面可直接修改 a、b、c），並經專業技師檢核。

| 範例站 | 來源 |
|---|---|
| 桃園測站、八德測站 | 水務主管機關「出流管制系統操作手冊」表 2-4、表 2-5，引水利署民國 107 年「台灣地區雨量測站降雨強度—延時 Horner 公式分析」對數皮爾遜三型採用值（[手冊 PDF](https://ws.tycg.gov.tw/Download.ashx?u=LzAwMS9VcGxvYWQvMTQxL3JlbGZpbGUvMTQ0NjYvMTA2MTY4Mi%2Flh7rmtYHnrqHliLbns7vntbHmk43kvZzmiYvlhooucGRm&n=5Ye65rWB566h5Yi257O757Wx5pON5L2c5omL5YaKLnBkZg%3D%3D)） |
| 埔心雨量站 | 「逕流分擔推動程序與做法」表 2（桃園航空城出流管制先期報告採用），引經濟部水利署民國 106 年 12 月「台灣地區雨量測站降雨強度-延時 Horner 公式參數分析」（[PDF](http://www.hydraulic.org.tw/upfile/post/236613524.pdf)） |

方法依據：經濟部「排水計畫書洪峰流量及減洪設施量體計算方法」明定雨型以鄰近雨量站 Horner 公式設計、單位刻度 10 分鐘，迴歸係數得參考水利署最新成果報告（[法規查詢](https://law.moea.gov.tw/LawContent.aspx?id=FL084901)）；出流管制實務採集中型雨型、交替區塊法先右後左排列。

氣候加成預設值（1.067 / 1.105 / 1.140 / 1.302）引 IPCC AR6 全球陸地 10 年重現期強降雨強度增幅（增溫 1 / 1.5 / 2 / 4°C 時 +6.7% / +10.5% / +14.0% / +30.2%），經 [TCCIP 臺灣氣候變遷推估資訊與調適知識平台](https://tccip.ncdr.nat.gov.tw/km_newsletter_one.aspx?nid=20230522165431) 彙整。**僅供敏感度情境分析，不是台灣官方設計加成係數**；主管機關另有規定者從其規定。

## API

```bash
curl http://127.0.0.1:8902/api/health
curl http://127.0.0.1:8902/api/stations
curl -X POST http://127.0.0.1:8902/api/idf -H 'content-type: application/json' \
  -d '{"params":[{"return_period":10,"a":750.704,"b":9.623,"c":0.554}],"durations_min":[5,10,30,60,1440],"climate_factor":1.14}'
curl -X POST http://127.0.0.1:8902/api/hyetograph -H 'content-type: application/json' \
  -d '{"a":750.704,"b":9.623,"c":0.554,"duration_min":1440,"interval_min":10,"climate_factor":1.0}'
curl -X POST http://127.0.0.1:8902/api/rational -H 'content-type: application/json' \
  -d '{"runoff_coeff":0.8,"area_ha":10,"a":750.704,"b":9.623,"c":0.554,"tc_min":30,"climate_factor":1.0}'
# 或直接給強度：{"runoff_coeff":0.8,"area_ha":10,"intensity_mm_hr":100}
```

## 建置與執行

```bash
cargo build --release
./target/release/taiwan-idf
# 開啟 http://127.0.0.1:8902
cargo test   # 含手算對照（Horner、雨型質量守恆、合理化公式）
```

## systemd socket activation（閒置自動停）

程式支援 systemd socket activation（無額外依賴）：由 `taiwan-idf.socket` 常駐監聽 `127.0.0.1:8902`，第一個連線才喚醒 `taiwan-idf.service`（fd 3 傳入 listening socket，程式偵測 `LISTEN_FDS` 後接手）；閒置超過 `IDLE_TIMEOUT_SECS` 秒（service 預設 600，設 0 停用）自行 exit 0，socket 仍在、下次連線再喚醒。直接執行 binary 則照常自行 bind。unit 範例在 [`systemd/`](systemd/)（路徑為作者機器佈局，複製後請改 ExecStart / WorkingDirectory）：

```bash
cp systemd/taiwan-idf.service systemd/taiwan-idf.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now taiwan-idf.service   # service 不要 enable
systemctl --user enable --now taiwan-idf.socket     # 只 enable socket
curl http://127.0.0.1:8902/                        # 首次連線喚醒
```

## 記憶體分配器

全域分配器採 [mimalloc](https://github.com/microsoft/mimalloc)（feature `mimalloc`，預設啟用）；`cargo build --release --no-default-features` 可改回系統分配器。小型服務建議 `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0` 降低閒置 RSS（unit 範例已設定）。

## 限制

- 範例站參數為公開文獻抄錄值，可能非最新成果；設計前務必核對主管機關公告/核定參數
- 氣候加成為全球情境敏感度分析，非官方設計係數
- 合理化公式適用小集水區；大面積或需歷線演算者應採單位歷線等方法並依規範判斷
- 本工具不做頻率分析本身（不由雨量紀錄率定 a、b、c），參數須由使用者提供或採範例站
- 僅綁 127.0.0.1、無登入；對外提供服務前請自行加反向代理與存取控制

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/stations`、`/idf`、`/rational` 指令查詢、`/status` 狀態查詢與訂閱變更推播（snapshot 去重）。token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

---

## English

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-idf)](https://github.com/thorughbred78ai-svg/taiwan-idf/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-idf.git && cd taiwan-idf && cargo run --release`, then open <http://127.0.0.1:8902>. Prebuilt binaries (Linux x86_64) are on [Releases](https://github.com/thorughbred78ai-svg/taiwan-idf/releases).

Creator: HHHuang. License: MIT OR Apache-2.0 (see LICENSE).

A single Rust axum service (bound to `127.0.0.1:8902`, front end embedded in the binary, no external dependencies, no API key) for Taiwan design rainfall using the Horner formula `I = a / (t + b)^c` (I in mm/hr, t in minutes):

- **IDF table and curves**: 2/5/10/25/50/100-year return periods x 5-1440 minute durations, with depth per duration
- **Design hyetograph**: alternating-block method (peak centred, right-then-left), storm durations 60-1440 minutes, unit intervals 5/10/15/30/60 minutes, bar chart plus per-block table
- **Rational method**: `Q = C*I*A / 360` (Q in m3/s, I in mm/hr, A in hectares), with I taken at the time of concentration Tc
- **Climate-change uplift factor**: scenario presets (below) or a custom value, applied to intensity and depth, with a no-uplift comparison
- **CSV export**: IDF table, hyetograph, rational-method summary
- **Calculation steps**: live step-by-step explanation and checks for the current inputs
- **Bilingual UI**: header toggle switches Traditional Chinese / English instantly; preference stored in localStorage (`taiwan-idf-lang`)

## Parameter sources (important)

The three built-in stations are **examples** transcribed from public documents that cite Water Resources Agency (WRA) Horner analyses. **They are not the currently adopted parameters for any site.** For design, enter the parameters adopted in the competent authority's approved basin plan, storm-sewer plan, or the latest WRA analysis (a, b, c are editable in the UI) and have the design checked by a licensed professional engineer.

| Example station | Source |
|---|---|
| Taoyuan, Bade | Taoyuan City Water Resources Bureau, *Runoff-control system operation manual*, Tables 2-4 and 2-5, citing the WRA 2018 Horner parameter analysis (log-Pearson type III values) ([manual PDF, Chinese](https://ws.tycg.gov.tw/Download.ashx?u=LzAwMS9VcGxvYWQvMTQxL3JlbGZpbGUvMTQ0NjYvMTA2MTY4Mi%2Flh7rmtYHnrqHliLbns7vntbHmk43kvZzmiYvlhooucGRm&n=5Ye65rWB566h5Yi257O757Wx5pON5L2c5omL5YaKLnBkZg%3D%3D)) |
| Puxin | *Runoff-sharing implementation* paper, Table 2 (adopted in the Taoyuan Aerotropolis runoff-control preliminary reports), citing the WRA December 2017 Horner parameter analysis ([PDF, Chinese](http://www.hydraulic.org.tw/upfile/post/236613524.pdf)) |

Method basis: Taiwan's Ministry of Economic Affairs rules for drainage-plan peak-flow calculation prescribe Horner-formula hyetographs from a nearby gauge with a 10-minute unit interval, with regression coefficients referenced to the latest WRA results ([regulation, Chinese](https://law.moea.gov.tw/LawContent.aspx?id=FL084901)); runoff-control practice uses a centred storm arranged by the alternating-block (right-then-left) rule.

Climate uplift presets (1.067 / 1.105 / 1.140 / 1.302) follow the IPCC AR6 global-land increase in 10-year extreme-rainfall intensity (+6.7% / +10.5% / +14.0% / +30.2% at 1 / 1.5 / 2 / 4 C warming) as summarised by [TCCIP](https://tccip.ncdr.nat.gov.tw/km_newsletter_one.aspx?nid=20230522165431). **They are sensitivity scenarios only, not an official Taiwan design factor**; follow the competent authority's rules where they exist.

## API

See the Chinese section above for curl examples: `GET /api/health`, `GET /api/stations`, `POST /api/idf`, `POST /api/hyetograph`, `POST /api/rational` (the latter accepts either Horner parameters plus `tc_min`, or a direct `intensity_mm_hr`).

## Build and run

```bash
cargo build --release
./target/release/taiwan-idf
# Open http://127.0.0.1:8902
cargo test   # includes hand-calculation checks (Horner, hyetograph mass balance, rational method)
```

## systemd socket activation (idle auto-exit)

The program supports systemd socket activation with no extra dependencies: `taiwan-idf.socket` listens on `127.0.0.1:8902` and wakes `taiwan-idf.service` on the first connection (listening socket passed as fd 3; the program checks `LISTEN_FDS`). After idling longer than `IDLE_TIMEOUT_SECS` (600 in the example unit; 0 disables) it exits with code 0 and is woken again by the next connection. Running the binary directly binds as usual. Example units are in [`systemd/`](systemd/) (paths reflect the author's machine; adjust ExecStart / WorkingDirectory after copying). Enable only the socket, not the service.

## Memory allocator

The global allocator is [mimalloc](https://github.com/microsoft/mimalloc) (feature `mimalloc`, enabled by default); `cargo build --release --no-default-features` falls back to the system allocator. For small services, `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0` reduces idle RSS (already set in the example unit).

## Limitations

- Example-station parameters are transcribed from public documents and may not be the latest results; always verify against parameters announced or approved by the competent authority before design
- Climate uplift is a global-scenario sensitivity analysis, not an official design factor
- The rational method suits small catchments; larger areas or hydrograph routing need unit-hydrograph or similar methods per the applicable standard
- The tool does not perform frequency analysis itself (it does not fit a, b, c from rainfall records); parameters come from the user or the example stations
- Binds 127.0.0.1 only with no login; add a reverse proxy and access control before exposing it

## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/stations`, `/idf`, `/rational` queries, `/status`, plus subscription change pushes (snapshot de-duplication). Token via environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

<!-- related-projects -->
## AI Agent / Skill / MCP

AI Agent 使用說明見 [SKILL.md](SKILL.md)（用途、觸發時機、端點表、curl 範例、限制與安全）；完整 API 說明見 [docs/API.md](docs/API.md)；MCP 調用方式（本 repo 未內建 MCP server，以 HTTP 呼叫或通用 wrapper 映射）見 [mcp/README.md](mcp/README.md)。服務本機位址 `http://127.0.0.1:8902`，呼叫前先 `curl http://127.0.0.1:8902/api/health`。

For AI agents: see [SKILL.md](SKILL.md), [docs/API.md](docs/API.md), and [mcp/README.md](mcp/README.md) (no built-in MCP server; call the local HTTP API at `http://127.0.0.1:8902` or map it with a generic wrapper).

## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：核心計算與內嵌資料皆在本機執行，不抓取上游即時資料，斷網可正常使用；結果僅依使用者輸入與內嵌參數，仍須專業覆核。
- English: Core computation and embedded data run locally with no upstream realtime fetch, so it works offline; results depend only on user input and embedded parameters and still need professional review.

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖台，PMTiles 不適用，明示 cannot_judge。
- 離線行為：本機服務（127.0.0.1:8902）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 存在，但為改版前擷取、本批未重拍，日夜主題外觀以實機為準（缺口如實）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。
