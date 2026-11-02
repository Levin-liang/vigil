import { useState } from "react";
import { Check, Copy, Flame, RefreshCw } from "lucide-react";

import { api } from "../api";
import { fill, dict } from "../i18n";
import { useEscape } from "../hooks";
import type { Snapshot } from "../types";

export function OnboardingView({
  snapshot,
  refresh,
}: {
  snapshot: Snapshot;
  refresh: () => Promise<void>;
}) {
  const lang = snapshot.language;
  const t = dict(lang);
  const [copied, setCopied] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  useEscape(() => {
    void api.closeSelf();
  });

  const config = JSON.stringify(
    {
      mcpServers: {
        vigil: { command: snapshot.runtime.bridgePath },
      },
    },
    null,
    2,
  );

  async function copy() {
    try {
      await api.copyText(config);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      setCopied(false);
    }
  }

  async function recheck() {
    setRefreshing(true);
    await refresh().catch(() => undefined);
    setRefreshing(false);
  }

  async function finish() {
    await api.completeOnboarding().catch(() => undefined);
    await api.closeSelf();
  }

  const connected = snapshot.sessions.length > 0;

  return (
    <div className="window-shell">
      <div className="onboarding">
        <aside className="onboarding__brand" data-tauri-drag-region>
          <div>
            <div className="onboarding__mark" aria-hidden="true">
              <Flame />
            </div>
            <div className="onboarding__title">{t.brand}</div>
            <div className="onboarding__tagline">{t.tagline}</div>
          </div>
          <div className="onboarding__meta">{t.onboardingMeta}</div>
        </aside>

        <section className="onboarding__steps">
          <div>
            <div className="brand__name-en">{t.onboardingEyebrow}</div>
            <div className="onboarding__heading">{t.onboardingTitle}</div>
            <div className="onboarding__heading-desc">{t.onboardingDesc}</div>
          </div>

          <div className="step">
            <div className="step__index">1</div>
            <div className="step__content">
              <div className="step__header">
                <div className="step__title">{t.step1Title}</div>
                <button
                  className="copy-btn"
                  type="button"
                  onClick={() => {
                    void copy();
                  }}
                >
                  {copied ? <Check /> : <Copy />}
                  {copied ? t.copied : t.copy}
                </button>
              </div>
              <div className="step__text">{t.step1Text}</div>
              <pre className="code-block">{config}</pre>
            </div>
          </div>

          <div className="step">
            <div className="step__index">2</div>
            <div className="step__content">
              <div className="step__title">{t.step2Title}</div>
              <div className="step__text">{t.step2Text}</div>
              <div className="onboarding__status">
                <span className={`dot${connected ? " dot--ok" : ""}`} />
                <span>
                  {fill(connected ? t.bridgeReady : t.bridgeWaiting, {
                    port: snapshot.runtime.port,
                  })}
                </span>
                <button
                  className="row-action"
                  type="button"
                  disabled={refreshing}
                  onClick={() => {
                    void recheck();
                  }}
                >
                  <RefreshCw className="row-action__icon" />
                  {t.refresh}
                </button>
              </div>
            </div>
          </div>

          <div className="step">
            <div className="step__index">3</div>
            <div className="step__content">
              <div className="step__title">{t.step3Title}</div>
              <div className="step__text">{t.step3Text}</div>
            </div>
          </div>

          <div className="onboarding__actions">
            <button
              className="btn btn--secondary"
              type="button"
              onClick={() => {
                void api.closeSelf();
              }}
            >
              {t.later}
            </button>
            <button
              className="btn btn--primary"
              type="button"
              onClick={() => {
                void finish();
              }}
            >
              <Flame />
              {t.startGuarding}
            </button>
          </div>
        </section>
      </div>
    </div>
  );
}
