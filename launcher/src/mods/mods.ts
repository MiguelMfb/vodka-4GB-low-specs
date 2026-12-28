// The Mods page: list, order, on/off, install (files, folder, .zip, drag and
// drop) and remove. The Rust side is src-tauri/src/mods.rs.
// Drag and drop, the install report and the problem line are modelled on the
// mod manager of larp-more-better 0.8.1 (gui/mods_view.rs, GPL-3.0-or-later),
// rewritten for this launcher.

import { invoke } from '@tauri-apps/api/core'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { open } from '@tauri-apps/plugin-dialog'
import strings from './strings.json'

type ProblemCode = 'broken' | 'not64Bit' | 'notDll' | 'unreadable' | 'duplicate' | 'missingDlls'

export interface ModProblem {
  code: ProblemCode
  /** The missing DLLs. */
  names: string[]
}

export interface ModRow {
  name: string
  path: string
  kind: string
  size: number
  enabled: boolean
  position: number | null
  /** The enabled mod that loads this one in Tequila's place. */
  host: string | null
  isHost: boolean
  problem: ModProblem | null
}

export interface ModList {
  dir: string
  allOff: boolean
  envOff: boolean
  gameFolder: string | null
  mods: ModRow[]
}

/** With `conflicts`, nothing was installed: the player has to agree first. */
interface InstallReport {
  list: ModList
  installed: string[]
  conflicts: string[]
  notes: string[]
}

/** What main.ts lends to this page. */
export interface ModsHost {
  config(): unknown
  /** The Mods page is the one on screen. */
  visible(): boolean
  /** Draws the current page again. */
  redraw(): void
  notice(text?: unknown, error?: boolean): void
  esc(value: unknown): string
  formatBytes(bytes: number): string
  icons: Record<'info' | 'chevronUp' | 'chevron' | 'upload' | 'folder' | 'refresh', string>
}

export interface ModsPage {
  render(): string
  refresh(): Promise<void>
  /** The page was opened: drop old questions and read the folder. */
  opened(): void
  /** Another tequila.exe was chosen. */
  reset(): void
  /** Each returns false when the event is not one of this page's. */
  action(name: string): Promise<boolean>
  click(button: HTMLElement): Promise<boolean>
  change(input: HTMLInputElement | HTMLSelectElement): boolean
}

const MOD_FILES = ['dll', 'asi', 'zip']
const SETTINGS_FILES = ['ini', 'json', 'toml', 'cfg', 'txt']
const VC_RUNTIME = /^(msvcp|vcruntime|concrt)140/i

function fill(text: string, ...values: (string | number)[]): string {
  return text.replace(/\{(\d)\}/g, (key, index) => String(values[Number(index)] ?? key))
}

export function createModsPage(host: ModsHost): ModsPage {
  const { esc, icons } = host

  let list: ModList | undefined
  let failed: string | undefined
  let busy = false
  let installing = false
  let dropping = false
  let request = 0
  /** Sources waiting for an answer about the files they would replace. */
  let pending: { sources: string[]; conflicts: string[] } | undefined
  let notes: string[] = []

  const redraw = () => {
    if (host.visible()) host.redraw()
  }
  const locked = () => busy || !list || !!list.gameFolder

  function problemText({ code, names }: ModProblem): string {
    if (code !== 'missingDlls') return strings[code]
    if (names.some(name => /^vise_core\.dll$/i.test(name))) return strings.needsVise
    if (names.every(name => VC_RUNTIME.test(name))) return strings.needsVcRuntime
    return fill(strings.missingDlls, names.join(', '))
  }

  function renderRow(mod: ModRow, enabled: number): string {
    const name = esc(mod.name)
    const lock = locked()
    const position = mod.position ?? 0
    let detail = strings.disabled
    if (mod.enabled) {
      if (mod.host) detail = fill(strings.loadedBy, mod.host)
      else detail = fill(mod.isHost ? strings.loadsAsi : strings.loads, position, enabled)
    }
    const move = (to: number, icon: string, title: string, label: string, end: boolean) => `
        <button type="button" class="btn sm icon-only ghost" data-mod-move="${name}" data-mod-position="${to}"
          title="${title}" aria-label="${esc(fill(label, mod.name))}" ${lock || end ? 'disabled' : ''}>${icon}</button>`
    // The host decides the order of the mods it loads.
    const order = mod.enabled && !mod.host
      ? move(position - 1, icons.chevronUp, strings.loadEarlier, strings.loadNameEarlier, position <= 1)
        + move(position + 1, icons.chevron, strings.loadLater, strings.loadNameLater, position >= enabled)
      : ''
    const dot = !mod.enabled ? 'hollow' : mod.problem ? 'warn' : 'ok'

    return `
    <article class="runtime-row">
      <div class="runtime-info">
        <div class="runtime-title-line">
          <span class="dot ${dot}"></span>
          <h2 class="runtime-title" title="${esc(mod.path)}" data-no-i18n>${name}</h2>
          <span class="runtime-folder-tag">${esc(mod.kind.toUpperCase())}</span>
        </div>
        <p class="runtime-detail"><span>${esc(detail)}</span> · <span>${host.formatBytes(mod.size)}</span></p>
        ${mod.problem ? `<p class="mods-problem">${esc(problemText(mod.problem))}</p>` : ''}
      </div>
      <div class="runtime-actions">
        ${order}
        <button type="button" class="btn sm ghost" data-mod-remove="${name}" aria-label="${esc(fill(strings.removeName, mod.name))}" ${lock ? 'disabled' : ''}>${strings.remove}</button>
        <label class="switch">
          <input type="checkbox" data-mod-toggle="${name}" aria-label="${esc(fill(strings.enableName, mod.name))}" ${mod.enabled ? 'checked' : ''} ${lock ? 'disabled' : ''}>
          <span class="switch-track"></span>
        </label>
      </div>
    </article>`
  }

  /** `title` and `body` are HTML. */
  function renderCallout(title: string, body: string, actions = ''): string {
    return `
    <div class="callout" role="note">
      <div class="callout-body">
        <span class="callout-icon">${icons.info}</span>
        <div class="callout-text"><strong>${title}</strong> ${body}</div>
      </div>
      ${actions ? `<div class="callout-actions">${actions}</div>` : ''}
    </div>`
  }

  function renderCallouts(): string {
    let html = renderCallout(strings.trustTitle, `<span>${strings.trustText}</span>`)
    if (list?.envOff) html += renderCallout(strings.envOffTitle, `<span>${strings.envOffText}</span>`)
    if (list?.gameFolder) html += renderCallout(strings.readOnlyTitle, `<span>${strings.readOnlyText}</span>`)
    if (pending) {
      const text = pending.conflicts.length === 1 ? strings.conflictOne : strings.conflictMany
      html += renderCallout(
        esc(fill(text, pending.conflicts.join(', '))),
        `<span>${strings.conflictText}</span>`,
        `<button type="button" class="btn sm primary" data-action="mods-replace" ${locked() ? 'disabled' : ''}>${strings.replace}</button>
         <button type="button" class="btn sm ghost" data-action="mods-replace-cancel">${strings.cancel}</button>`,
      )
    }
    if (notes.length) {
      html += renderCallout(
        strings.notesTitle,
        `<ul class="mods-notes">${notes.map(note => `<li>${esc(note)}</li>`).join('')}</ul>`,
        `<button type="button" class="btn sm ghost" data-action="mods-notes-dismiss">${strings.dismiss}</button>`,
      )
    }
    return html
  }

  function render(): string {
    const lock = locked() ? 'disabled' : ''
    const enabled = list ? list.mods.filter(mod => mod.enabled).length : 0
    const off = !!list && (list.allOff || list.envOff)

    let summary = failed ? strings.unavailable : strings.reading
    if (list) {
      if (installing) summary = strings.installing
      else if (off) summary = strings.allOff
      else if (!list.mods.length) summary = strings.none
      else summary = fill(strings.count, enabled, list.mods.length)
    }

    let rows = `<div class="empty-state">${esc(failed ?? strings.reading)}</div>`
    if (list?.mods.length) {
      rows = list.mods.map(mod => renderRow(mod, enabled)).join('')
    } else if (list) {
      rows = list.gameFolder
        ? `<div class="empty-state">${strings.emptyReadOnly}</div>`
        : `<div class="empty-state mods-empty">
            <span class="mods-empty-icon">${icons.upload}</span>
            <strong>${strings.emptyTitle}</strong>
            <span>${strings.emptyText}</span>
          </div>`
    }

    return `
    <div class="runtimes-stack mods-page${dropping ? ' mods-dropping' : ''}">
      <section class="runtimes-header-bar">
        <div class="runtimes-summary">
          <div class="runtimes-summary-top">
            <span class="card-title">${strings.title}</span>
            <span class="readiness-pill"><span class="dot ${list && !off ? 'ok' : 'warn'}"></span><span>${summary}</span></span>
          </div>
          ${list ? `<div class="runtimes-dir"><span class="runtimes-dir-text" title="${esc(list.dir)}" data-no-i18n>${esc(list.dir)}</span></div>` : ''}
        </div>
        <div class="runtimes-top-actions">
          <button type="button" class="btn sm primary" data-action="mods-add" ${lock}>${icons.upload}<span>${strings.addFiles}</span></button>
          <button type="button" class="btn sm" data-action="mods-add-folder" ${lock}>${icons.folder}<span>${strings.addFolder}</span></button>
          <button type="button" class="btn sm" data-action="mods-folder" ${list ? '' : 'disabled'}>${icons.folder}<span>${strings.openFolder}</span></button>
          <button type="button" class="btn sm" data-action="mods-refresh">${icons.refresh}<span>${strings.refresh}</span></button>
          <button type="button" class="btn sm" data-action="${list?.allOff ? 'mods-all-on' : 'mods-all-off'}" ${lock}>${list?.allOff ? strings.turnBackOn : strings.turnAllOff}</button>
        </div>
      </section>
      ${renderCallouts()}
      <section class="card" aria-label="${strings.listLabel}">${rows}</section>
      ${dropping ? `<div class="mods-drop" aria-hidden="true"><span>${strings.dropTitle}</span></div>` : ''}
    </div>`
  }

  async function refresh(): Promise<void> {
    const mine = ++request
    try {
      const next = await invoke<ModList>('list_mods', { config: host.config() })
      if (mine !== request) return
      list = next
      failed = undefined
    } catch (error) {
      if (mine !== request) return
      list = undefined
      failed = String(error)
    }
    redraw()
  }

  /** Runs one command that changes the folder. Undefined after a failure. */
  async function run<T>(command: string, args: Record<string, unknown>, listOf: (result: T) => ModList): Promise<T | undefined> {
    if (busy) {
      host.notice(strings.busy, true)
      return undefined
    }
    busy = true
    const mine = ++request
    let result: T | undefined
    try {
      result = await invoke<T>(command, { config: host.config(), ...args })
      if (mine === request) {
        list = listOf(result)
        failed = undefined
      }
    } catch (error) {
      host.notice(error, true)
    }
    busy = false
    installing = false
    // Read the folder again after a failure, or when a refresh started meanwhile
    // may have seen it half changed.
    if (result === undefined || mine !== request) await refresh()
    redraw()
    return result
  }

  const change = (command: string, args: Record<string, unknown>) =>
    run<ModList>(command, args, next => next)

  async function install(sources: string[], overwrite = false): Promise<void> {
    if (!sources.length) return
    if (locked()) {
      host.notice(busy ? strings.busy : strings.cannotDrop, true)
      return
    }
    pending = undefined
    notes = []
    installing = true
    const work = run<InstallReport>('install_mods', { sources, overwrite }, report => report.list)
    redraw()
    const report = await work
    if (!report) return
    notes = report.notes
    if (report.conflicts.length) pending = { sources, conflicts: report.conflicts }
    else if (report.installed.length) host.notice(fill(strings.added, report.installed.join(', ')))
    else host.notice(strings.nothingAdded)
    redraw()
  }

  async function pick(directory: boolean): Promise<void> {
    const chosen = await open(directory
      ? { title: strings.pickFolder, directory: true, multiple: false }
      : {
          title: strings.pickFiles,
          directory: false,
          multiple: true,
          filters: [
            { name: strings.filterMods, extensions: MOD_FILES },
            { name: strings.filterAll, extensions: [...MOD_FILES, ...SETTINGS_FILES] },
          ],
        })
    if (chosen) await install(Array.isArray(chosen) ? chosen : [chosen])
  }

  function setDropping(next: boolean): void {
    if (dropping === next) return
    dropping = next
    redraw()
  }

  // The window reports files dragged over it with their full paths. Other
  // pages ignore them.
  void getCurrentWebview().onDragDropEvent(({ payload }) => {
    if (payload.type === 'enter') {
      setDropping(host.visible() && payload.paths.length > 0 && !locked())
    } else if (payload.type === 'leave') {
      setDropping(false)
    } else if (payload.type === 'drop') {
      setDropping(false)
      if (host.visible()) void install(payload.paths)
    }
  }).catch(error => console.warn('Drag and drop is not available', error))

  return {
    render,
    refresh,
    opened() {
      pending = undefined
      notes = []
      dropping = false
      void refresh()
    },
    reset() {
      list = undefined
      failed = undefined
      pending = undefined
      notes = []
      request++
      if (host.visible()) void refresh()
    },
    async action(name) {
      switch (name) {
        case 'mods-add':
          await pick(false)
          return true
        case 'mods-add-folder':
          await pick(true)
          return true
        case 'mods-replace':
          if (pending) await install(pending.sources, true)
          return true
        case 'mods-replace-cancel':
          pending = undefined
          redraw()
          return true
        case 'mods-notes-dismiss':
          notes = []
          redraw()
          return true
        case 'mods-folder':
          await invoke('open_mods_folder', { config: host.config() })
          return true
        case 'mods-refresh':
          await refresh()
          return true
        case 'mods-all-off':
        case 'mods-all-on':
          await change('set_mods_off', { off: name === 'mods-all-off' })
          return true
        default:
          return false
      }
    },
    async click(button) {
      const { modMove, modPosition, modRemove } = button.dataset
      if (modMove) {
        await change('move_mod', { name: modMove, position: Number(modPosition) })
        return true
      }
      if (modRemove) {
        if (await change('remove_mod', { name: modRemove })) host.notice(fill(strings.removed, modRemove))
        return true
      }
      return false
    },
    change(input) {
      const name = input.dataset.modToggle
      if (!name) return false
      void change('set_mod_enabled', { name, enabled: (input as HTMLInputElement).checked })
      return true
    },
  }
}
