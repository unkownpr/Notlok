<div align="center">

<img src="public/icon.png" width="96" alt="Notlok simgesi" />

# Notlok

**Sesli notlar, kendi bilgisayarınızda yazıya dökülür.**

Toplantıyı ya da dersi kaydedin, yazıyı kayıt sürerken okuyun,<br />
seçtiğiniz AI modeliyle özete çevirin.

[![Build](https://github.com/unkownpr/Notlok/actions/workflows/build.yml/badge.svg)](https://github.com/unkownpr/Notlok/actions/workflows/build.yml)
[![Sürüm](https://img.shields.io/github/v/release/unkownpr/Notlok?label=s%C3%BCr%C3%BCm)](https://github.com/unkownpr/Notlok/releases/latest)
[![Lisans: MIT](https://img.shields.io/badge/lisans-MIT-blue.svg)](LICENSE)
![Platformlar](https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey)

[English](README.md) · **Türkçe**

</div>

<p align="center">
  <img src="docs/record-tr.jpg" width="49%" alt="Canlı yazıyla kayıt ekranı" />
  <img src="docs/history-tr.jpg" width="49%" alt="AI raporuyla kaydedilmiş bir kayıt" />
</p>

## Neden Notlok

- **Sesiniz sizde kalır.** Konuşmayı bilgisayarınızdaki [Whisper](https://github.com/ggerganov/whisper.cpp) tanır. Hesap yok, bulut yok, yükleme yok.
- **Görüşmenin iki tarafı da.** Mikrofon ve sistem sesi birlikte, sırasıyla kaydedilir.
- **Konuşurken yazı.** Yazı kayıt sürerken yaklaşık 20 saniyede bir uzar.
- **Rapor sizin seçtiğiniz yerden.** Özet, OpenAI uyumlu herhangi bir sunucudan gelir: OpenRouter, Google Gemini ya da bilgisayarınızdan hiç çıkmayan yerel Ollama ve LM Studio.
- **Hiçbir şey kaybolmaz.** Kayıt, yazıya dökülen her bölümden sonra diske yazılır.
- **Ücretsiz ve açık kaynak.** MIT lisanslı. Türkçe ve İngilizce arayüz, açık ve koyu tema.

## Kurulum

Kurulum dosyasını [son sürüm sayfasından](https://github.com/unkownpr/Notlok/releases/latest) indirin.

| Sistem | Dosya |
| --- | --- |
| macOS 13 ve üzeri, Apple Silicon | `.dmg` |
| Windows 10 / 11, 64 bit | `.msi` ya da `.exe` |

macOS paketi Apple noter onayından geçmemiştir. macOS "uygulama hasarlı" derse şu komutu bir kez çalıştırın:

```sh
xattr -cr /Applications/Notlok.app
```

## Nasıl çalışır

1. **Model seçin.** Notlok ilk açılışta bir konuşma tanıma modeli indirmeyi önerir.
2. **Kayda basın.** Yazı siz konuşurken belirir. macOS'ta sistem sesi için Ekran Kaydı izni gerekir.
3. **Rapor oluşturun** (isteğe bağlı). Ayarlar'da bir sunucu ve model seçin, sonra herhangi bir kayıtta *Rapor oluştur*'a basın.

## Modeller

| Model | İndirme | |
| --- | --- | --- |
| Tiny | 77 MB | Yavaş bilgisayarda hızlı bir deneme için. |
| Base | 147 MB | |
| Small | 487 MB | |
| Large v3 Turbo (sıkıştırılmış) | 574 MB | **Önerilen.** Turbo modelin üçte bir boyutundaki hâli. |
| Medium | 1,5 GB | |
| Large v3 Turbo | 1,6 GB | |
| Large v3 | 3,1 GB | En doğru ve en yavaş model. |

Modeller [Hugging Face'teki ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp) deposundan iner ve uygulamanın veri klasöründe tutulur.

## AI raporu

| Sunucu | Adres | API anahtarı |
| --- | --- | --- |
| OpenRouter | `https://openrouter.ai/api/v1` | gerekli |
| Google Gemini | `https://generativelanguage.googleapis.com/v1beta/openai` | gerekli |
| Ollama (yerel) | `http://localhost:11434/v1` | gerekmez |
| LM Studio (yerel) | `http://localhost:1234/v1` | gerekmez |

OpenAI chat completions arayüzünü konuşan başka bir sunucunun adresi de elle yazılabilir.

## Gizlilik

| | Nereye gider |
| --- | --- |
| Ses | Hiçbir yere. Bellekte yazıya dökülür, diske yazılmaz. |
| Yazılar ve raporlar | Bilgisayarınızda, uygulamanın veri klasöründeki bir dosyaya. |
| API anahtarları | Sistem anahtarlığına (macOS Anahtar Zinciri, Windows Kimlik Bilgileri Yöneticisi). |
| Rapor istediğiniz yazı | Seçtiğiniz sunucuya, https üzerinden. Düz `http` yalnız aynı bilgisayardaki sunucu için kabul edilir. |

Bunların dışında Notlok seçtiğiniz modelleri Hugging Face'ten indirir, ayarladığınız AI sunucusundan model listesini ister ve GitHub'a yeni sürüm olup olmadığını sorar.

## Geliştirme

Node.js 22 ve kararlı Rust gerekir. macOS'ta ayrıca Xcode komut satırı araçları; Windows'ta MSVC derleme araçları, CMake ve LLVM.

```sh
npm ci
npm run tauri dev      # uygulamayı çalıştır
npm run tauri build    # kurulum dosyasını üret
```

### Denetimler

```sh
make qa                 # her şey Docker içinde, makinenize bir şey kurulmaz
make qa RUST= NODE=     # aynısı, yerel Rust ve Node ile
```

`make qa` biçimlendiricileri, Clippy'yi, tür denetimini, Biome'u ve tüm testleri koşar, sonra arayüzü derler. `make olc` bunun testsiz, hızlı yarısıdır.

### Dizin yapısı

```
src/                  arayüz (React + TypeScript)
tests/                arayüz testleri (Vitest)
src-tauri/core/       donanımsız mantık: ses karıştırma, geçmiş, AI istekleri, model listesi
src-tauri/core/tests/ bu mantığın testleri
src-tauri/src/        Tauri uygulaması: komutlar, ses yakalama, macOS köprüsü
src-tauri/swift/      macOS'ta sistem sesi yakalama (ScreenCaptureKit)
```

`core` paketi ses aygıtına da Tauri'ye de bağlı değildir; testleri her yerde koşar. Onu saran uygulama paketi yalnız doğru ses altyapısı olan sistemde derlenir; GitHub Actions her pull request'te macOS ve Windows'ta derler.

### Sürüm çıkarma

```sh
./prepare-release.sh 3.0.1
git push origin main --tags
```

GitHub Actions kurulum dosyalarını üretir ve taslak bir sürüme ekler. Apple geliştirici hesabınız varsa `notarize.sh` macOS `.dmg` dosyasını noter onayından geçirir.

## Katkı

Hata kayıtları ve pull request'ler memnuniyetle karşılanır. Açmadan önce `make qa` çalıştırın.

## Lisans

[MIT](LICENSE)
