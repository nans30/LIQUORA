import { useEffect, useRef, useState } from "react";

export type GamepadAction =
  | "left"
  | "right"
  | "up"
  | "down"
  | "confirm"
  | "back"
  | "prev-tab"
  | "next-tab"
  | "toggle-big-picture";

interface UseGamepadOptions {
  onAction: (action: GamepadAction) => void;
}

export function useGamepadNavigation({ onAction }: UseGamepadOptions) {
  const [connectedCount, setConnectedCount] = useState(0);
  const [controllerName, setControllerName] = useState<string | null>(null);
  const onActionRef = useRef(onAction);
  onActionRef.current = onAction;

  useEffect(() => {
    if (typeof navigator === "undefined" || !("getGamepads" in navigator)) {
      return;
    }

    let rafId: number | null = null;
    let lastDirAt = 0;
    const prevPressed = new Set<number>();

    const refreshConnected = () => {
      const pads = Array.from(navigator.getGamepads?.() ?? []).filter(
        (p): p is Gamepad => Boolean(p && p.connected),
      );
      setConnectedCount(pads.length);
      setControllerName(pads[0]?.id ?? null);
      return pads.length > 0;
    };

    const poll = (now: number) => {
      const pads = Array.from(navigator.getGamepads?.() ?? []).filter(
        (p): p is Gamepad => Boolean(p && p.connected),
      );
      if (pads.length === 0) {
        rafId = null;
        return;
      }

      const pad = pads[0];
      const checkBtn = (idx: number, action: GamepadAction) => {
        const down = Boolean(pad.buttons[idx]?.pressed);
        if (down && !prevPressed.has(idx)) {
          prevPressed.add(idx);
          onActionRef.current(action);
        } else if (!down && prevPressed.has(idx)) {
          prevPressed.delete(idx);
        }
      };

      checkBtn(0, "confirm"); // A / Cross
      checkBtn(1, "back"); // B / Circle
      checkBtn(4, "prev-tab"); // LB / L1
      checkBtn(5, "next-tab"); // RB / R1
      checkBtn(9, "toggle-big-picture"); // Start / Options

      // D-pad + Left stick with repeat debounce
      const axisX = pad.axes[0] ?? 0;
      const axisY = pad.axes[1] ?? 0;
      const left = Boolean(pad.buttons[14]?.pressed) || axisX < -0.55;
      const right = Boolean(pad.buttons[15]?.pressed) || axisX > 0.55;
      const up = Boolean(pad.buttons[12]?.pressed) || axisY < -0.55;
      const down = Boolean(pad.buttons[13]?.pressed) || axisY > 0.55;

      if (now - lastDirAt > 180) {
        if (left) {
          lastDirAt = now;
          onActionRef.current("left");
        } else if (right) {
          lastDirAt = now;
          onActionRef.current("right");
        } else if (up) {
          lastDirAt = now;
          onActionRef.current("up");
        } else if (down) {
          lastDirAt = now;
          onActionRef.current("down");
        }
      }

      rafId = window.requestAnimationFrame(poll);
    };

    const startLoopIfConnected = () => {
      if (refreshConnected() && rafId === null) {
        rafId = window.requestAnimationFrame(poll);
      }
    };

    const handleConnect = () => startLoopIfConnected();
    const handleDisconnect = () => {
      if (!refreshConnected() && rafId !== null) {
        window.cancelAnimationFrame(rafId);
        rafId = null;
      }
    };

    window.addEventListener("gamepadconnected", handleConnect);
    window.addEventListener("gamepaddisconnected", handleDisconnect);
    startLoopIfConnected();

    return () => {
      window.removeEventListener("gamepadconnected", handleConnect);
      window.removeEventListener("gamepaddisconnected", handleDisconnect);
      if (rafId !== null) window.cancelAnimationFrame(rafId);
    };
  }, []);

  return { connectedCount, controllerName };
}
