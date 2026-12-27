![Tahu Mirror — Android USB untuk Windows dan Linux](assets/banner.png)

# Tahu Mirror

Tampilkan layar dan suara game Android lewat satu kabel USB. Tangkap jendela game di aplikasi siaran, atur volume mikrofon secara terpisah, dan biarkan panel kontrol di luar tayangan.

## Pilih sistem operasi

<p align="center">
  <a href="https://github.com/Fadhips/tahu-mirror/raw/refs/heads/main/dist/tahu-mirror_0.2.0_windows-x64.zip"><img src="assets/download-windows.svg" alt="Unduh Windows 10 atau 11 x64, ZIP portabel beta" width="47%"></a>
  &nbsp;
  <a href="https://github.com/Fadhips/tahu-mirror/raw/refs/heads/main/dist/tahu-mirror_0.2.0_amd64.deb"><img src="assets/download-linux.svg" alt="Unduh Linux Mint 22.2 amd64, DEB" width="47%"></a>
</p>

<p align="center"><b>v0.2.0</b> &nbsp; · &nbsp; <a href="#windows">Panduan Windows</a> &nbsp; · &nbsp; <a href="#linux-mint">Panduan Linux</a> &nbsp; · &nbsp; <a href="dist/SHA256SUMS">SHA-256</a></p>

| | Windows 10/11 x64 | Linux Mint 22.2 Cinnamon X11 |
|---|---|---|
| Paket | [ZIP portabel · 2,5 MiB](dist/tahu-mirror_0.2.0_windows-x64.zip) | [Installer DEB · 984 KiB](dist/tahu-mirror_0.2.0_amd64.deb) |
| Dekode video | OpenH264 di CPU | Intel VAAPI atau CPU |
| Audio game | Audio aplikasi atau perangkat output pilihan | Kanal virtual PipeWire / PulseAudio |
| Pengujian | Beta, demo dan simulasi ADB melalui Wine | USB langsung dengan Redmi Android 15 dan Intel UHD |

**Windows masih beta.** File EXE belum ditandatangani. Pengujian pada Windows asli dengan HP fisik masih diperlukan. Kedua versi memakai scrcpy-server resmi v5.2. Tidak perlu memasang aplikasi desktop scrcpy atau sndcpy.

## Mulai dalam tiga langkah

1. **Siapkan komputer.** Ikuti [panduan Windows](#windows) atau [Linux Mint](#linux-mint). Klik **Uji tanpa HP** untuk memastikan jendela video tampil.
2. **Hubungkan HP.** Aktifkan *USB debugging* di opsi pengembang, gunakan kabel data, buka kunci layar dan izinkan komputer di dialog ADB. Pilih HP yang terdeteksi.
3. **Mulai mirroring.** Buka game, pilih preset, lalu klik **Mulai mirroring**. Di aplikasi siaran pilih jendela **Tahu Mirror - Game**. Biarkan jendela tersebut terbuka. Tekan **Esc** di jendela game untuk mengakhiri sesi.

| Windows · demo 60 FPS | Linux Mint · demo 30 FPS |
|:---:|:---:|
| <img src="assets/windows.png" alt="Panel Tahu Mirror di Wine dengan pilihan output audio" width="435"> | <img src="assets/linux.png" alt="Panel Tahu Mirror di Cinnamon dengan dekoder Intel VAAPI" width="305"> |

### Windows

Ekstrak **seluruh ZIP** ke folder yang bisa ditulis, lalu buka `tahu-mirror.exe`. Demo video bisa berjalan tanpa ADB.

Untuk mirroring USB, unduh [SDK Platform Tools untuk Windows dari Google](https://developer.android.com/tools/releases/platform-tools). Letakkan folder hasil ekstraksi seperti di bawah. Lewati langkah ini bila ADB sudah tersedia di PATH atau lokasi standar Android Studio.

```text
tahu-mirror_0.2.0_windows-x64/
├── tahu-mirror.exe
├── SDL2.dll
├── scrcpy-server-v5.2
├── demo.h264
└── platform-tools/
    ├── adb.exe
    └── ... berkas bawaan lainnya
```

Klik nama HP atau output audio untuk berpindah pilihan. **Default Windows** memutar suara lewat perangkat utama. Untuk memisahkan suara game dari desktop, gunakan sumber audio aplikasi `tahu-mirror.exe` di perangkat lunak siaran yang mendukungnya. Alternatifnya, pilih kabel audio virtual yang sudah terpasang. Tambahkan mikrofon sebagai sumber sendiri dan matikan tangkapan seluruh audio desktop agar suara tidak ganda.

### Linux Mint

Buka DEB dengan pemasang paket Mint, atau jalankan perintah berikut dari folder unduhan.

```sh
sudo apt install ./tahu-mirror_0.2.0_amd64.deb
tahu-mirror
```

Untuk [Tahu Studio](https://github.com/Fadhips/tahu-studio), pilih **+ Sumber → Game / Jendela → Tahu Mirror - Game**. Di **Mixer audio → Audio desktop → Perangkat**, pilih **Tahu_Mirror_Game** (`tahu_mirror.monitor`). Aktifkan kanal itu dan pilih mikrofon fisik secara terpisah. Suara HP masuk ke kanal virtual tanpa pemantauan speaker lokal.

## Pilih preset

| Preset | Bitrate H.264 | Kapan digunakan |
|---|---:|---|
| 720p · 30 FPS | 4 Mbps | Saat komputer juga harus mengodekan siaran atau merekam |
| 720p · 60 FPS | 7 Mbps | Saat ingin gerakan lebih halus dan perangkat mampu mempertahankan 60 FPS |

Kanvas 1280 × 720 menjaga rasio asli. Sisi panjang video dibatasi 1280 piksel, sehingga gambar aktif HP ultrawide bisa lebih pendek dari 720 piksel. Batas FPS berlaku saat ada gerakan. Saat gambar diam, aplikasi meminta encoder HP menunggu 500 ms sebelum mengulang frame.

**Audio internal** menggunakan PCM stereo 48 kHz dan memerlukan Android 11 atau lebih baru. Notifikasi HP bisa ikut terdengar. Aktifkan Jangan Ganggu dan coba rekaman pendek sebelum live. Konfigurasi TikTok dan kunci RTMP tetap di aplikasi siaran.

## Jika ada kendala

- **HP belum muncul** — gunakan kabel data, pastikan status `adb devices -l` adalah `device`, dan periksa driver USB produsen HP pada Windows.
- **Layar hitam** — buka kunci HP. Di Linux, coba dekoder CPU jika VAAPI gagal. Aplikasi dengan perlindungan konten dapat membatasi tangkapan.
- **Suara hilang** — periksa meter audio dan pilihan perangkat setelah memulai sesi baru. Pada Android 11, buka kunci sebelum sesi dimulai.
- **Selesai live** — akhiri siaran dahulu, lalu klik **Berhenti** untuk melepaskan port ADB dan kanal audio.

## Pengembangan

Kode aplikasi desktop ditulis dalam Rust. Protokol USB, deteksi HP dan pembacaan paket audio/video dipakai bersama oleh kedua platform. Dependensi dan lisensi tersedia di [Cargo.lock](Cargo.lock) dan [NOTICE](NOTICE).

- **Linux** — gunakan Rust stable, GCC, Make, dpkg-deb dan dependensi di [package/control](package/control). Jalankan `make check`, `make test-usb` dan `make deb`. Tes USB memakai perangkat simulasi dan memerlukan sesi X11 serta server audio.
- **Windows dari Linux x86_64** — pasang MinGW-w64 GCC/G++, NASM, curl, tar, FFmpeg, zip dan unzip. Jalankan `rustup target add x86_64-pc-windows-gnu`, lalu `make windows`. [Skrip build](package/windows.sh) memeriksa SHA-256 SDL2 dan scrcpy-server, lalu menyiapkan ZIP di `dist/`.

Lisensi aplikasi [GPL-2.0-only](LICENSE). Komponen Android [scrcpy-server](https://github.com/Genymobile/scrcpy/releases/tag/v5.2) didistribusikan tanpa modifikasi.
