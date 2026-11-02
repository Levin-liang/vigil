import { useCallback, useEffect, useRef, useState } from "react";

import { api, onStateChanged } from "./api";
import type { Snapshot } from "./types";

export interface SnapshotState {
  snapshot: Snapshot;
  receivedAt: number;
}

export function useSnapshot() {
  const [state, setState] = useState<SnapshotState | null>(null);
  const [failed, setFailed] = useState(false);

  const apply = useCallback((snapshot: Snapshot) => {
    setState({ snapshot, receivedAt: Date.now() });
  }, []);

  const refresh = useCallback(async () => {
    try {
      const snapshot = await api.snapshot();
      apply(snapshot);
      setFailed(false);
    } catch {
      setFailed(true);
    }
  }, [apply]);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | null = null;

    onStateChanged((snapshot) => {
      if (!disposed) {
        apply(snapshot);
      }
    }).then((stop) => {
      if (disposed) {
        stop();
      } else {
        unlisten = stop;
      }
    });

    api
      .snapshot()
      .then((snapshot) => {
        if (!disposed) {
          apply(snapshot);
        }
      })
      .catch(() => {
        if (!disposed) {
          setFailed(true);
        }
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [apply]);

  return { state, failed, refresh };
}

export function useNow(enabled = true): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!enabled) {
      return;
    }
    const id = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(id);
  }, [enabled]);
  return now;
}

export function useAutoHeight<T extends HTMLElement>(enabled = true) {
  const ref = useRef<T>(null);

  useEffect(() => {
    if (!enabled) {
      return;
    }
    const element = ref.current;
    if (!element) {
      return;
    }

    let frame = 0;
    const report = () => {
      window.cancelAnimationFrame(frame);
      frame = window.requestAnimationFrame(() => {
        const height = Math.ceil(element.getBoundingClientRect().height);
        if (height > 0) {
          void api.resizeSelf(height).catch(() => undefined);
        }
      });
    };

    report();
    const observer = new ResizeObserver(report);
    observer.observe(element);
    return () => {
      observer.disconnect();
      window.cancelAnimationFrame(frame);
    };
  }, [enabled]);

  return ref;
}

export function useEscape(handler: () => void) {
  const latest = useRef(handler);
  latest.current = handler;

  useEffect(() => {
    const listener = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        latest.current();
      }
    };
    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, []);
}
