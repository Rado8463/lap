export type ShortcutPlatform = 'mac' | 'windows' | 'linux';

export type ShortcutContext =
  | 'global'
  | 'content'
  | 'media-viewer'
  | 'image-viewer'
  | 'standalone'
  | 'settings'
  | 'album-list'
  | 'album-folder'
  | 'tag-dialog'
  | 'map';

export type ShortcutActionId =
  | 'app.sidebar.toggle'
  | 'app.scale.increase'
  | 'app.scale.decrease'
  | 'app.scale.reset'
  | 'app.preferences'
  | 'app.search'
  | 'nav.prevFolder'
  | 'nav.nextFolder'
  | 'nav.library'
  | 'nav.albums'
  | 'file.openNewWindow'
  | 'file.openExternalApp'
  | 'file.editImage'
  | 'file.copy'
  | 'file.copyPath'
  | 'file.paste'
  | 'file.selectAll'
  | 'file.selectNone'
  | 'file.invertSelection'
  | 'file.rename'
  | 'file.moveTo'
  | 'file.trash'
  | 'file.deletePermanently'
  | 'file.reveal'
  | 'file.revealUpscaled'
  | 'file.searchSimilar'
  | 'meta.favorite'
  | 'meta.rating.clear'
  | 'meta.rating.one'
  | 'meta.rating.two'
  | 'meta.rating.three'
  | 'meta.rating.four'
  | 'meta.rating.five'
  | 'meta.culling.pick'
  | 'meta.culling.reject'
  | 'meta.culling.unreviewed'
  | 'meta.tag'
  | 'meta.collection'
  | 'meta.edit'
  | 'meta.rotate'
  | 'meta.rotateCounterclockwise'
  | 'meta.info'
  | 'view.quickPreview'
  | 'view.togglePlayback'
  | 'view.openSettings'
  | 'view.openGrid'
  | 'view.close'
  | 'view.closeEnter'
  | 'view.next'
  | 'view.previous'
  | 'view.first'
  | 'view.last'
  | 'view.pageUp'
  | 'view.pageDown'
  | 'view.zoomIn'
  | 'view.zoomOut'
  | 'view.zoomInDirectional'
  | 'view.zoomOutDirectional'
  | 'view.zoomFit'
  | 'view.zoomSet'
  | 'view.zoomFitWidth'
  | 'view.zoomFitScreen'
  | 'view.zoomActual'
  | 'view.infoTip'
  | 'view.loadTiming'
  | 'view.saveViewport'
  | 'view.clearViewport'
  | 'view.zoomLock'
  | 'view.viewportLock'
  | 'view.viewportLockCarry'
  | 'view.viewportLockMode'
  | 'view.cyclePanBeyondEdges'
  | 'view.toggleBars'
  | 'view.toggleBarsLayout'
  | 'view.findFile'
  | 'file.convertToJpeg'
  | 'view.moveItemLeft'
  | 'view.moveItemRight'
  | 'view.moveItemUp'
  | 'view.moveItemDown'
  | 'view.cycleRawPreview'
  | 'view.toggleAfAreas'
  | 'view.upscale'
  | 'view.upscalePrev'
  | 'view.upscaleNext'
  | 'view.toggleFullscreen'
  | 'view.cycleBackground'
  | 'view.backgroundTheme'
  | 'view.backgroundBlack'
  | 'view.backgroundDarkGray'
  | 'view.backgroundMediumGray'
  | 'view.backgroundLightGray'
  | 'view.backgroundWhite'
  | 'view.togglePane'
  | 'view.panLeft'
  | 'view.panRight'
  | 'view.panUp'
  | 'view.panDown';

export type ShortcutModifier = 'ctrl' | 'meta' | 'alt' | 'shift' | 'cmdOrCtrl';

type ShortcutLabel = string | Partial<Record<ShortcutPlatform, string>> & { default?: string };

export interface ShortcutBinding {
  key?: string;
  code?: string;
  modifiers?: readonly ShortcutModifier[];
  platforms?: readonly ShortcutPlatform[];
  allowShift?: boolean;
  label: ShortcutLabel;
}

export interface ShortcutDefinition {
  id: ShortcutActionId;
  contexts: readonly ShortcutContext[];
  defaultBindings: readonly ShortcutBinding[];
  readonly?: boolean;
}

export interface ShortcutEventLike {
  key: string;
  code?: string;
  altKey?: boolean;
  ctrlKey?: boolean;
  metaKey?: boolean;
  shiftKey?: boolean;
}

export const VIEW_BACKGROUND_SHORTCUTS = [
  { actionId: 'view.backgroundTheme', value: 0 },
  { actionId: 'view.backgroundBlack', value: 1 },
  { actionId: 'view.backgroundDarkGray', value: 2 },
  { actionId: 'view.backgroundMediumGray', value: 3 },
  { actionId: 'view.backgroundLightGray', value: 4 },
  { actionId: 'view.backgroundWhite', value: 5 },
] as const satisfies ReadonlyArray<{ actionId: ShortcutActionId; value: number }>;

export const DEFAULT_PLATFORM: ShortcutPlatform = (() => {
  if (typeof navigator === 'undefined') return 'windows';
  const platform = `${navigator.platform || ''} ${navigator.userAgent || ''}`;
  if (/mac/i.test(platform)) return 'mac';
  if (/linux|x11/i.test(platform)) return 'linux';
  return 'windows';
})();

export const SHORTCUTS: readonly ShortcutDefinition[] = [
  {
    id: 'app.sidebar.toggle',
    contexts: ['global'],
    defaultBindings: [
      { code: 'KeyB', modifiers: ['cmdOrCtrl'], allowShift: true, label: { mac: '⌘B', windows: 'Ctrl+B', linux: 'Ctrl+B' } },
    ],
  },
  {
    id: 'app.scale.increase',
    contexts: ['global'],
    defaultBindings: [
      { key: '=', modifiers: ['cmdOrCtrl'], label: { mac: '⌘=', windows: 'Ctrl+=', linux: 'Ctrl+=' } },
      { key: '+', modifiers: ['cmdOrCtrl'], allowShift: true, label: { mac: '⌘+', windows: 'Ctrl++', linux: 'Ctrl++' } },
      { code: 'NumpadAdd', modifiers: ['cmdOrCtrl'], label: { mac: '⌘+', windows: 'Ctrl++', linux: 'Ctrl++' } },
    ],
  },
  {
    id: 'app.scale.decrease',
    contexts: ['global'],
    defaultBindings: [
      { key: '-', modifiers: ['cmdOrCtrl'], label: { mac: '⌘-', windows: 'Ctrl+-', linux: 'Ctrl+-' } },
      { key: '_', modifiers: ['cmdOrCtrl', 'shift'], label: { mac: '⌘-', windows: 'Ctrl+-', linux: 'Ctrl+-' } },
      { code: 'NumpadSubtract', modifiers: ['cmdOrCtrl'], label: { mac: '⌘-', windows: 'Ctrl+-', linux: 'Ctrl+-' } },
    ],
  },
  {
    id: 'app.scale.reset',
    contexts: ['global'],
    defaultBindings: [
      { key: '0', modifiers: ['cmdOrCtrl'], label: { mac: '⌘0', windows: 'Ctrl+0', linux: 'Ctrl+0' } },
      { code: 'Numpad0', modifiers: ['cmdOrCtrl'], label: { mac: '⌘0', windows: 'Ctrl+0', linux: 'Ctrl+0' } },
    ],
  },
  {
    id: 'app.preferences',
    contexts: ['global'],
    defaultBindings: [
      { code: 'Comma', modifiers: ['cmdOrCtrl'], label: { mac: '⌘,', windows: 'Ctrl+,', linux: 'Ctrl+,' } },
    ],
  },
  {
    id: 'app.search',
    contexts: ['global'],
    defaultBindings: [
      { code: 'Slash', modifiers: ['cmdOrCtrl'], allowShift: true, label: { mac: '⌘/', windows: 'Ctrl+/', linux: 'Ctrl+/' } },
    ],
  },
  {
    id: 'nav.prevFolder',
    contexts: ['content'],
    defaultBindings: [{ key: 'BrowserBack', label: 'Browser Back' }],
  },
  {
    id: 'nav.nextFolder',
    contexts: ['content'],
    defaultBindings: [{ key: 'BrowserForward', label: 'Browser Forward' }],
  },
  {
    id: 'nav.library',
    contexts: ['content'],
    defaultBindings: [{ code: 'KeyQ', label: 'Q' }],
  },
  {
    id: 'nav.albums',
    contexts: ['content'],
    defaultBindings: [{ code: 'KeyA', label: 'A' }],
  },
  {
    id: 'file.openNewWindow',
    contexts: ['content'],
    defaultBindings: [
      { key: 'Enter', modifiers: ['cmdOrCtrl'], allowShift: true, label: { mac: '⌘⏎', windows: 'Ctrl+Enter', linux: 'Ctrl+Enter' } },
      { key: 'Enter', platforms: ['windows', 'linux'], label: { windows: 'Enter', linux: 'Enter' } },
    ],
  },
  {
    id: 'file.openExternalApp',
    contexts: ['content'],
    defaultBindings: [
      { code: 'KeyE', modifiers: ['cmdOrCtrl', 'shift'], label: { mac: '⇧⌘E', windows: 'Ctrl+Shift+E', linux: 'Ctrl+Shift+E' } },
      { code: 'KeyX', modifiers: ['cmdOrCtrl', 'shift'], label: { mac: '⇧⌘X', windows: 'Ctrl+Shift+X', linux: 'Ctrl+Shift+X' } },
    ],
  },
  {
    id: 'file.editImage',
    contexts: ['content'],
    defaultBindings: [
      { code: 'KeyE', modifiers: ['cmdOrCtrl'], label: { mac: '⌘E', windows: 'Ctrl+E', linux: 'Ctrl+E' } },
    ],
  },
  {
    id: 'file.copyPath',
    contexts: ['content', 'image-viewer'],
    defaultBindings: [
      { code: 'KeyC', modifiers: ['meta', 'alt'], platforms: ['mac'], label: '⌥⌘C' },
      { code: 'KeyC', modifiers: ['ctrl', 'shift'], platforms: ['windows', 'linux'], label: 'Ctrl+Shift+C' },
    ],
  },
  {
    id: 'file.copy',
    contexts: ['content'],
    defaultBindings: [
      { code: 'KeyC', modifiers: ['meta'], platforms: ['mac'], allowShift: true, label: '⌘C' },
      { code: 'KeyC', modifiers: ['ctrl'], platforms: ['windows', 'linux'], label: 'Ctrl+C' },
    ],
  },
  {
    id: 'file.paste',
    contexts: ['content', 'album-list', 'album-folder'],
    defaultBindings: [
      { code: 'KeyV', modifiers: ['cmdOrCtrl'], label: { mac: '⌘V', windows: 'Ctrl+V', linux: 'Ctrl+V' } },
    ],
  },
  {
    id: 'file.selectAll',
    contexts: ['content'],
    defaultBindings: [
      { code: 'KeyA', modifiers: ['cmdOrCtrl'], label: { mac: '⌘A', windows: 'Ctrl+A', linux: 'Ctrl+A' } },
    ],
  },
  {
    id: 'file.selectNone',
    contexts: ['content'],
    defaultBindings: [
      { code: 'KeyD', modifiers: ['cmdOrCtrl'], label: { mac: '⌘D', windows: 'Ctrl+D', linux: 'Ctrl+D' } },
    ],
  },
  {
    id: 'file.invertSelection',
    contexts: ['content'],
    defaultBindings: [
      { code: 'KeyI', modifiers: ['cmdOrCtrl'], label: { mac: '⌘I', windows: 'Ctrl+I', linux: 'Ctrl+I' } },
    ],
  },
  {
    id: 'file.rename',
    contexts: ['content'],
    defaultBindings: [
      { key: 'Enter', platforms: ['mac'], allowShift: true, label: { mac: '⏎' } },
      { key: 'F2', platforms: ['windows', 'linux'], allowShift: true, label: { windows: 'F2', linux: 'F2' } },
    ],
  },
  {
    id: 'file.moveTo',
    contexts: ['content'],
    defaultBindings: [{ code: 'KeyM', modifiers: ['cmdOrCtrl', 'shift'], label: { mac: '⇧⌘M', windows: 'Ctrl+Shift+M', linux: 'Ctrl+Shift+M' } }],
  },
  {
    id: 'file.trash',
    contexts: ['content'],
    defaultBindings: [
      { key: 'Backspace', modifiers: ['meta'], platforms: ['mac'], label: { mac: '⌘⌫' } },
      { key: 'Delete', label: { mac: '⌦', windows: 'Del', linux: 'Del' } },
    ],
  },
  {
    id: 'file.deletePermanently',
    contexts: ['content'],
    defaultBindings: [
      { key: 'Backspace', modifiers: ['meta', 'alt'], platforms: ['mac'], label: { mac: '⌘⌥⌫' } },
      { key: 'Delete', modifiers: ['shift'], platforms: ['windows', 'linux'], label: { windows: 'Shift+Del', linux: 'Shift+Del' } },
    ],
  },
  {
    id: 'file.reveal',
    contexts: ['content'],
    defaultBindings: [
      { code: 'KeyR', modifiers: ['cmdOrCtrl'], label: { mac: '⌘R', windows: 'Ctrl+R', linux: 'Ctrl+R' } },
    ],
  },
  {
    id: 'file.revealUpscaled',
    contexts: ['content'],
    defaultBindings: [
      { code: 'KeyR', modifiers: ['cmdOrCtrl', 'shift'], label: { mac: '⇧⌘R', windows: 'Ctrl+Shift+R', linux: 'Ctrl+Shift+R' } },
    ],
  },
  {
    id: 'file.searchSimilar',
    contexts: ['content'],
    defaultBindings: [],
  },
  {
    id: 'view.toggleBars',
    contexts: ['content'],
    defaultBindings: [{ code: 'KeyS', label: 'S' }],
  },
  {
    id: 'view.toggleBarsLayout',
    contexts: ['content'],
    defaultBindings: [{ code: 'KeyS', modifiers: ['alt'], label: { mac: '⌥S', windows: 'Alt+S', linux: 'Alt+S' } }],
  },
  {
    id: 'view.moveItemLeft',
    contexts: ['content'],
    defaultBindings: [{ key: 'ArrowLeft', modifiers: ['alt'], label: { mac: '⌥←', windows: 'Alt+←', linux: 'Alt+←' } }],
  },
  {
    id: 'view.moveItemRight',
    contexts: ['content'],
    defaultBindings: [{ key: 'ArrowRight', modifiers: ['alt'], label: { mac: '⌥→', windows: 'Alt+→', linux: 'Alt+→' } }],
  },
  {
    id: 'view.moveItemUp',
    contexts: ['content'],
    defaultBindings: [{ key: 'ArrowUp', modifiers: ['alt'], label: { mac: '⌥↑', windows: 'Alt+↑', linux: 'Alt+↑' } }],
  },
  {
    id: 'view.moveItemDown',
    contexts: ['content'],
    defaultBindings: [{ key: 'ArrowDown', modifiers: ['alt'], label: { mac: '⌥↓', windows: 'Alt+↓', linux: 'Alt+↓' } }],
  },
  {
    id: 'file.convertToJpeg',
    contexts: ['content'],
    defaultBindings: [{ code: 'KeyF', modifiers: ['ctrl', 'shift'], platforms: ['windows', 'linux'], label: 'Ctrl+Shift+F' }],
  },
  {
    id: 'view.findFile',
    contexts: ['content'],
    defaultBindings: [{ code: 'KeyF', modifiers: ['ctrl'], platforms: ['windows', 'linux'], label: 'Ctrl+F' }],
  },
  {
    id: 'meta.favorite',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyF', allowShift: true, label: 'F' }],
  },
  {
    id: 'meta.rating.clear',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [
      { key: '0', label: '0' },
      { code: 'Digit0', modifiers: ['shift'], label: { mac: '⇧0', windows: 'Shift+0', linux: 'Shift+0' } },
    ],
  },
  {
    id: 'meta.rating.one',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [
      { key: '1', label: '1' },
      { code: 'Digit1', modifiers: ['shift'], label: { mac: '⇧1', windows: 'Shift+1', linux: 'Shift+1' } },
    ],
  },
  {
    id: 'meta.rating.two',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [
      { key: '2', label: '2' },
      { code: 'Digit2', modifiers: ['shift'], label: { mac: '⇧2', windows: 'Shift+2', linux: 'Shift+2' } },
    ],
  },
  {
    id: 'meta.rating.three',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [
      { key: '3', label: '3' },
      { code: 'Digit3', modifiers: ['shift'], label: { mac: '⇧3', windows: 'Shift+3', linux: 'Shift+3' } },
    ],
  },
  {
    id: 'meta.rating.four',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [
      { key: '4', label: '4' },
      { code: 'Digit4', modifiers: ['shift'], label: { mac: '⇧4', windows: 'Shift+4', linux: 'Shift+4' } },
    ],
  },
  {
    id: 'meta.rating.five',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [
      { key: '5', label: '5' },
      { code: 'Digit5', modifiers: ['shift'], label: { mac: '⇧5', windows: 'Shift+5', linux: 'Shift+5' } },
    ],
  },
  {
    id: 'meta.culling.pick',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyP', allowShift: true, label: 'P' }],
  },
  {
    id: 'meta.culling.reject',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyU', allowShift: true, label: 'U' }], // toggles Rejected
  },
  {
    id: 'meta.culling.unreviewed',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [],
  },
  {
    id: 'meta.tag',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyT', allowShift: true, label: 'T' }],
  },
  {
    id: 'meta.collection',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyB', label: 'B' }],
  },
  {
    id: 'meta.edit',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyM', label: 'M' }],
  },
  {
    id: 'meta.rotate',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyR', label: 'R' }],
  },
  {
    id: 'meta.rotateCounterclockwise',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyR', modifiers: ['shift'], label: { mac: '⇧R', windows: 'Shift+R', linux: 'Shift+R' } }],
  },
  {
    id: 'meta.info',
    contexts: ['content', 'media-viewer'],
    defaultBindings: [
      { code: 'KeyI', modifiers: ['alt'], label: { mac: '⌥I', windows: 'Alt+I', linux: 'Alt+I' } },
    ],
  },
  {
    id: 'view.quickPreview',
    contexts: ['content'],
    defaultBindings: [
      { key: ' ', label: 'Space' },
      { key: 'Space', label: 'Space' },
    ],
  },
  {
    // Standalone viewer only: thumbnails of the opened folder (Enter opens them as well; handled in ImageViewer).
    id: 'view.openGrid',
    contexts: ['standalone'],
    defaultBindings: [{ code: 'KeyT', allowShift: true, label: 'T' }],
  },
  {
    // Image viewer windows (the standalone viewer has no other way to reach Settings).
    id: 'view.openSettings',
    contexts: ['image-viewer'],
    defaultBindings: [
      { code: 'Comma', modifiers: ['cmdOrCtrl'], label: { mac: '⌘,', windows: 'Ctrl+,', linux: 'Ctrl+,' } },
      { key: 'F10', platforms: ['windows', 'linux'], label: 'F10' },
    ],
  },
  {
    id: 'view.close',
    contexts: ['content', 'image-viewer', 'settings'],
    defaultBindings: [{ key: 'Escape', label: 'Esc' }],
  },
  {
    id: 'view.closeEnter',
    contexts: ['image-viewer'],
    defaultBindings: [{ key: 'Enter', label: 'Enter' }],
  },
  {
    id: 'view.togglePlayback',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ key: ' ', label: 'Space' }, { key: 'Space', label: 'Space' }],
  },
  {
    id: 'view.next',
    contexts: ['content', 'image-viewer', 'album-list', 'album-folder'],
    defaultBindings: [{ key: 'ArrowRight', label: '→' }],
  },
  {
    id: 'view.previous',
    contexts: ['content', 'image-viewer', 'album-list', 'album-folder'],
    defaultBindings: [{ key: 'ArrowLeft', label: '←' }],
  },
  {
    id: 'view.first',
    contexts: ['content', 'image-viewer'],
    defaultBindings: [
      { key: 'ArrowUp', modifiers: ['meta'], platforms: ['mac'], label: { mac: '⌘↑' } },
      { key: 'Home', platforms: ['windows', 'linux'], label: { windows: 'Home', linux: 'Home' } },
    ],
  },
  {
    id: 'view.last',
    contexts: ['content', 'image-viewer'],
    defaultBindings: [
      { key: 'ArrowDown', modifiers: ['meta'], platforms: ['mac'], label: { mac: '⌘↓' } },
      { key: 'End', platforms: ['windows', 'linux'], label: { windows: 'End', linux: 'End' } },
    ],
  },
  {
    id: 'view.pageUp',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ key: 'PageUp', label: { mac: 'Fn↑', windows: 'PgUp', linux: 'PgUp' } }],
  },
  {
    id: 'view.pageDown',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ key: 'PageDown', label: { mac: 'Fn↓', windows: 'PgDn', linux: 'PgDn' } }],
  },
  {
    id: 'view.zoomIn',
    contexts: ['content', 'media-viewer', 'image-viewer', 'map'],
    defaultBindings: [{ key: '=', label: '=' }],
  },
  {
    id: 'view.zoomOut',
    contexts: ['content', 'media-viewer', 'image-viewer', 'map'],
    defaultBindings: [{ key: '-', label: '-' }],
  },
  {
    id: 'view.zoomInDirectional',
    contexts: ['image-viewer'],
    defaultBindings: [],
  },
  {
    id: 'view.zoomOutDirectional',
    contexts: ['image-viewer'],
    defaultBindings: [],
  },
  // Arrow keys move a zoomed photo (only along an axis where it is bigger than the window); Shift moves faster.
  // Left/right keep paging through photos while the whole photo is visible.
  {
    id: 'view.panLeft',
    contexts: ['image-viewer'],
    defaultBindings: [{ key: 'ArrowLeft', allowShift: true, label: '←' }],
  },
  {
    id: 'view.panRight',
    contexts: ['image-viewer'],
    defaultBindings: [{ key: 'ArrowRight', allowShift: true, label: '→' }],
  },
  {
    id: 'view.panUp',
    contexts: ['image-viewer'],
    defaultBindings: [{ key: 'ArrowUp', allowShift: true, label: '↑' }],
  },
  {
    id: 'view.panDown',
    contexts: ['image-viewer'],
    defaultBindings: [{ key: 'ArrowDown', allowShift: true, label: '↓' }],
  },
  {
    id: 'view.zoomFit',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [],
  },
  {
    id: 'view.zoomSet',
    contexts: ['image-viewer'],
    defaultBindings: [{ code: 'KeyZ', label: 'Z' }],
  },
  {
    id: 'view.zoomFitScreen',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'Digit0', modifiers: ['alt'], label: { mac: '⌥0', windows: 'Alt+0', linux: 'Alt+0' } }],
  },
  {
    id: 'view.zoomActual',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'Digit1', modifiers: ['alt'], label: { mac: '⌥1', windows: 'Alt+1', linux: 'Alt+1' } }],
  },
  {
    id: 'view.infoTip',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyI', label: 'I' }],
  },
  {
    id: 'view.loadTiming',
    contexts: ['media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyD', label: 'D' }],
  },
  {
    id: 'view.zoomFitWidth',
    contexts: ['image-viewer'],
    defaultBindings: [{ code: 'KeyW', label: 'W' }],
  },
  {
    id: 'view.saveViewport',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyV', label: 'V' }],
  },
  {
    id: 'view.clearViewport',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyV', modifiers: ['shift'], label: { mac: '⇧V', windows: 'Shift+V', linux: 'Shift+V' } }],
  },
  {
    id: 'view.cyclePanBeyondEdges',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyX', label: 'X' }],
  },
  {
    id: 'view.zoomLock',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyK', modifiers: ['ctrl'], label: 'Ctrl+K' }],
  },
  {
    id: 'view.viewportLock',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyL', modifiers: ['ctrl'], label: 'Ctrl+L' }],
  },
  {
    id: 'view.viewportLockCarry',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyL', modifiers: ['ctrl', 'shift'], label: 'Ctrl+Shift+L' }],
  },
  {
    id: 'view.viewportLockMode',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyK', modifiers: ['ctrl', 'shift'], label: 'Ctrl+Shift+K' }],
  },
  {
    id: 'view.cycleRawPreview',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyR', modifiers: ['alt'], label: { mac: '⌥R', windows: 'Alt+R', linux: 'Alt+R' } }],
  },
  {
    id: 'view.toggleFullscreen',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [
      { code: 'KeyF', modifiers: ['ctrl', 'meta'], platforms: ['mac'], label: '⌃⌘F' },
      { key: 'F11', platforms: ['windows', 'linux'], label: 'F11' },
    ],
  },
  {
    id: 'view.upscale',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyU', modifiers: ['alt'], label: { mac: '⌥U', windows: 'Alt+U', linux: 'Alt+U' } }],
  },
  {
    id: 'view.upscalePrev',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'BracketLeft', label: '[' }],
  },
  {
    id: 'view.upscaleNext',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'BracketRight', label: ']' }],
  },
  {
    id: 'view.toggleAfAreas',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [{ code: 'KeyA', modifiers: ['alt'], label: { mac: '⌥A', windows: 'Alt+A', linux: 'Alt+A' } }],
  },
  {
    id: 'view.cycleBackground',
    contexts: ['content', 'media-viewer', 'image-viewer'],
    defaultBindings: [
      { code: 'KeyB', modifiers: ['shift'], label: { mac: '⇧B', windows: 'Shift+B', linux: 'Shift+B' } },
    ],
  },
  ...VIEW_BACKGROUND_SHORTCUTS.map(({ actionId }) => ({
    id: actionId,
    contexts: ['content', 'media-viewer', 'image-viewer'] as const,
    defaultBindings: [],
  })),
  {
    id: 'view.togglePane',
    contexts: ['image-viewer'],
    defaultBindings: [{ key: 'Tab', label: 'Tab' }],
  },

] as const;

const shortcutMap = new Map<ShortcutActionId, ShortcutDefinition>(
  SHORTCUTS.map((shortcut) => [shortcut.id, shortcut]),
);

// User-defined bindings (settings.shortcutOverrides) replace the defaults of an action.
let shortcutOverrides: Record<string, ShortcutBinding[]> = {};

export function setShortcutOverrides(map?: Record<string, ShortcutBinding[]> | null): void {
  shortcutOverrides = map && typeof map === 'object' ? map : {};
}

export function getShortcutOverrides(): Record<string, ShortcutBinding[]> {
  return shortcutOverrides;
}

export function getActiveBindings(shortcut: ShortcutDefinition): readonly ShortcutBinding[] {
  const custom = shortcutOverrides[shortcut.id];
  // An explicit empty list means the user removed the shortcut (it stays unassigned).
  return Array.isArray(custom) ? custom : shortcut.defaultBindings;
}

export function getShortcut(actionId: ShortcutActionId): ShortcutDefinition {
  const shortcut = shortcutMap.get(actionId);
  if (!shortcut) {
    throw new Error(`Unknown shortcut action: ${actionId}`);
  }
  return shortcut;
}

export function getShortcutsByContext(context: ShortcutContext): readonly ShortcutDefinition[] {
  return SHORTCUTS.filter((shortcut) => shortcut.contexts.includes(context));
}

export function getShortcutLabels(
  actionId: ShortcutActionId,
  platform: ShortcutPlatform = DEFAULT_PLATFORM,
): string[] {
  return getActiveBindings(getShortcut(actionId))
    .filter((binding) => isBindingAvailableOnPlatform(binding, platform))
    .map((binding) => getBindingLabel(binding, platform));
}

export function getShortcutLabel(
  actionId: ShortcutActionId,
  platform: ShortcutPlatform = DEFAULT_PLATFORM,
): string {
  return getShortcutLabels(actionId, platform)[0] ?? '';
}

export function matchesShortcut(
  actionId: ShortcutActionId,
  event: ShortcutEventLike,
  platform: ShortcutPlatform = DEFAULT_PLATFORM,
): boolean {
  return getActiveBindings(getShortcut(actionId)).some((binding) => matchesBinding(binding, event, platform));
}

export function findShortcutMatches(
  context: ShortcutContext,
  event: ShortcutEventLike,
  platform: ShortcutPlatform = DEFAULT_PLATFORM,
): ShortcutActionId[] {
  return getShortcutsByContext(context)
    .filter((shortcut) => getActiveBindings(shortcut).some((binding) => matchesBinding(binding, event, platform)))
    .map((shortcut) => shortcut.id);
}

export function getShortcutConflicts(
  context: ShortcutContext,
  platform: ShortcutPlatform = DEFAULT_PLATFORM,
): Array<{ signature: string; actions: ShortcutActionId[] }> {
  const actionsBySignature = new Map<string, ShortcutActionId[]>();

  for (const shortcut of getShortcutsByContext(context)) {
    for (const binding of getActiveBindings(shortcut)) {
      if (!isBindingAvailableOnPlatform(binding, platform)) continue;
      for (const signature of getBindingSignatures(binding, platform)) {
        const actions = actionsBySignature.get(signature) ?? [];
        actions.push(shortcut.id);
        actionsBySignature.set(signature, actions);
      }
    }
  }

  return Array.from(actionsBySignature.entries())
    .filter(([, actions]) => actions.length > 1)
    .map(([signature, actions]) => ({ signature, actions }));
}

export function getBindingLabel(
  binding: ShortcutBinding,
  platform: ShortcutPlatform = DEFAULT_PLATFORM,
): string {
  if (typeof binding.label === 'string') return binding.label;
  return binding.label[platform] ?? binding.label.default ?? '';
}

export function getBindingSignature(
  binding: ShortcutBinding,
  platform: ShortcutPlatform = DEFAULT_PLATFORM,
): string {
  return getBindingSignatures(binding, platform)[0];
}

function getBindingSignatures(
  binding: ShortcutBinding,
  platform: ShortcutPlatform = DEFAULT_PLATFORM,
): string[] {
  const modifiers = (binding.modifiers ?? []).map((modifier) =>
    modifier === 'cmdOrCtrl' ? (platform === 'mac' ? 'meta' : 'ctrl') : modifier,
  );
  modifiers.sort();
  const baseSignature = [...modifiers, binding.code ?? '', binding.key ?? ''].join('+');

  if (!binding.allowShift || modifiers.includes('shift')) {
    return [baseSignature];
  }

  const shiftedModifiers = [...modifiers, 'shift'];
  shiftedModifiers.sort();
  return [baseSignature, [...shiftedModifiers, binding.code ?? '', binding.key ?? ''].join('+')];
}

function matchesBinding(
  binding: ShortcutBinding,
  event: ShortcutEventLike,
  platform: ShortcutPlatform,
): boolean {
  if (!isBindingAvailableOnPlatform(binding, platform)) return false;
  if (binding.key && event.key !== binding.key) return false;
  if (binding.code && !matchesKeyCode(binding.code, event)) return false;

  const modifiers = new Set(binding.modifiers ?? []);
  const expectsCtrl = modifiers.has('ctrl') || (modifiers.has('cmdOrCtrl') && platform !== 'mac');
  const expectsMeta = modifiers.has('meta') || (modifiers.has('cmdOrCtrl') && platform === 'mac');

  return Boolean(event.ctrlKey) === expectsCtrl
    && Boolean(event.metaKey) === expectsMeta
    && Boolean(event.altKey) === modifiers.has('alt')
    && (binding.allowShift && !modifiers.has('shift')
      ? true
      : Boolean(event.shiftKey) === modifiers.has('shift'));
}

function isBindingAvailableOnPlatform(binding: ShortcutBinding, platform: ShortcutPlatform): boolean {
  return !binding.platforms || binding.platforms.includes(platform);
}

// Bindings match the character the active layout produces, not the physical
// QWERTY slot of event.code. On AZERTY the key labelled "Q" sits on the
// physical KeyA position, so matching by code made Cmd-Q trigger Select All
// (and swallowed the system quit accelerator); the comma lives on the
// physical Semicolon slot, breaking Cmd-, too. Latin layouts (including
// Dvorak and Colemak) therefore match by character; non-Latin layouts
// (Cyrillic, Greek, ...) fall back to the physical key so shortcuts stay
// reachable when event.key is not an ASCII character. Digits keep physical
// matching because shifted digit slots produce symbols, not digits.
const CODE_CHAR: Record<string, string> = {
  Comma: ',',
  Period: '.',
  Slash: '/',
  Semicolon: ';',
  Quote: "'",
  Backquote: '`',
  Backslash: '\\',
  BracketLeft: '[',
  BracketRight: ']',
  Minus: '-',
  Equal: '=',
};

function matchesKeyCode(code: string, event: ShortcutEventLike): boolean {
  const expected = /^Key([A-Z])$/.exec(code)?.[1]?.toLowerCase() ?? CODE_CHAR[code];
  const key = event.key ?? '';
  if (expected && key.length === 1 && /[\x20-\x7E]/.test(key)) {
    return key.toLowerCase() === expected;
  }
  return event.code === code;
}
