export type MsiPresetId = 'msi-4gb-base' | 'msi-4gb-fg2x' | 'msi-6gb-balanced'

export interface MsiPresetSpec {
  id: MsiPresetId
  badge: string
  title: string
  subtitle: string
  recommendedForMaxGb?: number
  launch: {
    engine: 'native'
    console: 'series-s' | 'series-x'
    resolution: string
    cardBudget: number
    dlssInt8: string
    useMfgUnlocker: boolean
    steadyLight: boolean
    rtFarObjects: boolean
    sharpShadows: boolean
  }
  settings: Record<string, string>
}

export declare const MSI_PRESETS: readonly MsiPresetSpec[]
export declare function findMsiPreset(id: string): MsiPresetSpec | undefined
export declare function classifyVramTierLabel(vramBytes?: number | null): {
  tier: '4gb' | '6gb' | '8gb' | 'high' | 'unknown'
  badge: string
  detail: string
}
