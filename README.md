# Giochi da tavolo

Suite locale di **20 giochi da tavolo** in Rust per Debian (X11 + OpenGL 2.1), senza dipendenze o API esterne, con intelligenza artificiale locale e interfaccia multilingua.

## Giochi inclusi
- **Classici e astratti:** Scacchi, Dama italiana, Reversi/Othello, Forza 4, Gomoku, Puntini, Tablut, Quarto, Mulino, Halma, Pentago, Mancala/Kalah, Backgammon, Oware, Pente, Abalone
- **Aggiunti in seguito:** Go 9×9, Hex 11×11 (con regola dello scambio), Blokus Duo (14×14), Stratego duello (10×10 con nebbia di guerra)

### Aggiornamento pacchetto `.deb` (versione `fix`)
È disponibile la versione aggiornata del pacchetto (`giochi-da-tavolo_2.0.0_fix_amd64.deb`) nella sezione **Releases**:
- **Compatibilità PC datati:** include uno script di avvio automatico che forza il rendering software (`LIBGL_ALWAYS_SOFTWARE=1`) e il profilo `--pc-datato` sulle schede grafiche Intel legacy (come **Intel 946GZ / 945G / GMA 950 / i915**) o in assenza di OpenGL hardware, evitando il problema dello schermo nero all'avvio.
- **Installazione:**
  ```bash
  sudo dpkg -i giochi-da-tavolo_2.0.0_fix_amd64.deb

## Lingue supportate
- Italiano (fallback predefinito se la lingua di sistema non è supportata)
- Inglese
- Francese
- Tedesco
- Spagnolo

## Compilazione e test
```bash
cargo test
cargo build --release
