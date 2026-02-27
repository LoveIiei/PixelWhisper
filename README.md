# Pixel Whisper

A desktop steganography app that hides encrypted messages inside ordinary images. Built with Rust and a native Slint UI.

Messages are encrypted with a password before being embedded, so even if the hidden data is discovered, it remains unreadable without the correct key.

## Features

- **LSB steganography** — encodes data into the least-significant bits of RGB channels, producing visually identical output images
- **End-to-end encryption** — messages are encrypted with ChaCha20-Poly1305 (authenticated encryption) before embedding
- **Argon2id key derivation** — passwords are stretched into 256-bit keys using Argon2id with a random per-message salt
- **PNG and JPEG input** — accepts common image formats; always saves output as lossless PNG
- **Native file dialogs** — system-native open/save dialogs via `rfd`
- **Image preview** — loaded image is displayed as a thumbnail in the UI

## How It Works

### Encoding

1. Load a PNG or JPEG image
2. Enter a secret message and a password
3. The app derives a 256-bit key from the password using **Argon2id** (with a random 16-byte salt)
4. The message is encrypted with **ChaCha20-Poly1305** (random 12-byte nonce); the output includes a 16-byte authentication tag
5. The payload is packed into a binary envelope and written into the image's RGB LSBs — one bit per channel, three bits per pixel
6. The result is saved as a lossless **PNG**

### Decoding

1. Load the encoded PNG
2. Enter the password
3. The app extracts the LSB data, reads the embedded salt and nonce, re-derives the key, and decrypts
4. On success the plaintext is displayed; an incorrect password produces an authentication error

### Payload Layout

```
┌──────────────────────────────────────────────────────────────┐
│  4 bytes     │  16 bytes   │  12 bytes  │  N bytes           │
│  length (BE) │  Argon2 salt│  nonce     │  ciphertext + tag  │
└──────────────────────────────────────────────────────────────┘
```

### Capacity

Each pixel holds 3 bits (one per RGB channel). A W×H image can store:

```
floor(W × H × 3 / 8) bytes total
```

Subtracting the fixed 32-byte header (4 + 16 + 12) and the 16-byte Poly1305 tag leaves the maximum message size. A 1920×1080 image fits roughly **777 KB** of plaintext.

## Security Notes

- **Encryption is mandatory.** There is no "plaintext embed" mode; every message is encrypted before touching the image.
- **Authentication.** ChaCha20-Poly1305 is an AEAD cipher. Any tampering with the embedded bytes will cause decryption to fail with a clear error rather than silently producing garbage.
- **Argon2id** provides resistance against GPU and side-channel attacks on the password.
- **Random salt + nonce per message.** Encoding the same message twice with the same password produces a different ciphertext and a different carrier image each time.
- **Output must stay PNG.** Re-saving the carrier image as JPEG will destroy the LSB data. Share only PNG files.

## Prerequisites

- Rust toolchain (1.75 or later) — install via [rustup](https://rustup.rs)
- A C compiler (required by some transitive dependencies)
- On Linux: development headers for a display server (X11 or Wayland) and FontConfig

  ```bash
  # Debian / Ubuntu
  sudo apt install libfontconfig-dev libxkbcommon-dev

  # Arch / CachyOS
  sudo pacman -S fontconfig libxkbcommon
  ```

## Build & Run

```bash
git clone <repository-url>
cd pixel-whisper
cargo run --release
```

A debug build (without `--release`) will work but Argon2id key derivation will be noticeably slower.

## Project Structure

```
pixel-whisper/
├── Cargo.toml          # Manifest and dependencies
├── build.rs            # Slint UI compilation
└── src/
    ├── main.rs         # App entry point; wires UI callbacks to backend
    ├── crypto.rs       # Argon2id + ChaCha20-Poly1305 encrypt/decrypt
    ├── stego.rs        # LSB embed and extract
    └── ui/
        └── app.slint   # Slint UI layout and styling
```

## Dependencies

| Crate | Version | Purpose |
|---|---|---|
| `slint` | 1.9 | Native desktop UI framework |
| `image` | 0.25 | Image loading and saving (PNG, JPEG) |
| `chacha20poly1305` | 0.10 | AEAD encryption |
| `argon2` | 0.5 | Password-based key derivation |
| `rand` | 0.8 | Cryptographic random number generation |
| `rfd` | 0.15 | Native file dialogs |

## License

MIT
