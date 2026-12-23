# VODKA LOW SPECS — MSI 4.6 (Fase 1): Plan y Estado de Benchmark A/B

## 1. Estado actual de ejecución

- **Pruebas unitarias y de concurrencia (CPU/host):** **EJECUTADAS Y APROBADAS** en Windows 11 x64 nativo (ver `docs/MSI-4.6-PHASE1-CHANGES.md` para resultados exactos).
- **Pruebas en partida real (FPS reales, 1% low, 0,1% low, VRAM/RAM en juego, tirones, sesiones de 30 min):** **PENDIENTES**.
  - **Motivo:** En el equipo de compilación local (AMD Ryzen 5 7535HS · NVIDIA GeForce RTX 3050 Laptop 4 GB · 16 GB RAM) **no existen archivos del juego**, ni se descargan activos protegidos.
  - **Regla estricta:** Ningún test unitario demuestra FPS reales ni sustituye una comparativa A/B en el equipo objetivo (MSI Thin 15 B13UC · i5-13420H · RTX 3050 Laptop 4 GB · 16 GB RAM). No se publican cifras de juego estimadas ni inventadas.

---

## 2. Protocolo A/B obligatorio

### Condiciones a comparar
- **A (Control):** `MSI 4.5 estable` (o mismo binario MSI 4.6 con `MSI_MEMORY_PHASE1=0` para aislar efecto puro de las políticas + control cruzado contra binario `v0.9.1-low-specs` oficial).
- **B (Candidato):** `MSI 4.6 Fase 1` con `MSI_MEMORY_PHASE1=1`.
- **Verificación de coste de telemetría:** Ejecutar una corrida adicional con `MSI_CAPTURE_DIR` desactivado vs activado (`MSI_TELEMETRY_V3=1`) para confirmar que la instrumentación no introduce coste apreciable en frametime.

### Paridad obligatoria entre A y B
Mismo hardware, driver NVIDIA, plan energético de Windows, resolución, calidad gráfica, escalador (DLSS/XeSS), partida guardada, recorrido, densidad de tráfico/peatones, estado de caché NVIDIA (caliente tras un warm-up normal sin borrar cachés) y condiciones térmicas comparables (pausa de enfriamiento entre tandas, alternando orden A-B-A-B-A-B).

### Bloques de prueba separados (NO mezclar FPS reales con FG)
1. **Bloque 1 (prioritario — FPS reales puros):** DLSS Frame Generation **OFF** y Frame Warp **OFF**.
2. **Bloque 2 (perfil habitual):** DLSS Frame Generation **2× ON** y Frame Warp **ON**, analizado por separado sin dividir ni mezclar con el Bloque 1.

### Escenarios (mínimo 3 repeticiones por condición)
1. Arranque con caché caliente (medir `MSI 4.6 drivercache: startup phase breakdown` + tiempo total hasta mundo).
2. Ciudad con tráfico denso.
3. Conducción rápida (máxima presión de streaming + compactación + DirectStorage).
4. Interior.
5. Noche.
6. Lluvia.
7. Sesión prolongada de 30 minutos.

> **Exclusión obligatoria:** Descartar pantallas negras, carga y menús (`draws < 1,000` o fuera de mundo) del cómputo de rendimiento.

---

## 3. Comando de captura reproducible

```powershell
# Condición A (referencia MSI 4.5 con telemetría V3)
$env:MSI_MEMORY_PHASE1 = "0"
$env:MSI_CAPTURE_DIR = "C:\temp\msi46-bench\A"
# Lanzar vodka.exe con exactamente el mismo perfil y partida

# Condición B (MSI 4.6 Fase 1 con telemetría V3)
$env:MSI_MEMORY_PHASE1 = "1"
$env:MSI_CAPTURE_DIR = "C:\temp\msi46-bench\B"
# Lanzar vodka.exe con exactamente el mismo perfil y partida
```

---

## 4. Plantilla de resultados A/B (PENDIENTE de captura en hardware objetivo)

| Métrica | Bloque 1 — A (MSI 4.5, FG OFF) | Bloque 1 — B (MSI 4.6 P1, FG OFF) | Delta | Bloque 2 — A (FG 2×) | Bloque 2 — B (FG 2×) | Estado |
|---|---:|---:|---:|---:|---:|---|
| FPS reales promedio | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| 1% low (FPS reales) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| 0,1% low (FPS reales) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Frametime p50 / p95 / p99 (ms) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Tirones >= 100 ms (total) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Tirones >= 250 ms / min | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| VRAM local promedio / máx (MB) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Tiempo > presupuesto DXGI local (s) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Área exceso presupuesto (MiB·s) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Uso DXGI no local promedio / máx (MB) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| RAM física libre mínima (MB) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Memoria recuperada total (MB) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| PSO stalls | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Latencia DirectStorage p50 / p95 / máx (ms) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Tiempo de arranque caché caliente (s) | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |
| Errores de streaming / crashes / regresiones visuales | PENDIENTE | PENDIENTE | — | PENDIENTE | PENDIENTE | Pendiente |

### Criterios de aceptación para activar `MSI_MEMORY_PHASE1=1` por defecto
- Compilación y suite de tests 100 % en verde, 0 regresiones críticas, 0 corrupciones visuales, 0 invalidación de caché NVIDIA.
- Mejora verificada por encima del ruido entre repeticiones en exceso de presupuesto DXGI (MiB·s), mínimo de RAM física libre y/o tirones >= 100 ms / >= 250 ms **sin empeorar 1% low ni aumentar stutter**.
- Si una subfase concreta no aporta beneficio demostrable o empeora estabilidad, se desactiva de forma aislada con su flag individual (`MSI_THIN_POOL_TRIM=0`, `MSI_DSTORAGE_COALESCE=0`, `MSI_MIPS_MAINTENANCE=0`, `MSI_MEMORY_GOVERNOR=0`).
