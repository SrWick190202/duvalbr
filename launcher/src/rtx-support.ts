// Original DUVALBR changes © 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
// Mirror the native adapter check for the UI. Never rewrite a saved preference.
export function adapterBrand(gpu?: string | null, vendor?: number | null): 'nvidia' | 'amd' | 'intel' | 'unknown' {
  if (vendor) {
    if (vendor === 0x10de) return 'nvidia'
    if (vendor === 0x1002) return 'amd'
    if (vendor === 0x8086) return 'intel'
    return 'unknown'
  }
  if (!gpu) return 'unknown'
  if (/\b(?:nvidia|geforce|rtx|gtx)\b|\b(?:rtx|gtx)\d/i.test(gpu)) return 'nvidia'
  if (/\b(?:amd|radeon)\b/i.test(gpu)) return 'amd'
  if (/\b(?:intel|arc)\b/i.test(gpu)) return 'intel'
  return 'unknown'
}

export function nativeRtx50(gpu: string, launch: {
  engine: string, mfgUnlocker: string, dlssInt8: string, xemfgStandalone: boolean
}): boolean {
  return launch.engine === 'native' && !launch.mfgUnlocker && !launch.xemfgStandalone &&
    launch.dlssInt8 === 'off' && /\bRTX\s*50[5-9]0(?!\d)/i.test(gpu)
}

// These controls are filtered for a single launch. Only mark a vendor-specific
// control inactive if there is a known card. XeMFG also works independently.
export function inactiveOnAdapter(brand: ReturnType<typeof adapterBrand>, key: string, standalone: boolean): boolean {
  if (brand === 'unknown') return false
  if (['amdFoliageFix', 'rdna2ShadowFix', 'amdAntiLag', 'amdKeepMemory'].includes(key)) return brand !== 'amd'
  if (brand !== 'amd') return false
  if (key === 'useMfgUnlocker') return !standalone
  return ['dlssPreset', 'rrPreset', 'rrForce', 'ray_reconstruction', 'dlssInt8', 'dlssInt8FgEngine', 'fgCamera'].includes(key)
}

export function rtx40Note(gpu: string, setting: string, locale: string): string {
  if (!/\bRTX\s*40[5-9]0(?:\s*Ti)?\b/i.test(gpu)) return ''
  const pt = locale.startsWith('pt')
  if (setting === 'frame_generation') {
    return pt
      ? 'Na RTX 40, a NVIDIA oferece geração de quadros DLSS em 2× com o Streamline.'
      : 'On RTX 40 cards, NVIDIA supports 2× DLSS Frame Generation with Streamline.'
  }
  if (setting === 'neural_rendering') {
    return pt
      ? 'DLSS 5 na RTX 40 é experimental e sem suporte oficial. O openNR opcional não tem assinatura digital. Pode aumentar o uso de memória e causar travadas. Evite forçar a ativação.'
      : 'DLSS 5 on RTX 40 is experimental and unofficial. Optional openNR is unsigned. It may increase memory use and cause stutter. Avoid Force on.'
  }
  return ''
}
