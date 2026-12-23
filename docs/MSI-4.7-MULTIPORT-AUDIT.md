# VODKA LOW SPECS — Auditoría Multiport MSI 4.7 (`0.9.2 RC2`)

Esta auditoría compara **6 repositorios donantes GPL-3.0**, **upstream VODKA `v0.9.2`** (publicado en GTA Hub el `2026-12-23T19:35:42Z`) y referencias públicas (**Darner**, **LarpCity**, **PengVIn**) frente a nuestra base real **`0.9.2 RC1` / MSI 4.6 Phase 1** (`bf13b40`).

> [!IMPORTANT]
> Ningún cambio de código en `0.9.2 RC2` modifica `shaders/` ni `crates/larp-shader/`. La compatibilidad con la caché de **25.904 programas NVIDIA** se conserva al **100 %** (`git diff main -- shaders crates/larp-shader` vacío).

## Hardware objetivo

- **Equipo principal:** MSI Thin 15 B13UC · Intel Core i5-13420H (**4 P-Cores + 4 E-Cores, 12 hilos**, AVX2 + BMI2, **sin AVX-512**) · NVIDIA GeForce RTX 3050 Laptop (**4 GB VRAM**, Ampere) · **16 GB RAM** · Windows 11 x64.
- **Resolución/perfil objetivo:** `1280×720` · DLSS Calidad L-INT8 · Texturas y GI Medio · Frame Generation 2× opcional.
- **Equipos adicionales considerados:** RTX 3050 Ti 4 GB, RTX 3050/3060/4050 6 GB, 16/24/32 GB RAM.

## Inventario exacto de repositorios donantes analizados

| Donante | URL / Origen | Commit / Tag fijado | Fecha | Licencia | Estado |
| --- | --- | --- | --- | --- | --- |
| **JAXE** | `https://github.com/JaxeMaster/Jaxe` | `1c0bebbc` (PR #577 merge `9f9a88e7`) | 2026-12-23 | GPL-3.0 | Auditado localmente |
| **CLANCY** | `https://github.com/ka1qux/clancy-larp` | `9d0e0739` (`v2.0.1`, delta `v2.0.0...v2.0.1`) | 2026-12-23 | GPL-3.0 | Auditado localmente |
| **DARU** | `https://github.com/devadobe11-pixel/daru-launcher` | `aa05e79b` (`v1.1.1`, delta `v1.0.1...v1.1.1`) | 2026-12-23 | GPL-3.0 | Auditado localmente |
| **LARP-MB** | `https://github.com/larp-more-better/larp-more-better` | `82a3657a` (`v0.8.1`, engine `ec5b73a`) | 2026-12-21 | GPL-3.0 | Auditado localmente |
| **TEQUILA** | `https://github.com/recompdev/tequila` | `d2f9bf17` (`v0.5.2`, base `109f766`) | 2026-12-21 | GPL-3.0 | Auditado vs `MSI-TEQUILA-AUDIT.md` |
| **LEILA** | `https://github.com/tshadofr/Leila` | `8c58ecf9` (`v2.2`) | 2026-12-23 | GPL-3.0 | Auditado localmente |
| **VODKA upstream** | `https://git.gtahub.st/skuza/vodka` | `d2d8f2d2` (`v0.9.2`) | 2026-12-23 | GPL-3.0 | Auditado vía API pública (GitHub `skuza-oss/vodka` en HTTP 451 DMCA) |
| **Darner / LarpCity / PengVIn** | Referencias públicas | Ver sección dedicada | 2026-12 | — | Solo investigación; sin importar backend Vulkan |

---

## Matriz comparativa por optimización

Clasificación: **Ya existe** · **Parcial** · **Nueva (Integrada)** · **Nueva (Diferida)** · **Incompatible** · **Regresión** · **Específica de GPU**.

### 1. JAXE (`9f9a88e7` PR #577 + post-#577 hasta `1c0bebbc`)

| Mecanismo / Flag | Ubicación donante | Equivalente VODKA | Clasificación | GPU / CPU | Decisión RC2 |
| --- | --- | --- | --- | --- | --- |
| `JAXE_BARRIER_BATCHES` (`join_texture`) | `barriers.rs:228-274`, `host.rs:21748` | `host.rs:25770` (`queue_barriers`) | Parcial → **Integrada** | Cross-vendor / Ampere OK | **Portado** (`MSI_47_BARRIER_JOIN`, commit `0e847b8`) |
| `JAXE_BATCH_ALIASES` (`protect_aliases`) | `watch.rs:930-982` | `watch.rs:2403` (`set_blocks` ya existía en L2631) | Parcial → **Integrada** | Windows 11 / Ampere OK | **Portado** (`MSI_47_BATCH_ALIASES`, commit `0e847b8`) |
| `JAXE_RECLAIM_TEXTURES` (`reclaim_frame`) | `resource.rs:828-885,3731` | `resource.rs:3553` (`LARP_PLACED_UNMAP_EVICT`) | Parcial | Ampere OK | Diferido (requiere pin `borrowed: AtomicBool` en rutas legacy) |
| `JAXE_TEXTURE_QUEUE` (`stream_copy.rs`) | `host/stream_copy.rs:1-326` | `host.rs:438` (`copy_queue`), `vendor.rs:184-189` | **Riesgo de regresión en NVIDIA nativa** | **Radeon / cola HW separada** | **NO portado**: en NVIDIA nativa Ampere ambas colas API comparten 1 cola hardware (`vendor.rs:184`) |
| `JAXE_DEFER_PRESENT` (`frame_schedule.rs`) | `host/frame_schedule.rs:1-282` | `host.rs:23226` (Reflex + XeFG inline) | **Incompatible / Regresión** | Conflicto Reflex/XeFG | **NO portado** |
| `JAXE_BC7_PACKED` / AVX-512 `wide()` | `bcpack/avx2.rs:21-164,210` | `fast-bcpack = "=0.2.0"` + `lanes_avx2` | `wide()` **Incompatible** (sin AVX-512); AVX2 **Ya existe** | i5-13420H sin AVX-512 | **NO portado** (riesgo de invalidar `bcpack::IDENTITY`) |
| `JAXE_DESCRIPTOR_RANGES` | `descriptor/host.rs:4366-4533` | `DynamicSlots::take_batch` + bitsets lock-free | Parcial | Ampere OK | Diferido (perfilar contención real primero) |
| `JAXE_WC_AVX2` | `safecopy.rs:394-562` | `safecopy.rs:134` (`larp_read_in_place_avx2`) | Nueva | AVX2 OK | Diferido (`LARP_HEAP_DIRECT` está OFF por defecto) |
| `JAXE_STORAGE_LANES` | `dstorage.rs` | `dstorage.rs:472,1896` | **Ya existe** | Cross-vendor | Sin cambios |
| PR #582 (`898418e`) / PR #607 (`1c0bebbc`) | `6d7fe774...hlsl`, `quad_edges.rs` | — | **Específica de AMD** | Navi 44/48 / RX 6000 | **Descartado** |

### 2. CLANCY `v2.0.1` (`v2.0.0...v2.0.1`, HEAD `9d0e0739`)

| Mecanismo / Flag | Ubicación donante | Equivalente VODKA | Clasificación | Decisión RC2 |
| --- | --- | --- | --- | --- |
| `CLANCY_TEXTURE_HELPERS` | `mips.rs:662-857` | `mips.rs:1643-1700` (`burst_workers`) | Parcial → **Integrada** | **Portado** (`MSI_47_HYBRID_HELPERS`, `LARP_TEXTURE_HELPERS`): en 12T (4P+4E) baja de 3 → 1 helper (commit `92a8242`) |
| `CLANCY_SMALL_CARD_PIPELINES` | `created.rs:950-1008` (`534af715`) | `created.rs:65` (sin truncar cola) | **Regresión revertida en v2.0.1** | **NO portado**: truncar los PSO dibujados más antiguos causó congelamientos de 0,3–80 s |
| `CLANCY_RELEASE_SHADER_CODE` | `pipeline.rs:162-480`, `make.rs:2866` | `pipeline.rs:161-212` (`LARP_SHED_DXIL`) | **Ya existe (VODKA más seguro)** | Sin cambios (reemplazar `shed_slot` debilitaría la verificación exacta); slice 64 MiB diferido |
| `CLANCY_MEM_RECOVER` (`idle`/`inuse`) | `memrecover.rs:1-296` | `cardmem/placeline.rs` (`LARP_PLACE_MOVE`) | **Ya existe (VODKA superior)** | **NO portado** (`inuse` arriesga TDR/parpadeo) |
| `CLANCY_CARD_RESIDENT` | `cardheld.rs` | PDH `\GPU Process Memory\Local Usage` | Nueva (diagnóstico) | Diferido a seguimiento 4 GB |

### 3. DARU `v1.1.1` (`v1.0.1...v1.1.1`, HEAD `aa05e79b`, AMER 6.0.1)

| Mecanismo | Ubicación donante | Equivalente VODKA | Clasificación | Decisión RC2 |
| --- | --- | --- | --- | --- |
| **FSR 3.1 `meters: 1.0`** | `fsrfg.rs:362-365` | `fsrfg.rs:416` (`meters: 0.0`) | **Bugfix nuevo → Integrado** | **Portado** (`MSI_47_FSR_METERS`, commit `6a695c2`) |
| **`TINY_CARD_UNDER` (7 GiB)** | `cardmem.rs:626-654` | `cardmem.rs:994` | **Nueva → Integrada** | **Portado** (`cardmem::TINY_CARD_UNDER`, commit `92a8242`) |
| `warm-manifest-v1-*.bin` | `pipeline/manifest.rs:43-50` | `pipeline/manifest.rs:48-57` (`VICMAN02` + BLAKE3) | **Ya existe (VODKA superior)** | Mantener VODKA |
| `ui_half.rs` (4K UI → 1080p) | `ui_half.rs` (~50–66 MiB VRAM) | Ausente | Nueva | Diferido (verificar coordenadas HUD/Vice UI antes de activar) |
| `packfile.rs` (zstd-1 + CRC32) | `packfile.rs` (1.088 líneas) | `blobs/` + `cache_gc.rs` | Nueva | Diferido (coordinar con `cache_gc.rs`) |
| `present_queue.rs` / `slfg.rs` | `present_queue.rs` | Reflex/XeFG inline | Nueva (riesgo overlay) | Diferido |
| White-screen env parity | `LarpUniversalLauncher.cs:4289-4443` | `launcher/src-tauri/src/process/environment.rs` | Parcial | Revisado (`LARP_THIN_EARLY_PRIORITY` difiere en defaults; no tocar sin A/B) |

### 4. LARP MORE BETTER `v0.8.1` (`82a3657a`, engine `ec5b73a`)

| Mecanismo | Ubicación donante | Equivalente VODKA | Clasificación | Decisión RC2 |
| --- | --- | --- | --- | --- |
| **`directslab` `exported: AtomicBool`** | `directslab.rs:378,395,484` | `directslab.rs:311-321` (sin rama `else`) | **Bugfix seguridad → Integrado** | **Portado** (commit `d56d15a`, conservando las 5 ventajas previas de VODKA) |
| Fat-LTO (`lto = "fat"`, `cgu = 1`) | `Cargo.toml:112-121` | `Cargo.toml:74-78` | **Ya existe** | Sin cambios |
| AVX-512 culling / occlusion | `larp-recomp/src/{spatial,occlusion}.rs` | Ausente | **Incompatible** (i5-13420H sin AVX-512) | **Descartado** |
| RT `OVERSIZED_SPARE_CAP = 0` (`<10 GiB`) | `rt.rs:2316-2336,2450` | `rt.rs:9566` (`TransientSpares`) | Nueva | Diferido (candidato inmediato para RC3) |
| `D16_S8` depth-bias (`LARP_D16_BIAS`) | `pipeline/host.rs:166-188` | Ausente | Nueva (refresca solo PSOs sombra) | Diferido para no tocar blobs PSO en RC2 |
| `blobs_pack.rs` | `pipeline/blobs_pack.rs` | `blobs/` | Nueva (cambia formato en disco) | **NO portado** (preservar cachés) |
| `#4020` incomplete-growth mip guard | `mips.rs:2264-2484` | `mips.rs:2577-2665` | **Ya existe** | Sin cambios |

### 5. TEQUILA `v0.5.2` (`d2f9bf17` / `109f766`, contraste con `MSI-TEQUILA-AUDIT.md`)

| Commit | Cambio | Clasificación | Decisión RC2 |
| --- | --- | --- | --- |
| `6edf4e9` (parte b) | **`Picks::update` + `shift_span` in-place** | **Nueva → Integrada** (sin `HeapPassPool`) | **Portado** (commit `813f92b`) |
| `6edf4e9` (parte a) / `29c6767` | `HeapPassPool` + EcoQoS | Diferido en auditoría previa | Sin cambios |
| `d33dea5` | Reset en reaper + excedentes afines | Diferido (protocolo `Home`/`Taken` distinto) | Sin cambios |
| `702ab48` + `4c2fc50` | Readback `ReadbackRows` y destino `(x,y,z)` | Nueva (corrección) | Candidato RC3 |
| `fd7a1c7` | `poolheap.rs` `covered_pages` | Nueva (alias pool tiled) | Candidato RC3 |
| `6e6c3fd` | Fix 9 muestras sombra `/9` | **Ya existe** (`1.0f / 9.0f`) | Sin cambios |

### 6. LEILA `v2.2` (`8c58ecf9`)

| Mecanismo | Ubicación donante | Equivalente VODKA | Clasificación | Decisión RC2 |
| --- | --- | --- | --- | --- |
| **Bloques D3D12MA de `16 MiB` (`<7 GiB`)** | `texheap.rs:51-59` | `texheap.rs:100-118` (paraba en `32 MiB`) | **Nueva → Integrada** | **Portado** (`MSI_47_TINY_TEXBLOCK`, commit `92a8242`) |
| **Controlador `pager/relief.rs` (4 GB)** | `pager/relief.rs:1-176` | `pager.rs:2713` (`elastic_tick`) | **Nueva → Integrada (opt-in)** | **Portado** (`MSI_47_STREAM_RELIEF=1`, commit `c2dc222`) |
| `LEILA_TIGHT_ALIGNMENT` (Feature 54) | `d3d12ma/shim.cpp:17-116` | Ausente | Nueva | Candidato RC3 (requiere validación Agility SDK) |
| `LEILA_WIDE_SMALL` (60 µs) | `wide_small.rs:1-67` | Ausente | Nueva (ideal híbrido 4P+4E) | Candidato RC3 |
| `LEILA_PIPELINE_IN_PLAY_WORKERS=2` | `make.rs:2757-2775` | Ausente | Nueva | Candidato RC3 |
| `LEILA_SHADER_OPT=66091263`, `LEILA_FAST_FP`, `LEILA_PROMOTE_*`, `LEILA_GI_RAW` | `switches.rs:1-97` | Propio `larp-shader` | **INVALIDAN 25.904 shaders NVIDIA** | **EXCLUSIÓN ESTRICTA** |

### 7. Upstream VODKA `v0.9.2` (`d2d8f2d2`, `git.gtahub.st/skuza/vodka`)

| Commit | Descripción | Impacto shaders | Decisión RC2 |
| --- | --- | --- | --- |
| **`2fd4ae3d`** | `dlss-nr`: subir ventana de recaída de `300` a **`RELAPSE_FRAMES = 600`** (`cardmem` tarda 307 frames en detectar presión sostenida) | **Ninguno (0)** | **Portado en RC2** |
| **`c3945f6a`** | `settings.rs`: aceptar `LARP_FRAME_GENERATOR=3` numérico para XeSS FG | **Ninguno (0)** | **Portado en RC2** |
| `846982b1` (`cadence.rs`) | Limitador FPS plano en dos etapas (`LARP_PRESENT_GATE=0` fallback) | Ninguno (0) | Diferido a RC3 (10 archivos en `frame/`, `queue.rs`, `reflex.rs`) |
| `047b9202` | Comprobar fence antes de consultar `device removed` | Ninguno (0) | Candidato RC3 |
| `5cc07556` | Estabilizar raw reflections + prioridad de residencia en NVIDIA **Wine/Linux** | Ninguno (0) | Linux/Wine específico (bajo impacto en Win11 nativo) |
| `090fd416` | Reserva temprana de memoria baja (`xmem/lowmap.rs`) | Ninguno (0) | Candidato RC3 |

### 8. Darner, LarpCity y PengVIn (investigación separada)

- **Darner** (`darner.app`, ex-*VIctory-NVIDIA*): capa Windows DX12/DXR orientada a NVIDIA RTX; aporta presets 4/6 GB y énfasis en pagefile SSD y desactivar RT en GTX 16.
- **LarpCity / LARP**: linaje común; varios fixes ya fueron integrados aguas arriba (`#5698`, `#6330`).
- **PengVIn**: runner nativo Linux **Vulkan** sin Wine enfocado en AMD RDNA 2/3/4 (Mesa RADV). **No se importa ningún backend Vulkan** en esta RC.
