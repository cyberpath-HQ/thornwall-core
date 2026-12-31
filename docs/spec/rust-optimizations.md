# Guida alle ottimizzazioni Rust Nightly (prestazioni, dimensione, potenza e sicurezza)

Questa guida raccoglie i flag di `rustc` e `cargo` disponibili su **Rust nightly 1.103.x** (pin locale attuale: `1.103.0-nightly (528ecff3e 2026-12-30)`), con focus su compromessi,
incompatibilità note e configurazione mirata per sistema operativo, architettura (32/64 bit) e numero di core.

## Link ufficiali sempre aggiornati (canale `nightly`)

- **Flag `-Z` del compilatore (`rustc`)**:
  [The Rust Unstable Book - Compiler Flags](https://rust-lang.org "rust unstable book compiler flags nightly")
- **Feature instabili di Cargo (`build-std`, `profile-rustflags`, ecc.)**:
  [The Cargo Book - Unstable Features](https://rust-lang.org "cargo book unstable features nightly")
- **Ispezione locale esatta della toolchain installata**:
  ```bash
  rustc +nightly -Z help
  cargo +nightly -Z help
  rustc --print target-cpus
  rustc --print target-features
  ```

---

## Tabella riepilogativa: obiettivo, compatibilità e consigli

Legenda colonna **Ottimizzato per**:

- **Prestazioni**: velocità di esecuzione (o tempo di compilazione dove indicato come _build_).
- **Dimensione**: riduzione byte del binario finale (spesso riduce anche cache miss e consumi RAM/CPU).
- **Potenza**: riduzione dell'energia assorbita (meno cicli CPU per completare il lavoro o minor traffico memoria).
- **Sicurezza**: hardening contro exploit control-flow o rilevamento bug in test.

| Flag / Opzione                                        | Ottimizzato per                                                           | Sistema / Architettura                                | Limiti e incompatibilità                                                                                                                                          | Consigliato per                                                        |
| :---------------------------------------------------- | :------------------------------------------------------------------------ | :---------------------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------- | :--------------------------------------------------------------------- |
| `incremental = true` / `false`                        | Prestazioni (_build_ con `true`) / Prestazioni e Dimensione (con `false`) | Tutti                                                 | `true` occupa spazio su disco in `target/` e può ridurre leggermente la qualità delle ottimizzazioni inter-funzione; `false` rallenta le ricompilazioni parziali  | `true` in `[profile.dev]`, `false` in `[profile.release]`              |
| `debug = "none"`                                      | Dimensione                                                                | Tutti                                                 | Rimuove i simboli di debug DWARF/PDB rendendo illeggibili stack trace dettagliate e profiler senza debuginfo separati                                             | Build di release e container minimali                                  |
| `strip = "symbols"`                                   | Dimensione                                                                | Tutti                                                 | Elimina la tabella dei simboli dal binario finale (impedisce la risoluzione dei nomi funzione nei crash report non simbolizzati)                                  | Binari distribuiti e immagini container                                |
| `overflow-checks = false`                             | Prestazioni, Dimensione                                                   | Tutti                                                 | In caso di integer overflow aritmetico esegue wrapping silenzioso invece di panic (può aprire bug logici o di sicurezza su input non fidati)                      | Release ad alte prestazioni dopo aver validato gli input               |
| `debug-assertions = false`                            | Prestazioni, Dimensione                                                   | Tutti                                                 | Disattiva tutte le macro `debug_assert!*` e i controlli interni di debug della standard library                                                                   | Build di produzione                                                    |
| `rpath = false`                                       | Sicurezza, Dimensione                                                     | Unix / Linux / macOS                                  | Non incorpora percorsi di ricerca per librerie dinamiche (`RPATH`/`RUNPATH`), evitando caricamenti accidentali o malevoli da directory relative                   | Tutti i binari di produzione                                           |
| `trim-paths = "all"`                                  | Sicurezza (privacy), build riproducibili                                  | Tutti (richiede feature instabile Cargo `trim-paths`) | Rimuove i percorsi assoluti locali dai file generati e dai messaggi di panic, rendendo meno immediato risalire al path sorgente                                   | Release distribuite e CI riproducibili                                 |
| `-C embed-bitcode=yes`                                | Prestazioni (compatibilità LTO)                                           | Tutti                                                 | Aumenta la dimensione dei file intermedi `.rlib` e il tempo di compilazione; con `lto = "fat"` è già gestito automaticamente da Cargo                             | Librerie `.rlib` distribuite per essere linkate con LTO                |
| `-C link-args=-Wl,-O1`                                | Prestazioni (_link_), Dimensione                                          | Linux / BSD (linker ELF GNU `ld` / `lld`)             | Flag specifico per linker ELF; **incompatibile** con linker macOS (`ld64`) e Windows MSVC (`link.exe`)                                                            | Build ELF di produzione                                                |
| `-Z threads=8` (o `0` per auto)                       | Prestazioni (_build_)                                                     | Host multi-core (tutti)                               | Parallelizza solo il front-end di `rustc` senza cambiare il binario finale; su nightly può occasionalmente esporre ICE                                            | Sviluppo locale e CI su macchine multi-core                            |
| `opt-level = 3`                                       | Prestazioni, Potenza (race-to-idle)                                       | Tutti                                                 | Aumenta dimensione del codice e pressione su I-cache; incompatibile nello stesso profilo con `"s"` / `"z"`                                                        | Servizi backend, CLI compute-bound, giochi, elaborazione dati          |
| `opt-level = "s"` / `"z"`                             | Dimensione                                                                | Tutti                                                 | `"z"` disabilita loop vectorization aggressiva e può rallentare hot loop                                                                                          | Embedded, WASM, container minimali, CLI distribuite                    |
| `lto = "fat"`                                         | Prestazioni, Dimensione                                                   | Tutti                                                 | Link molto lento e alto uso di RAM; su alcuni target richiede linker compatibile con LLVM bitcode                                                                 | Release finali e benchmark                                             |
| `codegen-units = 1`                                   | Prestazioni, Dimensione                                                   | Tutti                                                 | Annulla il parallelismo del backend LLVM in codegen; allunga molto la build                                                                                       | Release di produzione (non in `dev`)                                   |
| `panic = "abort"`                                     | Dimensione, Prestazioni                                                   | Tutti                                                 | Impossibile usare `std::panic::catch_unwind`; i distruttori (`Drop`) non girano in caso di panic                                                                  | Binari CLI, microservizi stateless, embedded, WASM                     |
| `panic = "unwind"`                                    | Affidabilità / isolamento thread                                          | Tutti                                                 | Mantiene tabelle di unwinding (binario più grande)                                                                                                                | Server che isolano panic per singolo task/thread                       |
| `-C target-cpu=native`                                | Prestazioni, Potenza                                                      | Host locale (tutti)                                   | Il binario **crasha con `SIGILL`** su CPU più vecchie prive delle stesse istruzioni                                                                               | Build compilate sulla stessa macchina che le esegue                    |
| `-C target-cpu=x86-64-v3`                             | Prestazioni, Potenza                                                      | x86-64 (64-bit)                                       | Richiede CPU con AVX2/FMA/BMI2 (circa Intel Haswell / AMD Excavator o successive)                                                                                 | Binari Linux/Windows x86-64 moderni distribuiti a terzi                |
| `-C target-cpu=x86-64-v4`                             | Prestazioni                                                               | x86-64 (64-bit)                                       | Richiede AVX-512; fallisce con `SIGILL` su CPU consumer senza AVX-512                                                                                             | Cluster HPC / server dedicati con AVX-512 verificato                   |
| `-C target-feature=+sse2`                             | Prestazioni, stabilità FP                                                 | x86 32-bit (`i686`)                                   | Richiede CPU x86 con SSE2 (praticamente tutte dal Pentium 4 in poi)                                                                                               | Qualsiasi target 32-bit x86 ancora attivo                              |
| `-C target-cpu=apple-m1` / `neoverse-n1`              | Prestazioni, Potenza                                                      | AArch64 (64-bit)                                      | Specifico per quella microarchitettura ARM64                                                                                                                      | macOS Apple Silicon (`apple-m1` o `native`), cloud ARM (`neoverse-n1`) |
| `-C target-cpu=cortex-m4`                             | Prestazioni, Dimensione                                                   | ARM 32-bit embedded                                   | Richiede il core esatto; su core senza FPU usare soft-float                                                                                                       | Firmware microcontrollori ARM 32-bit                                   |
| `-Z build-std=std,panic_abort`                        | Prestazioni, Dimensione                                                   | Tutti (richiede `rust-src`)                           | Allunga la prima build; richiede nightly; `panic_abort` va abbinato a `panic = "abort"`                                                                           | Massima ottimizzazione di `std`/`core` o binari ultra-compatti         |
| `-Z build-std-features=optimize_for_size`             | Dimensione                                                                | Tutti (con `-Z build-std`)                            | Riduce la velocità di alcune routine della standard library                                                                                                       | Embedded, WASM, appliance con flash/RAM limitate                       |
| `-Z location-detail=none`                             | Dimensione                                                                | Tutti                                                 | Rimuove file, riga e colonna da `panic!()` e `#[track_caller]`, complicando i log di errore                                                                       | Binari minimali e firmware con telemetria ridotta                      |
| `-Z fmt-debug=none`                                   | Dimensione                                                                | Tutti                                                 | Trasforma `#[derive(Debug)]` e `{:?}` in no-op; può rompere test o librerie che leggono l'output `Debug`                                                          | Solo build finali embedded/WASM testate a fondo                        |
| `-C profile-generate` / `-C profile-use`              | Prestazioni, Potenza                                                      | Tutti                                                 | Richiede doppia compilazione + workload rappresentativo; se il traffico reale cambia molto, può peggiorare branch prediction                                      | Servizi ad alto traffico, parser, database, compilatori                |
| `-Z codegen-backend=cranelift`                        | Prestazioni (_build_)                                                     | Principalmente x86-64 e AArch64                       | Codice generato meno veloce di LLVM; non supporta tutte le feature LLVM (es. alcuni sanitizer/LTO)                                                                | Solo `[profile.dev]` per iterare rapidamente                           |
| `-Z sanitizer=cfi`                                    | Sicurezza                                                                 | Linux x86-64 / AArch64 (LLVM)                         | Richiede LTO attivo (`lto = "fat"` o `"thin"`), `codegen-units = 1` e `-Z build-std` per copertura completa; incompatibile con altri sanitizer nello stesso build | Binari esposti a input non fidati (parser, daemon di rete)             |
| `-Z sanitizer=address` / `thread` / `memory` / `leak` | Sicurezza (debug/test)                                                    | Linux / macOS (supporto variabile per sanitizer)      | Forte overhead di CPU e RAM; mutualmente esclusivi tra loro (es. ASan e TSan non si combinano)                                                                    | Solo test, CI e fuzzing , **mai in produzione**                        |
| `-Z cf-protection=full`                               | Sicurezza                                                                 | x86-64 (Linux / Windows supportati)                   | Richiede CPU con Intel CET e supporto OS/loader; tutte le librerie linkate devono essere compatibili per lo shadow stack                                          | Hardening di binari x86-64 esposti in rete                             |
| `-Z branch-protection=bti,pac-ret`                    | Sicurezza                                                                 | AArch64 (64-bit)                                      | Richiede supporto OS/linker; su CPU ARMv8.0 senza BTI/PAC le istruzioni sono nello spazio HINT (no-op)                                                            | Hardening di binari Linux ARM64                                        |
| `-C control-flow-guard=yes`                           | Sicurezza                                                                 | Windows (MSVC)                                        | Specifico per toolchain MSVC; piccolo overhead sulle chiamate indirette                                                                                           | Eseguibili e DLL Windows di produzione                                 |
| `-C link-arg=-Wl,-z,relro,-z,now`                     | Sicurezza                                                                 | Linux ELF (`glibc` / `musl`)                          | Leggero aumento del tempo di avvio (risolve tutti i simboli subito); **incompatibile** con linker macOS (`ld64`) e MSVC (`link.exe`)                              | Daemon e CLI Linux di produzione                                       |
| `-C link-arg=-Wl,--gc-sections`                       | Dimensione                                                                | Linux / ELF                                           | Flag GNU/LLD; **incompatibile** con linker macOS (`ld64`) e MSVC                                                                                                  | Riduzione sezioni morte su Linux/embedded                              |
| `-C link-arg=-Wl,-dead_strip`                         | Dimensione                                                                | macOS (Darwin / `ld64`)                               | Specifico per Apple `ld64`; **incompatibile** con GNU `ld` e MSVC                                                                                                 | Riduzione codice morto su macOS                                        |
| `-C target-feature=+crt-static`                       | Portabilità / deploy                                                      | Linux `musl` (e MSVC `/MT`)                           | Su `glibc` il linking statico completo può dare problemi con NSS/DNS (`getaddrinfo`) e `dlopen`                                                                   | Container `scratch`/`distroless` basati su `x86_64-unknown-linux-musl` |

---

## Incompatibilità critiche da evitare

1. Flag del linker mischiati tra sistemi operativi: -Wl,-O1, -Wl,--gc-sections e -Wl,-z,relro,-z,now funzionano su
   linker ELF (Linux/BSD), ma fanno fallire il link su macOS (ld64) e su Windows MSVC (link.exe). Vanno sempre isolati
   per target.
2. -Z build-std=std,panic_abort con panic = "unwind": se ricompili std con panic_abort, il profilo deve impostare panic
   = "abort".
3. Sanitizer combinati insieme: non attivare -Z sanitizer=address, thread, memory e cfi nella stessa invocazione; usa
   profili o job CI separati.
4. CFI senza LTO: -Z sanitizer=cfi richiede LTO attivo (lto = "fat" o "thin") e codegen-units = 1; inoltre va evitato
   insieme a backend alternativi come Cranelift.
5. Ottimizzazione dimensione estrema vs velocità: opt-level = "z" e -Z build-std-features=optimize_for_size privilegiano
   i byte rispetto ai cicli CPU; su carichi compute-bound possono aumentare il tempo attivo della CPU e quindi anche
   l'energia totale consumata per singola operazione.

## Come applicare direttive mirate a un solo sistema o architettura

Cargo supporta blocchi [target.'cfg(...)'] dentro .cargo/config.toml usando la stessa sintassi cfg(...) di Rust
(target_os, target_arch, target_env, target_pointer_width). In questo modo ogni flag viene passato solo quando compili
per quel sistema operativo, architettura o ambiente C.

### Esempio completo: Cargo.toml

```toml
cargo-features = ["trim-paths"]

[profile.dev]
incremental = true

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
incremental = false
debug = "none"
strip = "symbols"
panic = "unwind"         # Passa a "abort" se non usi catch_unwind o con build-std=std,panic_abort
overflow-checks = false
debug-assertions = false
rpath = false
trim-paths = "all"
```

### Esempio completo: .cargo/config.toml (separato per OS, bit e architettura)

```toml
# Flag comuni a tutti i target (solo opzioni portabili di rustc)
[build]
rustflags = [
    "-C", "embed-bitcode=yes",
    "-Z", "threads=8",
]

# Linux x86-64 (glibc): prestazioni portabili v3 + hardening ELF + CET
[target.'cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))']
rustflags = [
    "-C", "embed-bitcode=yes",
    "-C", "target-cpu=x86-64-v3",
    "-C", "link-args=-Wl,-O1",
    "-C", "link-arg=-Wl,--gc-sections",
    "-C", "link-arg=-Wl,-z,relro,-z,now",
    "-Z", "cf-protection=full",
    "-Z", "threads=8",
]

# Linux x86-64 (musl): binario statico compatto per container minimali
[target.'cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "musl"))']
rustflags = [
    "-C", "embed-bitcode=yes",
    "-C", "target-cpu=x86-64-v3",
    "-C", "target-feature=+crt-static",
    "-C", "link-args=-Wl,-O1",
    "-C", "link-arg=-Wl,--gc-sections",
    "-C", "link-arg=-Wl,-z,relro,-z,now",
    "-Z", "threads=8",
]

# Linux ARM64 (AArch64, 64-bit)
[target.'cfg(all(target_os = "linux", target_arch = "aarch64"))']
rustflags = [
    "-C", "embed-bitcode=yes",
    "-C", "link-args=-Wl,-O1",
    "-C", "link-arg=-Wl,--gc-sections",
    "-C", "link-arg=-Wl,-z,relro,-z,now",
    "-Z", "branch-protection=bti,pac-ret",
    "-Z", "threads=8",
]

# macOS Apple Silicon (AArch64, 64-bit)
[target.'cfg(all(target_os = "macos", target_arch = "aarch64"))']
rustflags = [
    "-C", "embed-bitcode=yes",
    "-C", "target-cpu=apple-m1",
    "-C", "link-arg=-Wl,-dead_strip",
    "-Z", "threads=8",
]

# Windows x86-64 (toolchain MSVC)
[target.'cfg(all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"))']
rustflags = [
    "-C", "embed-bitcode=yes",
    "-C", "target-cpu=x86-64-v3",
    "-C", "control-flow-guard=yes",
    "-Z", "threads=8",
]

# Qualsiasi target x86 a 32-bit
[target.'cfg(all(target_arch = "x86", target_pointer_width = "32"))']
rustflags = [
    "-C", "embed-bitcode=yes",
    "-C", "target-feature=+sse2",
    "-Z", "threads=8",
]
```

> Attenzione al comportamento di Cargo con rustflags: quando un blocco [target.'cfg(...)'] definisce rustflags, Cargo
> sostituisce [build].rustflags invece di concatenarli, motivo per cui i flag comuni sono ripetuti in ciascun blocco.

## Comando di build nightly con build-std (opzionale)

```bash
rustup component add rust-src --toolchain nightly
```

## Profilo orientato alle prestazioni massime (richiede panic = "abort")

```bash
cargo +nightly build --release -Z build-std=std,panic_abort
```

## Profilo orientato alla dimensione minima (richiede panic = "abort")

```bash
cargo +nightly build --release \
  -Z build-std=std,panic_abort \
  -Z build-std-features=optimize_for_size
```
