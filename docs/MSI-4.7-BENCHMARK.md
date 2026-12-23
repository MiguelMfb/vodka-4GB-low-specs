# VODKA LOW SPECS 0.9.2 RC2 — Protocolo de Benchmark A/B (`MSI 4.7 Multiport`)

> [!NOTE]
> Este entorno de compilación no dispone de archivos del juego. Todas las métricas en partida quedan marcadas como **PENDIENTE**; ningún test unitario se presenta como prueba de FPS reales.

## Condiciones de prueba (A/B obligatorio)

- **A (Base):** `VODKA LOW SPECS 0.9.2 RC1` (`bf13b40` / MSI 4.6 Phase 1)
- **B (Candidato):** `VODKA LOW SPECS 0.9.2 RC2` (MSI 4.7 Multiport)
- **B+Relief (Experimental):** `0.9.2 RC2` con `MSI_47_STREAM_RELIEF=1`
- **Hardware:** MSI Thin 15 B13UC · i5-13420H · RTX 3050 Laptop 4 GB · 16 GB RAM · Win11 x64.
- **Ajustes fijos:** `1280×720`, DLSS Calidad L-INT8, Texturas/GI Medio, misma partida, mismo recorrido, mismo estado de caché, misma política energética.
- **Pasadas separadas:** (1) FG OFF; (2) FG 2× (FSR 3.1 / XeSS FG). Mínimo 3 repeticiones por escenario.

## Tabla de resultados

| Escenario | FPS nativos (A / B) | FPS con FG (A / B) | 1% / 0.1% low | p50 / p95 / p99 ms | Tirones ≥100 / ≥250 ms | VRAM ded. / comp. | RAM libre mín. | PSO stalls | Visual / destellos |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1. Arranque caché caliente | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE |
| 2. Ciudad con tráfico | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE |
| 3. Conducción rápida | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE |
| 4. Interior | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE |
| 5. Noche / lluvia | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE |
| 6. Sesión larga 30 min | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE | PENDIENTE |

## Variables recomendadas para aislar cada cambio MSI 4.7

- `MSI_47_MULTIPORT=0` — revierte simultáneamente todos los ajustes con flag de MSI 4.7 a RC1.
- `MSI_47_FSR_METERS=0` — compara `meters: 0.0` vs `1.0` en FSR 3.1 FG.
- `MSI_47_BARRIER_JOIN=0` — desactiva el colapso de barreras `COMMON`.
- `MSI_47_BATCH_ALIASES=0` — desactiva `set_blocks` agrupado en `protect_aliases`.
- `MSI_47_HYBRID_HELPERS=0` (o `LARP_TEXTURE_HELPERS=3`) — compara 1 vs 3 hilos `larp-mips-burst`.
- `MSI_47_TINY_TEXBLOCK=0` — compara bloques D3D12MA de `16 MiB` vs `32 MiB`.
- `MSI_47_STREAM_RELIEF=1` — activa el controlador adaptativo de alivio de VRAM (Leila v2.2).
