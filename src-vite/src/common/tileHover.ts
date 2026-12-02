// Single source of truth for "which thumbnail is under the cursor".
//
// CSS :hover and pointerleave can both get stuck (pen driven through scripts, fast
// scrolling, the window losing focus mid-move), which leaves several tiles drawn in the
// hovered state at once. Only one tile can be hovered: claiming a new one releases the
// previous one, and a window-level check releases it when the pointer is really elsewhere.
let release: (() => void) | null = null;
let teardown: (() => void) | null = null;

function clear() {
  teardown?.();
  teardown = null;
  const r = release;
  release = null;
  r?.();
}

export function claimTileHover(root: HTMLElement | null, onRelease: () => void) {
  if (release && release !== onRelease) clear();
  release = onRelease;
  if (teardown) return;
  const onMove = (e: PointerEvent) => {
    const target = e.target as Node | null;
    if (!root || !target || !root.contains(target)) clear();
  };
  const onLeaveWindow = () => clear();
  window.addEventListener('pointermove', onMove, true);
  window.addEventListener('blur', onLeaveWindow);
  document.addEventListener('pointerleave', onLeaveWindow);
  teardown = () => {
    window.removeEventListener('pointermove', onMove, true);
    window.removeEventListener('blur', onLeaveWindow);
    document.removeEventListener('pointerleave', onLeaveWindow);
  };
}

export function releaseTileHover(onRelease: () => void) {
  if (release === onRelease) clear();
}
