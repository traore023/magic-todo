// Turns key presses into Tauri accelerator strings ("CommandOrControl+Alt+B")
// and back into something readable ("⌘⌥B" on macOS, "Ctrl+Alt+B" elsewhere).

export const isMac = typeof navigator !== "undefined" && /mac/i.test(navigator.platform || navigator.userAgent);

interface KeyLike {
  code: string;
  metaKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
}

function keyName(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code;
  const named: Record<string, string> = {
    Space: "Space",
    Enter: "Enter",
    Tab: "Tab",
    ArrowUp: "Up",
    ArrowDown: "Down",
    ArrowLeft: "Left",
    ArrowRight: "Right",
    Comma: "Comma",
    Period: "Period",
    Slash: "Slash",
    Semicolon: "Semicolon",
    Quote: "Quote",
    BracketLeft: "BracketLeft",
    BracketRight: "BracketRight",
    Backquote: "Backquote",
    Minus: "Minus",
    Equal: "Equal",
  };
  return named[code] ?? null;
}

/** Returns an accelerator, or null while only modifiers are held. */
export function accelFromEvent(e: KeyLike, mac = isMac): string | null {
  const key = keyName(e.code);
  if (!key) return null;
  const mods: string[] = [];
  if (mac) {
    if (e.metaKey) mods.push("CommandOrControl");
    if (e.ctrlKey) mods.push("Control");
  } else if (e.ctrlKey || e.metaKey) {
    mods.push("CommandOrControl");
  }
  if (e.altKey) mods.push("Alt");
  if (e.shiftKey) mods.push("Shift");
  // A global shortcut without modifier would swallow normal typing.
  if (mods.length === 0 && !/^F\d+$/.test(key)) return null;
  return [...mods, key].join("+");
}

export function formatAccel(accel: string, mac = isMac): string {
  if (!accel) return "";
  const parts = accel.split("+");
  if (mac) {
    const sym: Record<string, string> = {
      CommandOrControl: "⌘",
      CmdOrCtrl: "⌘",
      Command: "⌘",
      Control: "⌃",
      Alt: "⌥",
      Option: "⌥",
      Shift: "⇧",
    };
    return parts.map((p) => sym[p] ?? p).join("");
  }
  const word: Record<string, string> = { CommandOrControl: "Ctrl", CmdOrCtrl: "Ctrl", Control: "Ctrl" };
  return parts.map((p) => word[p] ?? p).join("+");
}
