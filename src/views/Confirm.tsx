import { useState } from "react";
import { Flame, LogOut } from "lucide-react";

import { api } from "../api";
import { fill, dict } from "../i18n";
import { useAutoHeight, useEscape } from "../hooks";
import type { Snapshot } from "../types";

export function ConfirmView({
  snapshot,
  kind,
}: {
  snapshot: Snapshot;
  kind: "quit" | "release";
}) {
  const lang = snapshot.language;
  const t = dict(lang);
  const rootRef = useAutoHeight<HTMLDivElement>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEscape(() => {
    void api.closeSelf();
  });

  const count = snapshot.activeCount;
  const manual = snapshot.manual ? 1 : 0;
  const title = kind === "quit" ? t.quitTitle : t.releaseTitle;
  const text =
    kind === "quit" ? fill(t.quitText, { count }) : fill(t.releaseText, { count });

  async function confirm() {
    setBusy(true);
    setError(null);
    try {
      if (kind === "quit") {
        await api.quitConfirm();
      } else {
        await api.releaseAll();
        await api.closeSelf();
      }
    } catch {
      setError(t.errorGeneric);
      setBusy(false);
    }
  }

  return (
    <div className="confirm-root" ref={rootRef}>
      <div className="confirm-top" data-tauri-drag-region />

      <div className="modal" role="alertdialog" aria-label={title}>
        <div className="modal__head">
          <div
            className={`modal__icon${kind === "quit" ? " modal__icon--danger" : ""}`}
            aria-hidden="true"
          >
            {kind === "quit" ? <LogOut /> : <Flame />}
          </div>
          <div>
            <div className="modal__title">{title}</div>
            <div className="modal__text">{text}</div>
          </div>
        </div>

        <div className="modal__summary">
          <div className="modal__summary-row">
            <span>{t.summaryHolding}</span>
            <strong>{fill(t.summaryUnitTasks, { count })}</strong>
          </div>
          <div className="modal__summary-row">
            <span>{t.summaryManual}</span>
            <strong>{fill(t.summaryUnitManual, { count: manual })}</strong>
          </div>
          <div className="modal__summary-row">
            <span>
              {kind === "quit" ? t.summaryAfterQuit : t.summaryAfterRelease}
            </span>
            <strong>{t.summaryCanSleep}</strong>
          </div>
        </div>

        {error && <div className="inline-error">{error}</div>}

        <div className="modal__actions">
          <button
            className="btn btn--secondary"
            type="button"
            disabled={busy}
            onClick={() => {
              void api.closeSelf();
            }}
          >
            {t.cancel}
          </button>
          <button
            className="btn btn--danger-solid"
            type="button"
            disabled={busy}
            onClick={() => {
              void confirm();
            }}
          >
            {kind === "quit" ? t.quitConfirmAction : t.releaseConfirmAction}
          </button>
        </div>
      </div>
    </div>
  );
}
