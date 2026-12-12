# ⚜️ Lys — Navigateur Souverain (`ca.lysbrowser.app`)

Navigateur web canadien et québécois open-source, léger et axé sur la protection de la vie privée (zéro compte GAFAM, zéro télémétrie, respect de la Loi 25 / LPRPDE).

## Stack technique
- **Cœur :** Rust + Tauri v2 (`unstable` multi-webview)
- **Interface :** HTML / CSS / JavaScript Vanilla

## Feuille de route (2027–2028)
1. Gestion multi-onglets isolés (`tabs.rs`)
2. Bouclier vie privée & Loi 25 natif en Rust (`adblock-rust` + rejet cookies + DNS CIRA DoH)
3. Page d'accueil locale souveraine (zéro requête externe au démarrage)
4. Synchronisation chiffrée de bout en bout sans compte (`crypto_sync.rs`)
