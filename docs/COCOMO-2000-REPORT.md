# COCOMO II.2000 & COCOMO 81 Engineering Report — `embr` (`@Embr`)

- **Repository:** https://github.com/cyberia-org/embr
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/embr/cocomo.html
- **Reference:** [YouTube `@embr`](https://youtube.com/@embr)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets (`web/assets/avatar.jpg`)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 874 | 106 | 0 | **768** |
| Rust (`crates/*`) | 2 | 348 | 31 | 10 | **307** |
| Manifests, CI & Scripts | 5 | 90 | 10 | 0 | **80** |
| Markdown Docs (`README.md`) | 1 | 27 | 7 | 0 | **20** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 23 | 4 | 0 | **19** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **1,155** |
| **All Tracked Text Total** | **13** | — | — | — | **1,194** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 1.155$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.155 | 2.79 | 424.4 | 3.69 | 0.76 | **$31,431** | **26,71,601** |
| Basic COCOMO 81 — Semi-Detached | 1.155 | 3.53 | 535.9 | 3.89 | 0.91 | **$39,687** | **33,73,358** |
| COCOMO II.2000 — Nominal | 1.155 | 3.44 | 523.6 | 5.44 | 0.63 | **$38,779** | **32,96,234** |
| COCOMO II.2000 — Classical Calibrated | 1.155 | 1.58 | 240.4 | 4.22 | 0.38 | **$17,806** | **15,13,518** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.155 | 0.69 | 105.5 | 3.30 | 0.21 | **$7,814** | **6,64,226** |

### B. All Tracked Text ($K = 1.194$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.194 | 2.89 | 439.4 | 3.74 | 0.77 | **$32,546** | **27,66,401** |
| Basic COCOMO 81 — Semi-Detached | 1.194 | 3.66 | 556.2 | 3.94 | 0.93 | **$41,190** | **35,01,188** |
| COCOMO II.2000 — Nominal | 1.194 | 3.57 | 543.1 | 5.50 | 0.65 | **$40,222** | **34,18,836** |
| COCOMO II.2000 — Classical Calibrated | 1.194 | 1.64 | 248.8 | 4.26 | 0.38 | **$18,423** | **15,65,955** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.194 | 0.72 | 108.9 | 3.33 | 0.22 | **$8,068** | **6,85,793** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **1,155 SLOC** (`10` files) | **1,194 SLOC** (`13` files) |
| **COCOMO II.2000 — Nominal** | **3.44 PM** · 5.44 mo · **$38,779** (`32,96,234 INR`) | 3.57 PM · 5.50 mo · **$40,222** (`34,18,836 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **1.58 PM** · 4.22 mo · **$17,806** (`15,13,518 INR`) | 1.64 PM · 4.26 mo · **$18,423** (`15,65,955 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.69 PM** · 3.30 mo · **$7,814** (`6,64,226 INR`) | 0.72 PM · 3.33 mo · **$8,068** (`6,85,793 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)
