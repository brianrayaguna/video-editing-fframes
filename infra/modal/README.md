# Modal.com Cloud GPU & Parallel Render Pipeline untuk `fframes`

Pipeline ini memungkinkan Anda merender proyek `fframes` di cloud menggunakan GPU **Modal.com (`L4`)** dengan **cache kompilasi Rust/FFmpeg/Skia persisten** (`modal.Volume`), baik dalam mode **Single-GPU** maupun **Parallel Distributed Chunk Rendering** (8–10 worker serentak).

## 1. Setup Sekali di Terminal Lokal

```bash
pip install modal
modal setup   # login lewat browser ke akun Modal.com Anda (token disimpan aman di ~/.modal.toml)
```

## 2. Mode Render

### A. Single-GPU Skia Vulkan (`--mode gpu`) — Cocok untuk 1 video harian
```bash
modal run infra/modal/render_fframes.py \
  --package <episode-package> \
  --bin-name <episode-bin> \
  --mode gpu \
  --out productions/<episode>/output/<episode>-modal.mp4
```

### B. Parallel Distributed Chunk Render (`--mode parallel`) — Paling Cepat (8 GPU serentak)
Memecah seluruh frame menjadi 8 slice paralel via `render_frame_chunk.map(...)`, merender audio mastering sekali, lalu menggabungkan semua potongan secara *lossless* (`ffmpeg -c:v copy`):

```bash
modal run infra/modal/render_fframes.py \
  --package <episode-package> \
  --bin-name <episode-bin> \
  --mode parallel \
  --chunks 8 \
  --out productions/<episode>/output/<episode>-modal.mp4
```

## 3. Catatan Performa & Biaya
- **Run pertama:** Membangun container Linux + mengompilasi dependensi `fframes`/FFmpeg/Skia ke `modal.Volume("fframes-cargo-cache")` (~3–5 menit sekali saja).
- **Run ke-2 dan seterusnya:** `CARGO_HOME` & `CARGO_TARGET_DIR` sudah tersimpan di Volume persisten — kompilasi ulang hanya crate produksi (~5–10 detik), lalu render penuh selesai dalam hitungan belasan detik.
- Container otomatis mati (*scale-to-zero*) segera setelah file MP4 selesai diunduh ke laptop Anda.
