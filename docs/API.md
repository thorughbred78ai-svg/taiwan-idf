# API 說明 / API Reference — taiwan-idf

台灣降雨頻率 / IDF 工具 / Taiwan Rainfall Frequency / IDF Tool · Creator: HHHuang · MIT

Base URL: `http://127.0.0.1:8902`（僅綁 127.0.0.1、無登入、無需 Authorization header；個別端點的金鑰需求見下表與限制）

Horner IDF強度-延時-頻率計算、交替區塊法設計雨型、合理化公式尖峰流量，附範例站參數。Horner IDF, alternating-block design hyetograph and rational-method peak flow, with example station parameters.

## 啟動 / Run

```bash
cargo run --release   # http://127.0.0.1:8902
curl http://127.0.0.1:8902/api/health
```

環境變數 / Environment: `IDLE_TIMEOUT_SECS`（預設600，0停用）；**port寫死8902，無PORT環境變數**。注意：port寫死8902，無PORT環境變數。

## 端點 / Endpoints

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

## 輸入輸出 / Input & output

強度單位mm/hr、雨深mm、延時min、面積ha、流量Q為m3/s（以回應units欄為準）。climate_factor省略時依程式預設（範例皆明示給值，Agent應明示）。rational可直接給intensity_mm_hr，或給a,b,c+tc_min由IDF推強度。錯誤回400 JSON {error}。

## 錯誤處理 / Errors

參數不合法時回 4xx 與 JSON 錯誤訊息（部分端點為中英雙語 `{error,error_zh}`）；上游資料抓取失敗時，具快取的端點回舊快取並標示 `stale`，無快取時回 502 類錯誤。Agent 應把錯誤原文與狀態碼回報使用者，不要以猜測值替代。On error, report the status code and message verbatim; do not substitute guessed values.

## 限制與安全 / Limitations & safety

- 範例站參數為公開文獻抄錄值，可能非最新成果；設計前務必核對主管機關公告/核定參數。
- 氣候加成為全球情境敏感度分析，非官方設計係數。
- 合理化公式適用小集水區；大面積或需歷線演算者應採單位歷線等方法並依規範判斷。
- 本工具不做頻率分析本身（不由雨量紀錄率定a、b、c），參數須由使用者提供或採範例站。
- 僅綁127.0.0.1、無登入；對外提供服務前請自行加反向代理與存取控制。

- 僅綁127.0.0.1、免金鑰、無外部請求。Agent須註明參數來源（範例站或使用者提供）與climate_factor取值，不得把範例參數宣稱為核定值。
- 金鑰/token 不得寫入 repo 或文件；範例一律佔位符。Never write keys/tokens into the repo or docs.
