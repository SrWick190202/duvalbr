// Original DUVALBR changes © 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
// Capability notes only. Never change a player's preset or enable a runtime.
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
