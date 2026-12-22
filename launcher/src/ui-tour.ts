import { renderLowSpecsNotes } from './low-specs-notes'
import { tourViews } from './ui-tour-data'
import './ui-tour.css'

export function renderUiTour(): string {
  return `<section class="ui-tour" lang="es" aria-labelledby="ui-tour-news"><h2 id="ui-tour-news">Novedades de VODKA LOW SPECS 0.9</h2>
  <p>6 GB – 4 GB VRAM SPECS. Una edición comunitaria de VODKA 0.9.0 con políticas de memoria para portátiles de recursos limitados. Conserva la base gráfica y añade correcciones de streaming, perfiles y F10 en español.</p>
  <p>Explora las pantallas y consulta debajo la comparación técnica, el objetivo de rendimiento y el hardware candidato.</p>
  <details class="ui-tour-browser"><summary>Explorar las 17 vistas del lanzador</summary>
  <p class="ui-tour-note">Capturas de demostración generadas desde la interfaz web con datos de prueba. No representan una partida ni mediciones reales.</p>
  <label>Vista <select data-tour-select>${tourViews.map((v,i)=>`<option value="${i}">${v.label}</option>`).join('')}</select></label>
  <figure><img data-tour-image width="1040" height="700" decoding="async" alt="" hidden><figcaption data-tour-caption aria-live="polite"></figcaption></figure>
  <div class="ui-tour-controls"><button type="button" class="btn sm" data-tour-prev>Anterior</button><button type="button" class="btn sm" data-tour-enlarge>Ampliar captura</button><button type="button" class="btn sm" data-tour-next>Siguiente</button></div>
  </details>${renderLowSpecsNotes()}</section>`
}

export function bindUiTour(root: HTMLElement): void {
 const section = root.querySelector<HTMLElement>('.ui-tour')
 if (!section || section.dataset.bound) return
 section.dataset.bound = 'true'
 const clip = section.querySelector<HTMLDetailsElement>('.performance-clip')!
 clip.addEventListener('toggle', () => {
  for (const image of clip.querySelectorAll<HTMLImageElement>('[data-fps-source]')) {
   if (clip.open) image.src = new URL(`performance-clip/${image.dataset.fpsSource}`, document.baseURI).href
   else image.removeAttribute('src')
  }
 })
 const details = section.querySelector<HTMLDetailsElement>('.ui-tour-browser')!
 const select = section.querySelector<HTMLSelectElement>('[data-tour-select]')!
 const image = section.querySelector<HTMLImageElement>('[data-tour-image]')!
 const caption = section.querySelector<HTMLElement>('[data-tour-caption]')!
 let index = 0
 const update = () => {
  const view = tourViews[index]
  select.value = String(index)
  image.hidden = false
  image.alt = `Demostración del lanzador: ${view.label}`
  image.src = new URL(`ui-tour/${view.id}.webp`, document.baseURI).href
  caption.textContent = `${view.label} · ${index + 1} de ${tourViews.length} · Demostración`
 }
 image.onerror = () => { image.hidden = true; caption.textContent = 'Captura no disponible. Elige otra vista para continuar.' }
 details.addEventListener('toggle', () => {
  if (details.open) update()
  else { image.removeAttribute('src'); image.hidden = true }
 })
 select.onchange = () => { const next = Number(select.value); if (Number.isInteger(next) && next >= 0 && next < tourViews.length) { index = next; update() } }
 section.querySelector<HTMLButtonElement>('[data-tour-prev]')!.onclick = () => { index = (index + tourViews.length - 1) % tourViews.length; update() }
 section.querySelector<HTMLButtonElement>('[data-tour-next]')!.onclick = () => { index = (index + 1) % tourViews.length; update() }
 section.querySelector<HTMLButtonElement>('[data-tour-enlarge]')!.onclick = event => {
  const previous = event.currentTarget as HTMLElement
  const dialog = document.createElement('dialog')
  dialog.className = 'ui-tour-dialog'
  dialog.setAttribute('aria-label', `Captura de demostración: ${tourViews[index].label}`)
  // Move the existing image: never decode a second full screenshot.
  const parent = image.parentElement!
  dialog.append(image)
  const close = document.createElement('button'); close.className = 'btn'; close.textContent = 'Cerrar captura'
  close.onclick = () => dialog.close()
  dialog.append(close); document.body.append(dialog)
  dialog.addEventListener('close', () => { parent.prepend(image); dialog.remove(); if (previous.isConnected) previous.focus() }, { once: true })
  dialog.showModal(); close.focus()
 }
}
