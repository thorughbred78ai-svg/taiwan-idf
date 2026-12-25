---
name: taiwan-idf
description: "Horner IDF強度-延時-頻率計算、交替區塊法設計雨型、合理化公式尖峰流量，附範例站參數。Horner IDF, alternating-block design hyetograph and rational-method peak flow, with example station parameters. 使用者給Horner參數（a,b,c）要算IDF強度/雨深、設計雨型歷線，或用合理化公式算尖峰流量時。Use for IDF intensity/depth, design hyetograph and rational-method peak flow."
---

# 台灣降雨頻率 / IDF 工具（taiwan-idf）

**Taiwan Rainfall Frequency / IDF Tool** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-idf

## 用途與觸發時機 / Purpose & when to use

Horner IDF強度-延時-頻率計算、交替區塊法設計雨型、合理化公式尖峰流量，附範例站參數。Horner IDF, alternating-block design hyetograph and rational-method peak flow, with example station parameters.

觸發：使用者給Horner參數（a,b,c）要算IDF強度/雨深、設計雨型歷線，或用合理化公式算尖峰流量時。Use for IDF intensity/depth, design hyetograph and rational-method peak flow.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-idf.git
cd taiwan-idf
cargo run --release   # http://127.0.0.1:8902（binary名稱 taiwan-idf）
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行（若該 repo 有 release）
curl http://127.0.0.1:8902/api/health   # 先確認服務已啟動
```

環境變數 / Environment: `IDLE_TIMEOUT_SECS`（預設600，0停用）；**port寫死8902，無PORT環境變數**。注意：port寫死8902，無PORT環境變數。
另有 `systemd/` socket activation 單位（127.0.0.1:8902、閒置600秒自動停）可供本機常駐喚醒。

服務僅綁 `127.0.0.1:8902`、無登入、無需 Authorization header。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI | - | HTML |
| GET | `/api/health` | 健康檢查 | - | JSON {status,service,version} |
| GET | `/api/stations` | 範例站Horner參數 | - | JSON {return_periods,note,stations[{id,name_zh,name_en,source_zh,source_en,params[{return_period,a,b,c}]}]} |
| POST | `/api/idf` | IDF表 | {params:[{return_period,a,b,c}],durations_min?,climate_factor?} | JSON {formula,units,climate_factor,rows[{duration_min,cells[{return_period,intensity_mm_hr,depth_mm}]}]} |
| POST | `/api/hyetograph` | 交替區塊法設計雨型 | {a,b,c,duration_min,interval_min,climate_factor?} | JSON {method,units,duration_min,interval_min,climate_factor,blocks[{index,start_min,end_min,depth_mm,intensity_mm_hr,cumulative_mm}]} |
| POST | `/api/rational` | 合理化公式尖峰流量 | {runoff_coeff,area_ha,intensity_mm_hr?或a,b,c,tc_min?,climate_factor?} | JSON {formula:"Q = C * I * A / 360",units{Q,I,A},peak_flow_m3_s,intensity_mm_hr,runoff_coeff,area_ha,climate_factor} |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8902/api/health
curl http://127.0.0.1:8902/api/stations
curl -X POST http://127.0.0.1:8902/api/idf -H 'content-type: application/json' \
  -d '{"params":[{"return_period":10,"a":750.704,"b":9.623,"c":0.554}],"durations_min":[5,10,30,60,1440],"climate_factor":1.14}'
curl -X POST http://127.0.0.1:8902/api/hyetograph -H 'content-type: application/json' \
  -d '{"a":750.704,"b":9.623,"c":0.554,"duration_min":1440,"interval_min":10,"climate_factor":1.0}'
curl -X POST http://127.0.0.1:8902/api/rational -H 'content-type: application/json' \
  -d '{"runoff_coeff":0.8,"area_ha":10,"a":750.704,"b":9.623,"c":0.554,"tc_min":30,"climate_factor":1.0}'
```

## 輸入輸出 / Input & output notes

強度單位mm/hr、雨深mm、延時min、面積ha、流量Q為m3/s（以回應units欄為準）。climate_factor省略時依程式預設（範例皆明示給值，Agent應明示）。rational可直接給intensity_mm_hr，或給a,b,c+tc_min由IDF推強度。錯誤回400 JSON {error}。

## 限制 / Limitations

- 範例站參數為公開文獻抄錄值，可能非最新成果；設計前務必核對主管機關公告/核定參數。
- 氣候加成為全球情境敏感度分析，非官方設計係數。
- 合理化公式適用小集水區；大面積或需歷線演算者應採單位歷線等方法並依規範判斷。
- 本工具不做頻率分析本身（不由雨量紀錄率定a、b、c），參數須由使用者提供或採範例站。
- 僅綁127.0.0.1、無登入；對外提供服務前請自行加反向代理與存取控制。

## 安全 / Safety

僅綁127.0.0.1、免金鑰、無外部請求。Agent須註明參數來源（範例站或使用者提供）與climate_factor取值，不得把範例參數宣稱為核定值。

- 不要把任何金鑰/token 寫入本檔、README、程式碼或 commit；需要金鑰時用環境變數或單次請求帶入，範例一律佔位符。Never commit keys/tokens; use environment variables or per-request fields with placeholders in docs.
- 本工具為輔助參考，AI 產出須經使用者專業判斷，不得作為行政處分/正式判定之唯一依據。AI output requires professional human judgment and must not be the sole basis for official decisions.

## 雙語摘要 / Bilingual summary

- 繁體中文：台灣降雨頻率 / IDF 工具，本機 Rust axum 服務（`http://127.0.0.1:8902`），端點與限制如上表；先健康檢查、再呼叫、結果附限制說明。
- English: Taiwan Rainfall Frequency / IDF Tool, a local Rust axum service at `http://127.0.0.1:8902`. Health-check first, call the endpoints above, and report results together with the stated limitations.
