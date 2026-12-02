type KeyPress = Pick<KeyboardEvent, "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">;

/** ⌃⌘S, the macOS shortcut for showing and hiding a sidebar. */
export function isToggleSidebar(press: KeyPress): boolean {
  return (
    press.metaKey &&
    press.ctrlKey &&
    !press.altKey &&
    !press.shiftKey &&
    press.key.toLowerCase() === "s"
  );
}

/** ⌘[, the macOS shortcut for going back. */
export function isBack(press: KeyPress): boolean {
  return press.metaKey && !press.ctrlKey && !press.altKey && !press.shiftKey && press.key === "[";
}
