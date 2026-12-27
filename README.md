# Tahu Mirror 0.2.0

Pendamping Tahu Studio untuk Linux Mint 22.2 Cinnamon X11 amd64. Semua kode aplikasi desktop ditulis dalam Rust. GTK 3 dan SDL2 menangani antarmuka. ADB menjalankan scrcpy-server resmi v5.2 di HP, pustaka libavcodec mendekode H.264 di dalam proses Rust, dan pacat serta pactl mengalirkan PCM stereo 48 kHz ke PipeWire atau PulseAudio. Tidak memerlukan klien desktop scrcpy maupun sndcpy.

## Perubahan 0.2.0

- Video USB langsung didekode di aplikasi. Frame VAAPI tetap dalam format NV12 hingga diunggah ke tekstur SDL. SDL menyesuaikan ukuran dan menambahkan bidang hitam pada saat menggambar. Dekoder CPU tetap tersedia.
- Antrean antarutas menampung satu paket video terkompresi. Aplikasi menunggu kiriman data dan menghentikan pemindaian ADB selama sesi aktif.
- Saat permukaan layar HP tidak berubah, aplikasi meminta encoder mengulang gambar setelah 500 ms, sebelumnya 100 ms. Efeknya bergantung pada encoder HP. Batas FPS, bitrate, ukuran video, serta audio PCM stereo 48 kHz tetap sama.
- Tutup aplikasi versi lama setelah sesi selesai, lalu buka versi baru. Gunakan `./target/release/tahu-mirror --demo-60` untuk menguji 60 FPS tanpa HP.

## Menjalankan

Buka paket di folder dist dengan pemasang paket Mint atau gunakan perintah berikut dari folder proyek.

```sh
sudo apt install ./dist/tahu-mirror_0.2.0_amd64.deb
tahu-mirror
```

Tanpa instalasi sistem, jalankan `./target/release/tahu-mirror` dari proyek hasil build. Gunakan tombol **Uji tanpa HP** untuk menampilkan pola bergerak dan mengirim nada 440 Hz ke kanal virtual. Hentikan uji sebelum siaran.

1. Aktifkan USB debugging di opsi pengembang HP. Gunakan kabel data, buka kunci, dan izinkan laptop di dialog ADB. Aplikasi memeriksa perangkat setiap dua detik saat tidak ada sesi aktif. Prioritas ADB mengikuti variabel ADB, lalu ~/Android/Sdk/platform-tools/adb, lalu PATH.
2. Buka Mobile Legends, pilih HP dan klik **Mulai mirroring**. Gunakan 30 FPS (4 Mbps) untuk menghemat sumber daya atau 60 FPS (7 Mbps) untuk gerakan cepat. Pilih CPU jika VAAPI gagal. Tekan Esc di jendela game untuk berhenti.
3. Di Tahu Studio pilih **+ Sumber → Game / Jendela → Tahu Mirror - Game**. Biarkan jendela game terbuka dan jangan diminimalkan. Panel kontrol terpisah sehingga tidak ikut tertangkap.
4. Di **Mixer audio → Audio desktop → Perangkat** pilih **Tahu_Mirror_Game** (`tahu_mirror.monitor`) dan aktifkan kanalnya. Pilih mikrofon fisik secara terpisah. Periksa meter dan buat rekaman lokal sebelum menyiarkan lewat Tahu Studio. Jika memulai sesi baru, pilih ulang jendela dan periksa kanal.
5. Akhiri siaran atau rekaman sebelum menghentikan mirroring. Gunakan **Berhenti** agar port ADB dan kanal virtual dilepas.

## Batasan

- Android 11+ untuk audio internal. Buka kunci saat mulai, terutama Android 11. Mode output menangkap seluruh suara internal HP termasuk notifikasi. Gunakan Jangan Ganggu. Konten terlindungi atau pembatasan vendor bisa menghasilkan layar hitam atau audio senyap.
- Suara HP dialihkan ke kanal virtual tanpa pemantauan speaker lokal. Status audio menunjukkan proses pengiriman berjalan. Pastikan meter Studio bergerak. Studio 0.4.0 memakai kanal desktop untuk suara HP sehingga output laptop tidak ikut dicampur. Mikrofon tetap independen.
- Kanvas 1280×720 menjaga rasio gambar dengan bidang hitam. Server membatasi sisi panjang ke 1280 piksel. HP ultrawide bisa menghasilkan tinggi gambar aktif di bawah 720. FPS adalah batas maksimum dan turun pada layar statis. Dekoder VAAPI menggunakan /dev/dri/renderD128. Tersedia satu sesi audio per pengguna.
- Aplikasi ini tidak mengirim data ke TikTok. Konfigurasi siaran dan kunci RTMP tetap berada di Studio. Latensi USB dan sinkronisasi audio perlu diuji pada perangkat tujuan.

## Pengembangan

Gunakan Rust stable lewat rustup, gcc, make, dpkg-deb dan dependensi runtime pada package/control. Jalankan `make check`, `make test-usb`, lalu `make deb`. Pengujian kedua membutuhkan sesi X11 dan server audio aktif tanpa sesi mirroring lain. Pengujian ini meniru ADB dan aliran perangkat melalui dua soket lokal, tanpa HP. Build memeriksa SHA-256 server terhadap vendor/SHA256SUMS.
