/**
 * VODKA LOW SPECS · MSI 4–6 GB VRAM presets for Tequila v0.8.1 Native.
 *
 * Derived from real gameplay validation on MSI Thin 15 B13UC
 * (Core i5-13420H 4P+4E · RTX 3050 Laptop 4 GB ReBAR · 16 GB RAM · Win 11 24H2)
 * and adapted for Tequila v0.8.1's Native PC renderer.
 */

export const MSI_PRESETS = [
  {
    id: 'msi-4gb-base',
    badge: '4 GB · FPS REALES',
    title: 'MSI 4 GB · Base 720p',
    subtitle: 'Motor Nativo · 720p · DLSS Rendimiento · Sin FG · Tope 3,200 MiB VRAM',
    recommendedForMaxGb: 4.6,
    launch: {
      engine: 'native',
      console: 'series-s',
      resolution: '1280x720',
      cardBudget: 3200,
      dlssInt8: 'l-perf',
      useMfgUnlocker: false,
      steadyLight: false,
      rtFarObjects: false,
      sharpShadows: false,
    },
    settings: {
      upscaler: 'dlss',
      upscaler_mode: 'performance',
      frame_generation: 'off',
      frame_generator: 'dlss',
      reflex: 'on',
      ray_reconstruction: 'off',
      beer_rr: 'off',
      path_tracing: 'off',
      sharper_textures: 'off',
      texture_detail: '2 levels down',
      lighting: 'low',
      global_illumination: 'low',
      shadows: 'low',
      reflections: 'low',
      volumetrics: 'low',
      draw_scale: '40%',
      sync_interval: '0',
    },
  },
  {
    id: 'msi-4gb-fg2x',
    badge: '4 GB · RECOMENDADO',
    title: 'MSI 4 GB · Fluido FG 2×',
    subtitle: 'Motor Nativo · 720p · DLSS Rendimiento + FG 2× + Reflex · Tope 3,200 MiB',
    recommendedForMaxGb: 4.6,
    launch: {
      engine: 'native',
      console: 'series-s',
      resolution: '1280x720',
      cardBudget: 3200,
      dlssInt8: 'l-perf',
      useMfgUnlocker: true,
      steadyLight: false,
      rtFarObjects: false,
      sharpShadows: false,
    },
    settings: {
      upscaler: 'dlss',
      upscaler_mode: 'performance',
      frame_generation: '2x',
      frame_generator: 'dlss',
      reflex: 'on',
      ray_reconstruction: 'off',
      beer_rr: 'off',
      path_tracing: 'off',
      sharper_textures: 'off',
      texture_detail: '2 levels down',
      lighting: 'low',
      global_illumination: 'low',
      shadows: 'low',
      reflections: 'low',
      volumetrics: 'low',
      draw_scale: '40%',
      sync_interval: '0',
    },
  },
  {
    id: 'msi-6gb-balanced',
    badge: '6 GB VRAM',
    title: 'MSI 6 GB · Equilibrado 1080p',
    subtitle: 'Motor Nativo · 1080p · DLSS Equilibrado + FG 2× · Tope 5,120 MiB VRAM',
    recommendedForMaxGb: 6.6,
    launch: {
      engine: 'native',
      console: 'series-s',
      resolution: '1920x1080',
      cardBudget: 5120,
      dlssInt8: 'l-qual',
      useMfgUnlocker: true,
      steadyLight: false,
      rtFarObjects: false,
      sharpShadows: false,
    },
    settings: {
      upscaler: 'dlss',
      upscaler_mode: 'balanced',
      frame_generation: '2x',
      frame_generator: 'dlss',
      reflex: 'on',
      ray_reconstruction: 'off',
      beer_rr: 'off',
      path_tracing: 'off',
      sharper_textures: 'off',
      texture_detail: '1 level down',
      lighting: 'medium',
      global_illumination: 'medium',
      shadows: 'low',
      reflections: 'medium',
      volumetrics: 'low',
      draw_scale: '60%',
      sync_interval: '0',
    },
  },
]

export function findMsiPreset(id) {
  return MSI_PRESETS.find(p => p.id === id)
}

export function classifyVramTierLabel(vramBytes) {
  if (!vramBytes || !(vramBytes > 0)) {
    return { tier: 'unknown', badge: 'Detectando GPU…', detail: 'Perfil adaptativo MSI 4–6 GB listo' }
  }
  const gib = vramBytes / 2 ** 30
  if (gib <= 4.6) {
    return {
      tier: '4gb',
      badge: 'MSI 4 GB ACTIVO',
      detail: 'Heaps 16 MiB · Márgenes 384/512 MiB · Spill L0 automático · CPU 4P+4E',
    }
  }
  if (gib <= 6.6) {
    return {
      tier: '6gb',
      badge: 'MSI 6 GB ACTIVO',
      detail: 'Heaps 16 MiB · Márgenes 512/640 MiB · Pacing 32/48 MiB',
    }
  }
  if (gib <= 9.6) {
    return {
      tier: '8gb',
      badge: '8 GB · STOCK TEQUILA',
      detail: 'Motor Nativo Tequila v0.8.1 sin restricciones de 4–6 GB',
    }
  }
  return {
    tier: 'high',
    badge: 'HIGH VRAM · STOCK',
    detail: 'Motor Nativo Tequila v0.8.1 a máxima capacidad',
  }
}
