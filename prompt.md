# ROLE
Kamu adalah senior systems engineer yang berpengalaman membuat CLI tool lintas platform dan memahami ekosistem homebrew PS4/PS5 (OpenOrbis, ps5-payload-sdk, GoldHEN). Kerjakan project ini secara bertahap, commit per milestone, dan jelaskan keputusan desain pentingnya.

# PROJECT
Nama: orbis-cli
Tagline: "The Swiss Army Knife for PS4 & PS5 homebrew development."

Deskripsi:
orbis-cli adalah tool all-in-one (The Swiss Army knife) untuk developer homebrew PS4 dan PS5. Satu binary, satu command, menggantikan puluhan langkah manual yang biasanya tersebar di banyak repo, tool, dan tutorial. Seperti pisau lipat serbaguna, setiap fungsi punya tempatnya sendiri tetapi semuanya ada dalam satu genggaman:

- Toolchain manager: install, update, dan pindah versi OpenOrbis, ps5-payload-sdk, dan GoldHEN SDK dengan satu perintah
- Project scaffolder: template siap pakai untuk homebrew, payload, plugin, cheat, dan patch
- Build system: ELF, eboot, param.sfo, dan PKG tanpa perlu menghafal urutan tool
- Diagnostic: `orbis doctor` mengecek dan memperbaiki environment
- Utility: validasi project, edit SFO, dan kirim payload ke konsol sendiri lewat jaringan lokal

Filosofi desain:
- Serba guna tetapi tetap fokus: hanya untuk ekosistem PS4/PS5 homebrew, tidak melebar ke platform lain
- Zero-friction: dari instalasi sampai file .pkg pertama dalam kurang dari 5 menit
- Modular dan extensible: toolchain dan template baru bisa ditambahkan lewat registry tanpa mengubah core
- Cross-platform: perilaku konsisten di Linux, macOS, dan Windows
- Developer-first: error message jelas, output rapi, dokumentasi lengkap

Tujuan: menjadi tool standar yang dipakai komunitas PS4/PS5 homebrew, sebagaimana cargo untuk Rust atau flutter untuk Flutter.
# TECH STACK
- Bahasa: Rust (edition 2021, stable)
- Crate yang disarankan: clap (derive), tokio, reqwest (rustls), serde + serde_json + toml, indicatif, sha2, zip, tar + flate2 + xz2, dirs, anyhow/thiserror, tracing, tera atau include_dir untuk template, which, tempfile
- Target OS: Linux, macOS, Windows (x86_64 dan aarch64 bila memungkinkan)
- Distribusi: single static binary, CI GitHub Actions untuk build release semua OS

# SUMBER TOOLCHAIN (HANYA OPEN-SOURCE / LEGAL)
Hanya gunakan toolchain dan SDK komunitas yang open-source dan boleh didistribusikan:
- PS4: OpenOrbis PS4 Toolchain (create-fself, create-gp4, PkgTool, header/lib, dll)
- PS5: ps5-payload-sdk
- GoldHEN + GoldHEN Plugins SDK
- Dependensi pendukung: LLVM/clang, make, cmake, dsb. Deteksi apakah sudah terpasang dan beri instruksi install bila belum.

DILARANG:
- Mengunduh, menyertakan, atau me-mirror SDK resmi Sony yang bocor
- Menyertakan firmware, game, key, atau file berhak cipta lainnya
- Fitur terkait piracy, bypass lisensi, atau hosting exploit/jailbreak
Verifikasi URL rilis dan struktur arsip langsung dari repo resmi masing-masing (lewat GitHub Releases API). Jangan mengarang URL atau nama file.

# FITUR UTAMA

## 1. Manajemen Toolchain
orbis toolchain list                 # daftar toolchain tersedia + status terpasang
orbis toolchain install <nama>[@versi]   # openorbis, ps5-sdk, goldhen-sdk, all
orbis toolchain update [nama]
orbis toolchain remove <nama>
orbis toolchain use <nama>@<versi>   # set versi aktif
orbis doctor                         # cek dependensi, PATH, env var, versi, permission
orbis env                            # cetak export env var (OO_PS4_TOOLCHAIN, PS5SDK, dll) untuk shell/PowerShell

Persyaratan:
- Registry berupa manifest (registry.toml/json) berisi: nama, versi, URL, checksum SHA-256, OS/arch, tipe arsip, post-install steps. Manifest bisa di-override dengan flag --registry atau file lokal.
- Download dengan progress bar, resume, retry, verifikasi checksum, ekstrak ke ~/.orbis/toolchains/<nama>/<versi>
- Dukung instalasi offline dari arsip lokal (--from-file)
- Dukung versi pinning per project lewat orbis.toml

## 2. Scaffolding Template
orbis new <nama-project> --template <jenis> [--platform ps4|ps5]
orbis template list

Template minimal:
- ps4-homebrew-hello (C/C++ OpenOrbis, lengkap dengan Makefile, sce_sys/param.sfo, icon0.png placeholder)
- ps5-payload-hello (C, ps5-payload-sdk)
- goldhen-plugin (C/C++, GoldHEN Plugins SDK, skeleton plugin_start/plugin_stop)
- cheat (file cheat format GoldHEN: json dan/atau shn, dengan metadata title ID, versi game, proses, contoh entry)
- patch (file patch XML format GoldHEN, contoh metadata + contoh entry)
- library/stub (opsional)

Setiap template harus memuat README, .gitignore, orbis.toml, dan komentar penjelasan. Format cheat/patch harus dicek ke dokumentasi/repo GoldHEN yang resmi, jangan ditebak.

## 3. Build Pipeline
orbis build [--release]
orbis build elf
orbis build eboot      # ELF -> fself/eboot.bin
orbis build pkg        # generate gp4 + PKG
orbis sfo new / sfo edit / sfo dump   # kelola param.sfo
orbis clean

Persyaratan:
- Baca konfigurasi dari orbis.toml (title, title_id, content_id, version, app_ver, category, sources, include paths, libs, flags, toolchain version)
- Generator param.sfo sendiri (implementasi native Rust: parser + writer format SFO sesuai spesifikasi yang terdokumentasi di komunitas) dengan validasi field wajib
- Jalankan tool eksternal toolchain (clang, create-fself, create-gp4, PkgTool) lewat subprocess dengan error message yang jelas
- Output rapi di ./build/ atau ./out/

## 4. Utilitas Tambahan
orbis validate        # validasi orbis.toml, title_id, struktur sce_sys, format cheat/patch
orbis send <file> --ip <ip> --port <port>   # kirim payload/file ke konsol milik sendiri via jaringan lokal (opsional, fase akhir)
orbis completions <shell>
orbis self-update

# STRUKTUR PROJECT
orbis-cli/
  Cargo.toml
  src/
    main.rs
    cli.rs            # definisi clap
    commands/         # toolchain.rs, new.rs, build.rs, sfo.rs, doctor.rs, env.rs, ...
    registry/         # parser manifest, resolver versi
    download/         # http, checksum, extract
    sfo/              # parser & writer SFO
    templates/        # file template (embedded)
    config.rs         # global config + orbis.toml
    platform.rs       # deteksi OS/arch/path
    error.rs
  registry/registry.toml
  tests/
  docs/
  .github/workflows/ci.yml, release.yml
  README.md, LICENSE (MIT atau Apache-2.0), CONTRIBUTING.md

# KUALITAS
- Error message ramah dan actionable, ada flag --verbose dan --quiet
- Unit test untuk parser SFO, resolver registry, checksum, dan config; integration test untuk new/build dengan mock toolchain
- cargo fmt dan cargo clippy bersih, tanpa unwrap() di jalur produksi
- Dokumentasi README lengkap: instalasi, quickstart, daftar command, cara menambah toolchain/template baru ke registry, disclaimer legal

# MILESTONE (kerjakan berurutan, berhenti dan laporkan di akhir tiap milestone)
M1: Skeleton project, clap, config, platform detection, `doctor`
M2: Registry + download/verify/extract + `toolchain install/list/remove/use` untuk OpenOrbis
M3: Tambah ps5-payload-sdk dan GoldHEN SDK, `env`
M4: Sistem template + `new` (semua template)
M5: Generator SFO + `build elf/eboot/pkg`
M6: `validate`, completions, self-update, CI/release, dokumentasi
M7 (opsional): `send`, plugin system untuk registry pihak ketiga

# CARA KERJA
1. Mulai dengan rencana singkat arsitektur, lalu tanya jika ada hal krusial yang ambigu.
2. Riset dulu struktur rilis dan dokumentasi resmi tiap toolchain sebelum menulis kode downloader.
3. Setelah tiap milestone, jalankan build dan test, lalu ringkas apa yang selesai dan apa yang berikutnya.
4. Tandai dengan jelas bagian yang belum bisa diverifikasi (misalnya URL atau format yang belum dicek) di TODO, jangan berasumsi.
