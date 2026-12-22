let welcomed = false

/** A single, static welcome per window session. No game/config/cache writes. */
export function showLowSpecsWelcome(): void {
  if (welcomed) return
  welcomed = true
  try {
    if (sessionStorage.getItem('vodka-low-specs-welcome') === 'seen') return
    sessionStorage.setItem('vodka-low-specs-welcome', 'seen')
  } catch { /* Restricted storage still gets one welcome in this window. */ }

  const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null
  const dialog = document.createElement('dialog')
  dialog.className = 'low-specs-welcome'
  dialog.lang = 'es'
  dialog.setAttribute('aria-labelledby', 'low-specs-title')
  dialog.setAttribute('aria-describedby', 'low-specs-description')
  dialog.innerHTML = `
    <h1 id="low-specs-title">VODKA LOW SPECS 0.9</h1>
    <p id="low-specs-description">6 GB – 4 GB VRAM SPECS. Configura tu motor y conserva tu caché.</p>
    <ol>
      <li>Elige la carpeta de tu copia del juego.</li>
      <li>Revisa los componentes en <strong>Sistema</strong>.</li>
      <li>Elige tu perfil y prepara los shaders. Conserva la caché.</li>
      <li>Pulsa <strong>Jugar</strong>. Dentro del juego, <strong>F10</strong> abre los ajustes.</li>
    </ol>
    <p class="welcome-note">El juego se instala por separado. El rendimiento depende de la escena y de tus ajustes.</p>
    <form method="dialog"><button class="btn primary" autofocus>Continuar</button></form>`
  dialog.addEventListener('close', () => {
    dialog.remove()
    if (previous?.isConnected && !previous.closest('[inert]')) previous.focus({ preventScroll: true })
  }, { once: true })
  document.body.append(dialog)
  // Native modal dialog supplies inert background, focus containment and Escape.
  dialog.showModal()
}
