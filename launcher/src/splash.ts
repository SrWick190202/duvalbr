/**
 * Opening film of the launcher, about three seconds.
 *
 * Solid chrome when the graphics card can draw it (logo3d.ts): it ends exactly
 * on the logo of the page. Where WebGL2 is missing, the flat picture is
 * uncovered from left to right. With reduced motion the flat logo stays still and only fades.
 *
 * Any click or key ends it from the very first millisecond. It is gone at once
 * when a game starts or when the window is hidden.
 */

import { playLogoFilm, type LogoFilm } from './logo3d'

/** Ends the running film at once; null when none is running. */
let cut: (() => void) | null = null
let played = false

/** The opening: once per start of the launcher. */
export function playSignatureSplash(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  if (played) return
  open(host, logoUrl, backdropUrl)
}

/** The same film on demand, as often as asked for. */
export function replaySignatureSplash(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  cut?.()
  open(host, logoUrl, backdropUrl)
}

function open(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  const root = document.documentElement
  if (root.dataset.gameRunning === 'true') return
  played = true

  const splash = document.createElement('div')
  splash.id = 'dv-splash'
  splash.className = 'dv-splash'
  splash.setAttribute('role', 'presentation')
  splash.innerHTML = '<div class="dv-splash-skip">Click anywhere to skip</div>'

  let film: LogoFilm | null = null
  let timer = 0
  let leaving = false

  /* ---- ways out: listening starts before anything else */

  const onKey = (event: KeyboardEvent): void => {
    if (['Shift', 'Control', 'Alt', 'AltGraph', 'Meta'].includes(event.key)) return
    // The key must not press a button behind the film as well. Shortcuts pass.
    if (!event.ctrlKey && !event.altKey && !event.metaKey) event.preventDefault()
    event.stopImmediatePropagation()
    skip()
  }
  const onHidden = (): void => {
    if (document.hidden) remove()
  }
  const game = new MutationObserver(() => {
    if (root.dataset.gameRunning === 'true') remove()
  })

  function deafen(): void {
    window.removeEventListener('keydown', onKey, true)
    splash.removeEventListener('pointerdown', skip)
  }

  /** Off the page at once, and the graphics card is given everything back. */
  function remove(): void {
    window.clearTimeout(timer)
    leaving = true
    deafen()
    document.removeEventListener('visibilitychange', onHidden)
    game.disconnect()
    splash.remove()
    film?.destroy()
    film = null
    if (cut === remove) cut = null
  }

  /** Fades out: `look` is the class that carries the transition. */
  function leave(look: 'is-skip' | 'is-leaving', after: number): void {
    if (leaving) return
    leaving = true
    deafen()
    film?.freeze()
    window.clearTimeout(timer)
    splash.classList.add(look)
    // The page shows first; giving the graphics memory back may take a moment.
    timer = window.setTimeout(() => {
      splash.remove()
      timer = window.setTimeout(remove, 40)
    }, after)
  }

  function skip(): void {
    leave('is-skip', 150)
  }

  window.addEventListener('keydown', onKey, true)
  splash.addEventListener('pointerdown', skip)
  document.addEventListener('visibilitychange', onHidden)
  game.observe(root, { attributes: true, attributeFilter: ['data-game-running'] })
  cut = remove
  host.appendChild(splash)

  /* ---- what is shown */

  if (window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) {
    splash.dataset.mode = 'still'
    splash.insertAdjacentHTML('afterbegin', `${scenery(backdropUrl)}<img class="dv-splash-still" src="${logoUrl}" alt="DUVALBR" draggable="false" />`)
    timer = window.setTimeout(() => leave('is-leaving', 260), 1000)
    return
  }

  const write = (): void => {
    splash.dataset.mode = 'ink'
    splash.insertAdjacentHTML('afterbegin', `${scenery(backdropUrl)}${handwriting(logoUrl)}`)
    timer = window.setTimeout(() => leave('is-leaving', 380), 2050)
  }

  const canvas = document.createElement('canvas')
  canvas.className = 'dv-splash-film'
  canvas.setAttribute('aria-hidden', 'true')
  splash.dataset.mode = 'film'
  splash.prepend(canvas)

  let started = false
  let goal: HTMLElement | null = null
  film = playLogoFilm(canvas, {
    landing: () => goal?.getBoundingClientRect() ?? null,
    onStart() {
      started = true
      splash.classList.add('is-live')
    },
    onLanding() {
      goal = restingLogo(host)
      // The flat logo waits for the solid one instead of showing twice.
      if (goal) splash.dataset.land = goal.classList.contains('brand-logo-img') ? 'brand' : 'hero'
      splash.classList.add('is-landing')
    },
    onEnd() {
      delete splash.dataset.land
      leave('is-leaving', 220)
    },
    onFail() {
      if (started) return skip()
      film?.destroy()
      film = null
      canvas.remove()
      write()
    },
  })
  if (!film) {
    canvas.remove()
    write()
  }
}

/** The logo of the page the film can land on: the large one, else the header's. */
function restingLogo(host: HTMLElement): HTMLElement | null {
  for (const name of ['.dv-hero-logo', '.brand-logo-img']) {
    const logo = host.querySelector<HTMLImageElement>(name)
    if (!logo?.complete || !logo.naturalWidth) continue
    const box = logo.getBoundingClientRect()
    if (box.width > 8 && box.bottom > 0 && box.top < window.innerHeight) return logo
  }
  return null
}

function scenery(backdropUrl?: string): string {
  const picture = backdropUrl ? ` style="background-image:url('${backdropUrl}')"` : ''
  return `<div class="dv-splash-backdrop"${picture}></div><div class="dv-splash-vignette"></div>`
}

function handwriting(logoUrl: string): string {
  return `
    <div class="dv-splash-stage">
      <div class="dv-splash-glow" aria-hidden="true"></div>
      <img class="dv-splash-ink" src="${logoUrl}" alt="DUVALBR" draggable="false" />
    </div>`
}
