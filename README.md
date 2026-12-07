<div align="center">

  <a href="https://github.com/Duat-Studio">
    <img src="assets/Duat%20Studio%20Logo_Compressed.png" alt="Duat Studio Logo" width="340" />
  </a>
  <br /><br />
  <img src="assets/Ankhvault%20Logo.png" alt="Ankhvault Logo" width="160" />
  
  # ☥ Ankhvault
  ### Next-Generation Desktop Gaming Launcher & Store
  *A flagship product by **Duat Studio***

  [![Rust](https://img.shields.io/badge/Rust-Tauri%202.0-orange.svg)](https://tauri.app/)
  [![UI](https://img.shields.io/badge/UI-React%20%2B%20CSS%20Glassmorphism-blue.svg)]()
  [![Security](https://img.shields.io/badge/Security-ML--KEM--768%20%2B%20ML--DSA--65-green.svg)]()
  [![Payments](https://img.shields.io/badge/Payments-x402%20Protocol%20(Demo)-indigo.svg)]()
  [![Company](https://img.shields.io/badge/Studio-Duat%20Studio-gold.svg)]()
  [![License](https://img.shields.io/badge/License-MIT-green.svg)]()

</div>

---

## 🏛️ About Ankhvault

**Ankhvault** (by **Duat Studio**) is a state-of-the-art desktop gaming launcher, store, and game platform built with **Rust + Tauri 2.0** and **React Refined Neo-Egyptian Glassmorphism**. Designed with a mythic, quiet, guardian-of-the-vault aesthetic, Ankhvault combines ultra-modern obsidian-and-gold glassmorphism styling with high-performance GPU-accelerated graphics, a **Post-Quantum ML-KEM-768 + ML-DSA-65 encrypted & signed persistent database**, an **x402 Payment Protocol Gateway (Demo)** (supporting USDT and USDC simulated Web3 settlement), automated ZIP package extraction, and native game process management.

<div align="center">
  <img src="assets/Duat%20Studio%20Logo_Compressed.png" alt="Duat Studio Logo" width="320" />
</div>

---

## 🎨 Studio & Product Brand Identity

Ankhvault features a custom dual-palette design system tailored for modern high-DPI displays:

| Brand Level | Primary Accent | Core Palette | Brand Vibe |
| :--- | :--- | :--- | :--- |
| **Duat Studio** *(Company)* | **Antique Gold (`#C9A227`)** | Obsidian (`#0B0E11`), Night Indigo (`#1B1F3B`), Nile Teal (`#0E7C86`), Papyrus (`#F0E6D2`) | Mythic, ancient-futuristic, vault guardian |
| **Ankhvault** *(Product)* | **Brushed Gold (`#E2B954`)** | Obsidian (`#06080D`), Scarab Teal (`#1AB2C0`), Emerald (`#10B981`), Sandstone (`#F4EFE4`) | Refined Neo-Egyptian Luxury, post-quantum vault, layered glassmorphism |

---

## 🌟 Key Features & Enterprise Security

- ⚡ **Rust + Tauri 2.0 Engine Performance**:
  - **Minimal Memory Overhead**: ~40–80 MB RAM footprint while games are running.
  - **Native OS Execution**: High-speed process management (`std::process::Command`), sandboxing, and platform permission management.

- 🔒 **Post-Quantum Vault Security (`src-tauri/src/pqc/` & `src-tauri/src/db.rs`)**:
  - **ML-KEM-768 (NIST FIPS 203)**: Per-device module-lattice key encapsulation generates a fresh 256-bit quantum-resistant shared secret on every vault write, paired with **ChaCha20-Poly1305** authenticated payload encryption (replacing legacy AES-256-GCM).
  - **ML-DSA-65 (NIST FIPS 204)**: Module-lattice digital signatures authenticate both the encrypted vault envelope and every user credential record before decryption or login (replacing legacy SHA-256).
  - **SHAKE256-KDF (NIST FIPS 202)**: 100,000-round domain-separated SHAKE256 password derivation with unique 128-bit salts and constant-time verification.

- 🎨 **Refined Neo-Egyptian Luxury UI (`src/styles/glassmorphism.css`)**:
  - **Obsidian & Brushed Gold Glassmorphism**: Multi-layered ambient radial lighting, subtle geometric grid, specular glass cards, and `Cinzel` + `Inter` + `JetBrains Mono` typography.
  - **Live Post-Quantum Security Inspector (`VaultSecurityModal`)**: Real-time `ML-KEM-768 · ML-DSA-65` status pill in the top bar and sidebar displaying live `SHA3-256` key fingerprints, NIST artifact sizes, and signature verification status.
  - **Upgraded Store, Library & Cart**: Cinematic hero banner with dynamic category filter pills, jewel-tone game card covers, library ownership/install counters, and a two-column x402 checkout summary.

- 💳 **Store Cart & x402 Web3 Payment Protocol (Demo)**:
  - **Game Catalog Pricing**: Free-to-play titles (`$0.00`) and premium games (`$4.99`, `$9.99`, `$14.99`).
  - **x402 Demo Checkout**: Built-in checkout widget supporting **USDT** and **USDC** simulated Web3 payment settlement.
  - **Automated Payouts**: 95% revenue split directly to developers.

- 🚀 **Production Game Downloader & Launch Engine (`src-tauri/src/installer.rs`)**:
  - **Automated Package Extraction**: Downloads compressed game build archives over HTTPS/CDN directly into `%LOCALAPPDATA%/Ankhvault/Games/`.
  - **Native Process Execution**: Discovers executable binaries (`.exe`, `.bat`, `.sh`, `.appimage`) and boots game processes with isolated working directories.

---

## 🛠️ Build & Running Instructions

### Requirements
- **Rust toolchain** (1.75+)
- **Node.js** (v18+) & **npm**

### Launch Development App
Run the Tauri 2.0 app with hot reloading:

```bash
npm run tauri:dev
```

---

## 🏢 Organization

<div align="center">
  <img src="assets/Duat%20Studio%20Logo_Compressed.png" alt="Duat Studio Logo" width="260" />
  <br /><br />
  <b>Duat Studio</b><br />
  <i>Building next-generation gaming experiences and secure client software.</i>
</div>

---

## 📁 Workspace & Repositories

| Repository / Directory | Purpose | Remote URL |
| :--- | :--- | :--- |
| **Ankhvault** (Root `/`) | Desktop Gaming Launcher & Store (Tauri 2.0 + Rust) | [github.com/Bassel1000/Ankhvault](https://github.com/Bassel1000/Ankhvault) |
| **Duat Studio Website** (`/Duat_Studio_Website/`) | Local workspace directory for the former Web Portal & Developer Hub (Vite + React) | GitHub repository deleted |

For detailed workspace mapping, see [REPOSITORY_MAP.md](REPOSITORY_MAP.md).

---

## 📜 License
Distributed under the **MIT License**. See `LICENSE` for details.
