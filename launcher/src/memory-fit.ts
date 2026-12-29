// Whether what is chosen fits the card's memory. The parts are those of the game's own estimate (overlay/advisor.rs); what the
// streamed textures take on top was measured on a 12 GB card: 9.4 to 10.9 GB in 1080p with everything on, and full in 4K.

export interface MemoryAsked {
  cardGb: number
  /** What Windows lets a program have of it, if known. */
  budgetGb?: number
  width: number
  height: number
  seriesX: boolean
  upscaler: string
  upscalerMode: string
  rayReconstruction: string
  neural: boolean
  frameGeneration: string
}

export interface MemoryFit {
  fits: boolean
  needsGb: number
  hasGb: number
}

const ON = (value: string): boolean => value !== 'default' && value !== 'off'

export function memoryFit(asked: MemoryAsked): MemoryFit {
  const hasGb = asked.budgetGb && asked.budgetGb > 0 ? Math.min(asked.budgetGb, asked.cardGb) : asked.cardGb * 0.92
  const pixels = asked.width * asked.height
  const uhd = pixels >= 3840 * 2160
  let needsGb = asked.seriesX ? 5.7 : 5.4
  needsGb += uhd ? 1.1 : pixels >= 2560 * 1440 ? 0.5 : 0
  // Drawn at full size: the pictures before the upscaler are as large as the one after it.
  if (uhd && (asked.upscaler === 'off' || /^(native|dlaa)$/.test(asked.upscalerMode))) needsGb += 0.6
  needsGb += { '2x': 0.45, '3x': 0.6, '4x': 0.75 }[asked.frameGeneration] ?? 0
  if (ON(asked.rayReconstruction)) needsGb += 0.9
  if (asked.neural) needsGb += 0.8
  // Large cards are given larger textures; small ones keep little beside the rest.
  needsGb += hasGb > 9 ? 2 : 0.55
  return { fits: needsGb < hasGb, needsGb, hasGb }
}
